//! `exobrain git-save` in a scratch home, a scratch state folder, and
//! scratch git repositories. The test names carry the requirement of
//! `_docs/specs/SPEC-git-save.md` they verify, so each `Verify:` filter
//! selects its test. No repository here has a hook or a setting that starts
//! a command.

#![allow(clippy::unwrap_used, reason = "a test aborts on a broken fixture")]

mod support;

use std::collections::BTreeSet;
use std::os::unix::fs::{FileTypeExt as _, MetadataExt as _, PermissionsExt as _, symlink};
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::Value;

use support::scratch::{
    Scratch, each, items, keys, read, set, states, stderr_of, stdout_of, text, twelve_digits,
    worktree, write,
};
use support::write_script;

/// VERIFIES git-save:create-saves-all-work
#[test]
fn git_save_create_saves_all_work() {
    let scratch = Scratch::new();
    let repo = scratch.full_repo("foo");
    let linked = scratch.root().join("foo@fix");
    scratch.git(&repo, &["worktree", "add", "-q", "../foo@fix", "-b", "fix"]);
    write(&linked.join("README.md"), "fixed\n");
    write(&linked.join("fix.txt"), "fix\n");
    std::fs::remove_file(linked.join("src/a.rs")).unwrap();

    let printed = stdout_of(&scratch.exits(0, &repo, &["create"]));
    let ids = scratch.ids(&repo);
    assert_eq!(ids.len(), 1);
    assert!(printed.contains(&ids[0][..12]), "{printed}");
    assert!(!printed.contains(&ids[0]), "{printed}");

    let view = scratch.json(&repo, &["view", &ids[0]]);
    assert_eq!(items(&view["worktrees"]).len(), 2, "{view}");
    assert_eq!(
        states(&worktree(&view, &repo)["files"]),
        set(["changed README.md", "new new.txt"])
    );
    assert_eq!(
        states(&worktree(&view, &linked)["files"]),
        set(["changed README.md", "deleted src/a.rs", "new fix.txt"])
    );
    assert_eq!(
        each(&view["branches"], "name"),
        set(["fix", "main", "other"])
    );
    assert_eq!(each(&view["tags"], "name"), set(["v1"]));
    let stash = scratch.git(&repo, &["rev-parse", "stash@{0}"]);
    assert_eq!(each(&view["stashes"], "commit"), set([stash.trim()]));
    for (dir, file, content) in [
        (&repo, "README.md", "changed\n"),
        (&repo, "new.txt", "new\n"),
        (&repo, "src/a.rs", "first\n"),
        (&linked, "README.md", "fixed\n"),
        (&linked, "fix.txt", "fix\n"),
    ] {
        assert_eq!(scratch.saved_file(dir, &ids[0], file), content);
    }

    // A commit that only a detached `HEAD` names.
    scratch.git(&linked, &["switch", "-q", "--detach"]);
    scratch.git(&linked, &["commit", "-q", "--allow-empty", "-m", "loose"]);
    let loose = scratch.git(&linked, &["rev-parse", "HEAD"]);
    let id = scratch.create(&repo);
    scratch.git(&linked, &["switch", "-q", "fix"]);
    let view = scratch.json(&repo, &["view", &id]);
    let head = text(&worktree(&view, &linked)["head"]);
    assert_eq!(head, loose.trim());
    let parallel = scratch.parallel(&repo);
    for dir in [&repo, &parallel] {
        scratch.git(dir, &["reflog", "expire", "--expire=now", "--all"]);
        scratch.git(dir, &["gc", "-q", "--prune=now"]);
    }
    let exists = ["cat-file", "-e", &head];
    assert!(!scratch.try_git(&repo, &exists).status.success());
    scratch.git(&parallel, &exists);

    // Two calls at the same time, one in each worktree.
    write(&repo.join("README.md"), "both\n");
    write(&linked.join("README.md"), "both\n");
    let calls = [&repo, &linked].map(|dir| {
        let mut call = scratch.git_save(dir, &["create", "--json"]);
        call.stdout(Stdio::piped()).stderr(Stdio::piped());
        call.spawn().unwrap()
    });
    for call in calls {
        let out = call.wait_with_output().unwrap();
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        let object: Value = serde_json::from_slice(&out.stdout).unwrap();
        for dir in [&repo, &linked] {
            let id = text(&object["id"]);
            assert_eq!(scratch.saved_file(dir, &id, "README.md"), "both\n");
        }
    }
}

/// VERIFIES git-save:create-saves-all-work
#[test]
fn git_save_create_saves_all_work_with_a_separate_git_folder() {
    let scratch = Scratch::new();
    let repo = scratch.root().join("foo");
    let folder = scratch.root().join("foo.git");
    write(&repo.join("README.md"), "first\n");
    let init = ["init", "-q", "-b", "main", "--separate-git-dir"];
    scratch.git(&repo, &[&init[..], &[folder.to_str().unwrap()]].concat());
    scratch.git(&repo, &["add", "."]);
    scratch.git(&repo, &["commit", "-q", "-m", "start here"]);
    write(&repo.join("README.md"), "changed\n");
    assert_only_readme_changed(&scratch, &repo);

    // From a linked worktree, git does not name the main checkout.
    scratch.git(&repo, &["worktree", "add", "-q", "../fix", "-b", "fix"]);
    let linked = scratch.root().join("fix");
    let out = scratch.exits(2, &linked, &["create"]);
    assert!(stderr_of(&out).contains("main checkout"), "{out:?}");
}

/// VERIFIES git-save:create-saves-all-work
#[test]
fn git_save_create_saves_all_work_in_a_submodule() {
    let scratch = Scratch::new();
    scratch.repo("source");
    let repo = scratch.repo("foo");
    let allow = ["-c", "protocol.file.allow=always"];
    let add = ["submodule", "--quiet", "add", "../source", "sub"];
    scratch.git(&repo, &[&allow[..], &add].concat());
    let sub = repo.join("sub");
    write(&sub.join("README.md"), "changed\n");
    assert_only_readme_changed(&scratch, &sub);
}

/// VERIFIES git-save:create-saves-all-work
#[test]
fn git_save_create_saves_all_work_beside_a_bare_folder() {
    let scratch = Scratch::new();
    let source = scratch.repo("source");
    let project = scratch.root().join("project");
    std::fs::create_dir(&project).unwrap();
    let clone = ["clone", "-q", "--bare", source.to_str().unwrap(), ".bare"];
    scratch.git(&project, &clone);
    let bare = project.join(".bare");
    scratch.git(&bare, &["worktree", "add", "-q", "../main", "main"]);
    let linked = project.join("main");
    write(&linked.join("README.md"), "changed\n");
    assert_only_readme_changed(&scratch, &linked);

    let parallel = scratch.parallel(&linked);
    let name = parallel.file_name().unwrap().to_str().unwrap();
    assert_eq!(name, format!("project-{}.git", twelve_digits(&bare)));
    scratch.git(&linked, &["reset", "-q", "--hard"]);
    scratch.exits(0, &linked, &["restore", "latest"]);
    assert_eq!(read(linked.join("README.md")), "changed\n");
}

/// Make a save in `dir`, and require that it holds one worktree with one
/// changed file.
#[track_caller]
fn assert_only_readme_changed(scratch: &Scratch, dir: &Path) {
    let id = scratch.create(dir);
    let view = scratch.json(dir, &["view", &id]);
    assert_eq!(items(&view["worktrees"]).len(), 1, "{view}");
    let files = &worktree(&view, dir)["files"];
    assert_eq!(states(files), set(["changed README.md"]));
    assert_eq!(scratch.saved_file(dir, &id, "README.md"), "changed\n");
}

/// VERIFIES git-save:create-saves-all-work
#[test]
fn git_save_create_saves_all_work_without_an_absent_worktree() {
    let scratch = Scratch::new();
    let repo = scratch.full_repo("foo");
    scratch.git(&repo, &["worktree", "add", "-q", "../gone", "-b", "gone"]);
    std::fs::remove_dir_all(scratch.root().join("gone")).unwrap();
    let out = scratch.exits(0, &repo, &["create"]);
    assert!(stderr_of(&out).contains("gone"), "{out:?}");
    let view = scratch.json(&repo, &["view", "latest"]);
    assert_eq!(each(&view["worktrees"], "path").len(), 1, "{view}");
}

/// VERIFIES git-save:create-saves-all-work
#[test]
fn git_save_create_saves_all_work_without_a_special_file() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    for name in ["other.md", "left.md"] {
        write(&repo.join(name), "first\n");
    }
    scratch.git(&repo, &["add", "."]);
    scratch.git(&repo, &["commit", "-q", "-m", "more"]);
    for name in ["README.md", "src/a.rs", "new.txt"] {
        write(&repo.join(name), "work\n");
    }
    let full = scratch.create(&repo);

    // A staged version, a staged new file, a file that left the index, and a
    // whole folder, each one with a FIFO in its place now.
    scratch.git(&repo, &["add", "README.md", "new.txt"]);
    scratch.git(&repo, &["rm", "-q", "--cached", "left.md"]);
    std::fs::remove_dir_all(repo.join("src")).unwrap();
    let hidden = ["README.md", "new.txt", "left.md", "src"];
    for name in hidden {
        let _ = std::fs::remove_file(repo.join(name));
        let made = Command::new("mkfifo").arg(repo.join(name)).status();
        assert!(made.unwrap().success());
    }
    write(&repo.join("other.md"), "changed\n");
    let before = scratch.project_state(&repo);
    let id = scratch.create(&repo);
    assert_eq!(scratch.project_state(&repo), before);
    let view = scratch.json(&repo, &["view", &id]);
    let files = states(&worktree(&view, &repo)["files"]);
    assert_eq!(files, set(["changed other.md"]));
    for name in ["README.md", "left.md", "src/a.rs"] {
        assert_eq!(scratch.saved_file(&repo, &id, name), "first\n", "{name}");
    }

    // A restore leaves such a place as it is, and says so.
    let out = scratch.exits(1, &repo, &["restore", &full, "--json"]);
    let object: Value = serde_json::from_slice(&out.stdout).unwrap();
    let left_out = each(&object["left_out"], "name");
    assert_eq!(left_out, set(["README.md", "new.txt", "src/a.rs"]));
    for reason in each(&object["left_out"], "reason") {
        assert!(reason.contains("special file"), "{reason}");
    }
    for name in hidden {
        let found = std::fs::symlink_metadata(repo.join(name)).unwrap();
        assert!(found.file_type().is_fifo(), "{name}");
    }
}

/// VERIFIES git-save:create-saves-all-work
#[test]
fn git_save_create_saves_all_work_whatever_the_index_says() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    scratch.git(&repo, &["config", "core.splitIndex", "true"]);
    scratch.git(&repo, &["update-index", "--split-index"]);
    // A staged file that did not change after it, a file with no content in
    // the index, and a file whose changes the index hides.
    write(&repo.join("staged.sh"), "staged\n");
    let mode = std::fs::Permissions::from_mode(0o755);
    std::fs::set_permissions(repo.join("staged.sh"), mode).unwrap();
    symlink("README.md", repo.join("link")).unwrap();
    scratch.git(&repo, &["add", "staged.sh", "link"]);
    write(&repo.join("intended.txt"), "intended\n");
    scratch.git(&repo, &["add", "-N", "intended.txt"]);
    scratch.git(&repo, &["update-index", "--assume-unchanged", "src/a.rs"]);
    write(&repo.join("src/a.rs"), "hidden\n");
    // A file that only left the index and is ignored now is in no save.
    scratch.git(&repo, &["rm", "-q", "--cached", "README.md"]);
    write(&repo.join(".git/info/exclude"), "README.md\n");

    let id = scratch.create(&repo);
    let view = scratch.json(&repo, &["view", &id]);
    let expected = [
        "changed src/a.rs",
        "deleted README.md",
        "new intended.txt",
        "new link",
        "new staged.sh",
    ];
    assert_eq!(states(&worktree(&view, &repo)["files"]), set(expected));
    for name in ["staged.sh", "link", "intended.txt", "src/a.rs"] {
        std::fs::remove_file(repo.join(name)).unwrap();
    }
    scratch.exits(0, &repo, &["restore", &id]);
    assert_eq!(read(repo.join("intended.txt")), "intended\n");
    assert_eq!(read(repo.join("src/a.rs")), "hidden\n");
    let staged = std::fs::metadata(repo.join("staged.sh")).unwrap();
    assert_eq!(staged.permissions().mode() & 0o111, 0o111);
    let link = std::fs::read_link(repo.join("link")).unwrap();
    assert_eq!(link, Path::new("README.md"));
}

/// VERIFIES git-save:saves-live-outside-the-repository
#[test]
fn git_save_saves_live_outside_the_repository_and_run_no_filter() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    let log = scratch.root().join("filter.log");
    let filter = scratch.root().join("filter");
    let text = format!("#!/bin/sh\necho ran >> '{}'\ncat\n", log.display());
    write_script(&filter, &text);
    write(&repo.join(".gitattributes"), "*.md filter=own\n");
    let clean = ["config", "filter.own.clean", filter.to_str().unwrap()];
    scratch.git(&repo, &clean);
    // The same size, so only the content shows the change.
    write(&repo.join("README.md"), "FIRST\n");
    let id = scratch.create(&repo);
    assert_eq!(read(&log), "");
    assert_eq!(scratch.saved_file(&repo, &id, "README.md"), "FIRST\n");
}

/// VERIFIES git-save:saves-live-outside-the-repository
#[test]
fn git_save_saves_live_outside_the_repository() {
    let scratch = Scratch::new();
    let repo = scratch.full_repo("a/foo");
    let other = scratch.repo("b/foo");
    write(&repo.join("src/a.rs"), "staged\n");
    scratch.git(&repo, &["add", "src/a.rs"]);
    write(&repo.join("src/a.rs"), "changed\n");

    let before = scratch.project_state(&repo);
    let id = scratch.create(&repo);
    assert_eq!(scratch.project_state(&repo), before);
    let of_other = scratch.create(&other);
    assert_eq!(scratch.ids(&repo), [id.as_str()]);
    assert_eq!(scratch.ids(&other), [of_other.as_str()]);

    let folder = format!("exobrain/git-save/foo-{}.git", twelve_digits(&repo));
    let parallel = scratch.state().join(folder);
    assert_eq!(scratch.parallel(&repo), parallel);
    let bare = ["rev-parse", "--is-bare-repository"];
    assert_eq!(scratch.git(&parallel, &bare), "true\n");
    let saves = std::fs::metadata(parallel.parent().unwrap()).unwrap();
    assert_eq!(saves.permissions().mode() & 0o777, 0o700);
    scratch.git(&repo, &["worktree", "add", "-q", "../foo@fix", "-b", "fix"]);
    let linked = scratch.root().join("a/foo@fix");
    assert_eq!(scratch.parallel(&linked), parallel);

    // An older repository has no description, or another one.
    let description = parallel.join("description");
    let names_the_project = format!("{}\n", repo.display());
    assert_eq!(read(&description), names_the_project);
    std::fs::remove_file(&description).unwrap();
    scratch.create(&linked);
    assert_eq!(read(&description), names_the_project);
    write(&description, "another text\n");
    scratch.create(&repo);
    assert_eq!(read(&description), names_the_project);

    // The repository loses the commit, and then it is gone.
    scratch.git(&repo, &["commit", "-q", "--amend", "-m", "again"]);
    scratch.git(&repo, &["reflog", "expire", "--expire=now", "--all"]);
    scratch.git(&repo, &["gc", "-q", "--prune=now"]);
    std::fs::remove_dir_all(&repo).unwrap();
    scratch.git(&parallel, &["fsck", "--full"]);
    scratch.repo("a/foo");
    scratch.exits(0, &repo, &["restore", &id]);
    assert_eq!(read(repo.join("README.md")), "changed\n");
    assert_eq!(read(repo.join("src/a.rs")), "changed\n");
    assert_eq!(read(repo.join("new.txt")), "new\n");
}

/// VERIFIES git-save:restore-destroys-nothing
#[test]
fn git_save_restore_destroys_nothing() {
    let scratch = Scratch::new();
    let repo = scratch.full_repo("foo");
    let [readme, source] = ["README.md", "src/a.rs"].map(|file| repo.join(file));
    let first = scratch.create(&repo);

    // A dry run writes nothing and makes no save.
    write(&readme, "later\n");
    write(&source, "later\n");
    let plan = scratch.json(&repo, &["restore", &first, "README.md", "--dry-run"]);
    assert!(plan["restored"].to_string().contains("README.md"), "{plan}");
    assert_eq!(read(&readme), "later\n");
    assert_eq!(scratch.ids(&repo).len(), 1);

    // A new save holds what the restore replaces.
    let kept = repo.join("kept.txt");
    write(&kept, "kept\n");
    scratch.exits(0, &repo, &["restore", &first, "README.md"]);
    assert_eq!([read(&readme), read(&source)], ["changed\n", "later\n"]);
    let newest = scratch.ids(&repo).remove(0);
    assert_ne!(newest, first);
    assert_eq!(scratch.saved_file(&repo, &newest, "README.md"), "later\n");

    // A branch and a tag that name another commit stay.
    scratch.git(&repo, &["commit", "-q", "--allow-empty", "-m", "more"]);
    scratch.git(&repo, &["branch", "-q", "-f", "other"]);
    scratch.git(&repo, &["tag", "-f", "v1"]);
    let refs = scratch.git(&repo, &["for-each-ref"]);
    for part in [["--branch", "other"], ["--tag", "v1"]] {
        let out = scratch.exits(1, &repo, &[&["restore", &first], &part[..]].concat());
        assert!(stderr_of(&out).contains(part[1]), "{out:?}");
    }
    assert_eq!(scratch.git(&repo, &["for-each-ref"]), refs);

    // A restore writes through no link, and still restores the rest.
    write(&readme, "later\n");
    let outside = scratch.root().join("outside");
    std::fs::create_dir(&outside).unwrap();
    std::fs::remove_dir_all(repo.join("src")).unwrap();
    symlink(&outside, repo.join("src")).unwrap();
    let out = scratch.exits(1, &repo, &["restore", &first]);
    assert!(stderr_of(&out).contains("src/a.rs"), "{out:?}");
    assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 0);
    assert_eq!([read(&readme), read(&kept)], ["changed\n", "kept\n"]);

    restore_replaces_no_unsaved_file(&scratch);

    // Where the save before it fails, a restore writes nothing.
    write(&readme, "last\n");
    let parallel = scratch.parallel(&repo);
    let chmod = |mode: &str| {
        let mut chmod = Command::new("chmod");
        let status = chmod.args(["-R", mode]).arg(&parallel).status().unwrap();
        assert!(status.success());
    };
    chmod("a-w");
    let out = scratch
        .git_save(&repo, &["restore", &first, "README.md"])
        .output();
    chmod("u+w");
    assert_eq!(out.unwrap().status.code(), Some(2));
    assert_eq!(read(&readme), "last\n");
}

/// A file that git ignores now, and one inside a nested repository, are in
/// no save, so a restore leaves them out. An absent file comes back.
#[track_caller]
fn restore_replaces_no_unsaved_file(scratch: &Scratch) {
    let repo = scratch.repo("bar");
    let id = scratch.create(&repo);
    let readme = repo.join("README.md");
    scratch.git(&repo, &["rm", "-q", "-r", "--cached", "."]);
    write(&repo.join(".gitignore"), "README.md\n");
    std::fs::remove_dir_all(repo.join("src")).unwrap();
    scratch.repo("bar/src");
    write(&repo.join("src/a.rs"), "nested\n");
    write(&readme, "private\n");

    let out = scratch.exits(1, &repo, &["restore", &id]);
    for name in ["README.md", "src/a.rs"] {
        assert!(stderr_of(&out).contains(name), "{out:?}");
    }
    assert_eq!(read(&readme), "private\n");
    assert_eq!(read(repo.join("src/a.rs")), "nested\n");
    std::fs::remove_file(&readme).unwrap();
    scratch.exits(0, &repo, &["restore", &id, "README.md"]);
    assert_eq!(read(&readme), "first\n");
}

/// VERIFIES git-save:restore-gives-work-back
#[test]
fn git_save_restore_gives_work_back() {
    let scratch = Scratch::new();
    let repo = scratch.full_repo("foo");
    let work = || {
        let [_, _, refs, stashes] = scratch.project_state(&repo);
        [
            read(repo.join("README.md")),
            read(repo.join("new.txt")),
            refs,
            stashes,
        ]
    };
    let before = work();
    let id = scratch.create(&repo);
    let view = scratch.json(&repo, &["view", &id]);
    let number = view["stashes"][0]["number"].to_string();
    for (destroy, part) in [
        (&["reset", "-q", "--hard"][..], &["README.md"][..]),
        (&["restore", "."], &["README.md"]),
        (&["clean", "-q", "-fd"], &[]),
        (&["stash", "drop", "-q"], &["--stash", &number]),
        (&["branch", "-q", "-D", "other"], &["--branch", "other"]),
        (&["tag", "-d", "v1"], &["--tag", "v1"]),
    ] {
        scratch.git(&repo, destroy);
        assert_ne!(work(), before, "{destroy:?}");
        scratch.exits(0, &repo, &[&["restore", &id], part].concat());
        assert_eq!(work(), before, "{destroy:?}");
        // What already has the state of the save stays as it is.
        scratch.exits(0, &repo, &[&["restore", &id], part].concat());
        assert_eq!(work(), before, "{destroy:?}");
    }

    // A named folder comes back, with no change of a staged version or of a
    // file that is equal.
    let inode = || std::fs::metadata(repo.join("new.txt")).unwrap().ino();
    let equal = inode();
    write(&repo.join("src/a.rs"), "staged\n");
    scratch.git(&repo, &["add", "src/a.rs"]);
    scratch.exits(0, &repo, &["restore", &id, "src"]);
    scratch.exits(0, &repo, &["restore", &id]);
    assert_eq!(read(repo.join("src/a.rs")), "first\n");
    assert_eq!(scratch.git(&repo, &["show", ":src/a.rs"]), "staged\n");
    assert_eq!(inode(), equal);

    // A removed worktree.
    let linked = scratch.root().join("foo@fix");
    scratch.git(&repo, &["worktree", "add", "-q", "../foo@fix", "-b", "fix"]);
    write(&linked.join("fix.txt"), "fix\n");
    let id = scratch.create(&repo);
    scratch.git(&repo, &["worktree", "remove", "--force", "../foo@fix"]);
    scratch.git(&repo, &["worktree", "add", "-q", "../foo@fix", "fix"]);
    assert!(!linked.join("fix.txt").exists());
    scratch.exits(0, &linked, &["restore", &id]);
    assert_eq!(read(linked.join("fix.txt")), "fix\n");
    assert_eq!(read(linked.join("README.md")), "first\n");
}

/// VERIFIES git-save:restore-gives-work-back
#[test]
fn git_save_restore_gives_work_back_to_a_new_repository() {
    let scratch = Scratch::new();
    let repo = scratch.full_repo("foo");
    let object = |name: &str| scratch.git(&repo, &["rev-parse", name]);
    let names = ["stash@{0}", "refs/heads/other", "refs/tags/v1"];
    let before = names.map(object);
    let id = scratch.create(&repo);
    std::fs::remove_dir_all(&repo).unwrap();
    let parallel = scratch.parallel(&scratch.repo("foo"));
    scratch.git(&parallel, &["reflog", "expire", "--expire=now", "--all"]);
    scratch.git(&parallel, &["gc", "-q", "--prune=now"]);

    for part in [["--stash", "0"], ["--branch", "other"], ["--tag", "v1"]] {
        scratch.exits(0, &repo, &[&["restore", &id], &part[..]].concat());
    }
    assert_eq!(names.map(object), before);
    scratch.git(&repo, &["fsck", "--full"]);
    let entry = scratch.git(&repo, &["stash", "show", "-p", "stash@{0}"]);
    assert!(entry.contains("+in the stash"), "{entry}");
}

/// VERIFIES git-save:restore-gives-work-back
#[test]
fn git_save_restore_gives_work_back_from_a_history_with_a_flaw() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    // A tree whose file mode starts with a zero, as some old tools wrote it.
    let blob = scratch.git(&repo, &["rev-parse", "HEAD:README.md"]);
    let mut tree = b"0100644 README.md\0".to_vec();
    for at in (0..40).step_by(2) {
        tree.push(u8::from_str_radix(&blob[at..at + 2], 16).unwrap());
    }
    let file = scratch.root().join("tree");
    std::fs::write(&file, tree).unwrap();
    let hash = ["hash-object", "-t", "tree", "-w", "--literally"];
    let tree = scratch.git(&repo, &[&hash[..], &[file.to_str().unwrap()]].concat());
    let commit = ["commit-tree", tree.trim(), "-m", "old"];
    let old = scratch.git(&repo, &commit);
    scratch.git(&repo, &["branch", "old", old.trim()]);
    let strict = "[transfer]\n\tfsckObjects = true\n";
    write(&scratch.root().join("home/.gitconfig"), strict);

    let id = scratch.create(&repo);
    std::fs::remove_dir_all(&repo).unwrap();
    scratch.repo("foo");
    scratch.exits(0, &repo, &["restore", &id, "--branch", "old"]);
    assert_eq!(scratch.git(&repo, &["rev-parse", "old"]), old);
}

/// VERIFIES git-save:exit-codes
#[test]
fn git_save_exit_codes() {
    let scratch = Scratch::new();
    let repo = scratch.full_repo("foo");
    let readme = repo.join("README.md");
    assert_eq!(scratch.ids(&repo), Vec::<String>::new());
    let id = scratch.create(&repo);
    write(&readme, "later\n");
    let diff = scratch.exits(0, &repo, &["diff", &id]);
    assert!(stdout_of(&diff).contains("+later"), "{diff:?}");

    scratch.git(&repo, &["branch", "-q", "-f", "other", "main"]);
    for more in [&[][..], &["--dry-run"]] {
        let args = [&["restore", &id, "--branch", "other"], more].concat();
        scratch.exits(1, &repo, &args);
    }

    for (args, name) in [
        (&["restore", "no-such-save"][..], "no-such-save"),
        (&["view", "no-such-save"], "no-such-save"),
        (&["restore", &id, "README.md", "absent.txt"], "absent.txt"),
        (&["restore", &id, "--stash", "9"], "9"),
        (&["restore", &id, "--branch", "absent"], "absent"),
        (&["restore", &id, "--tag", "absent"], "absent"),
    ] {
        let out = scratch.exits(2, &repo, args);
        assert_eq!(stdout_of(&out), "", "{args:?}");
        assert!(stderr_of(&out).contains(name), "{args:?}: {out:?}");
    }
    assert_eq!(read(&readme), "later\n");

    // A file stands where the state folder belongs, so no save is possible.
    let blocked = scratch.root().join("blocked");
    write(&blocked, "");
    let mut create = scratch.git_save(&repo, &["create"]);
    let out = create.env("XDG_STATE_HOME", &blocked).output().unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert_eq!(stdout_of(&out), "");
    let folder = blocked.to_str().unwrap();
    assert!(stderr_of(&out).contains(folder), "{out:?}");
}

/// VERIFIES git-save:same-state-is-saved-once
#[test]
fn git_save_same_state_is_saved_once() {
    let scratch = Scratch::new();
    let repo = scratch.full_repo("foo");
    let first = scratch.json(&repo, &["create"]);
    let second = scratch.json(&repo, &["create"]);
    assert_eq!(first["created"], true);
    assert_eq!(second["created"], false);
    assert_eq!(first["id"], second["id"]);
    assert_eq!(scratch.ids(&repo).len(), 1);

    // A dropped stash entry is a new state too.
    scratch.git(&repo, &["stash", "drop", "-q"]);
    assert_eq!(scratch.json(&repo, &["create"])["created"], true);
    assert_eq!(scratch.ids(&repo).len(), 2);
}

/// VERIFIES git-save:same-state-is-saved-once
#[test]
fn git_save_same_state_is_saved_once_a_day() {
    let scratch = Scratch::new();
    let repo = scratch.full_repo("foo");
    scratch.create(&repo);
    let old = scratch.dated(&repo, &[2]).remove(0);
    let new = scratch.json(&repo, &["create"]);
    assert_eq!(new["created"], true);
    let id = text(&new["id"]);
    assert_eq!(scratch.ids(&repo), [id.clone(), old.clone()]);
    let commits = |id: &str| {
        let view = scratch.json(&repo, &["view", id]);
        each(&view["worktrees"], "commit")
    };
    assert_eq!(commits(&id), commits(&old));

    // A save of some minutes stands for the present state.
    scratch.dated(&repo, &[2, 0]);
    assert_eq!(scratch.json(&repo, &["create"])["created"], false);
    assert_eq!(scratch.ids(&repo).len(), 2);
}

/// VERIFIES git-save:no-save-is-deleted
#[test]
fn git_save_no_save_is_deleted() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    let readme = repo.join("README.md");
    write(&readme, "oldest\n");
    let mut ids = vec![scratch.create(&repo)];
    for number in 0..10 {
        write(&readme, &format!("change {number}\n"));
        ids.insert(0, scratch.create(&repo));
    }
    let parallel = scratch.parallel(&repo);
    scratch.git(&parallel, &["reflog", "expire", "--expire=now", "--all"]);
    scratch.git(&parallel, &["gc", "-q", "--prune=now"]);

    assert_eq!(scratch.ids(&repo), ids);
    scratch.exits(0, &repo, &["restore", &ids[10]]);
    assert_eq!(read(&readme), "oldest\n");
    let help = stdout_of(&scratch.exits(0, &repo, &["--help"]));
    for word in ["grow", "exobrain git-save path"] {
        assert!(help.contains(word), "{word}: {help}");
    }
}

/// VERIFIES git-save:no-save-is-deleted
#[test]
fn git_save_no_save_is_deleted_and_the_help_names_prune() {
    let scratch = Scratch::new();
    let help = stdout_of(&scratch.exits(0, &scratch.root(), &["--help"]));
    for word in [
        "exobrain git-save prune",
        "exobrain uninstall --delete-saves",
    ] {
        assert!(help.contains(word), "{word}: {help}");
    }
}

/// VERIFIES git-save:a-save-can-be-read
#[test]
fn git_save_a_save_can_be_read() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    let readme = repo.join("README.md");
    let folder = scratch.parallel(&repo);
    assert!(folder.is_absolute() && !folder.exists(), "{folder:?}");

    write(&readme, "one\n");
    let one = scratch.create(&repo);
    write(&readme, "two\n");
    let two = scratch.create(&repo);
    write(&readme, "now\n");
    write(&repo.join("new.txt"), "new\n");
    let before = scratch.project_state(&repo);

    let list = stdout_of(&scratch.exits(0, &repo, &["list"]));
    let at = |id: &str| list.find(&id[..12]).unwrap();
    assert!(at(&two) < at(&one), "{list}");
    assert_eq!(text(&scratch.json(&repo, &["view", "latest"])["id"]), two);
    let view = stdout_of(&scratch.exits(0, &repo, &["view", &one]));
    assert!(
        view.contains("README.md") && view.contains("main"),
        "{view}"
    );

    let patch = stdout_of(&scratch.exits(0, &repo, &["diff", "latest", "README.md"]));
    assert!(patch.contains("\n-two\n+now\n"), "{patch}");
    assert!(!patch.contains("new.txt"), "{patch}");
    let patch = stdout_of(&scratch.exits(0, &repo, &["diff", &one]));
    assert!(patch.contains("\n-one\n+now\n"), "{patch}");
    assert!(patch.contains("new.txt"), "{patch}");

    let printed = stdout_of(&scratch.exits(0, &repo, &["path"]));
    assert_eq!(Path::new(printed.trim_end()), folder);
    assert!(folder.is_dir());
    assert_eq!(scratch.project_state(&repo), before);
    assert_eq!(scratch.ids(&repo), [two.as_str(), one.as_str()]);

    let out = stdout_of(&scratch.exits(0, &repo, &["restore", "latest"]));
    assert_eq!(read(&readme), "two\n");
    let from = format!("from {}", &two[..12]);
    assert!(out.lines().any(|line| line == from), "{out}");
}

/// VERIFIES git-save:a-save-can-be-read
#[test]
fn git_save_a_save_can_be_read_beyond_the_limit_of_the_list() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    let readme = repo.join("README.md");
    let ids = ["one\n", "two\n", "three\n"].map(|content| {
        write(&readme, content);
        scratch.create(&repo)
    });
    let [oldest, _, newest] = &ids;

    let cut = scratch.json(&repo, &["list", "--limit", "1"]);
    assert_eq!(each(&cut["saves"], "id"), set([newest]));
    assert_eq!(cut["total"], 3);
    let printed = stdout_of(&scratch.exits(0, &repo, &["list", "--limit", "1"]));
    for word in [&newest[..12], "3", "--limit"] {
        assert!(printed.contains(word), "{word}: {printed}");
    }
    let whole = stdout_of(&scratch.exits(0, &repo, &["list"]));
    assert!(!whole.contains("--limit"), "{whole}");

    for form in [&oldest[..12], &oldest[..20], oldest] {
        let view = scratch.json(&repo, &["view", form]);
        assert_eq!(text(&view["id"]), *oldest);
    }
    let diff = scratch.exits(0, &repo, &["diff", &oldest[..12]]);
    assert!(stdout_of(&diff).contains("\n-one\n+three\n"), "{diff:?}");
    scratch.exits(0, &repo, &["restore", &oldest[..12]]);
    assert_eq!(read(&readme), "one\n");
}

/// VERIFIES git-save:a-save-can-be-read
#[test]
fn git_save_a_save_can_be_read_beside_one_with_the_same_files() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    write(&repo.join("new.txt"), "new\n");
    let oldest = scratch.create(&repo);
    std::fs::remove_file(repo.join("new.txt")).unwrap();
    write(&repo.join("README.md"), "changed\n");
    let middle = scratch.create(&repo);
    // The files stay as they are, so both saves share one worktree commit.
    scratch.git(&repo, &["branch", "topic"]);
    let newest = scratch.create(&repo);

    let list = scratch.json(&repo, &["list"]);
    let mut commits = Vec::new();
    for (save, id) in items(&list["saves"])
        .iter()
        .zip([&newest, &middle, &oldest])
    {
        assert_eq!(text(&save["id"]), *id);
        let view = scratch.json(&repo, &["view", id]);
        let commit = text(&worktree(&view, &repo)["commit"]);
        assert_eq!(each(&save["worktrees"], "commit"), set([&commit]), "{list}");
        commits.push(commit);
    }
    assert_eq!(commits.len(), 3);
    assert_eq!(commits[0], commits[1]);

    let printed = stdout_of(&scratch.exits(0, &repo, &["list"]));
    let lines: Vec<&str> = printed.lines().collect();
    for (at, id, counts) in [
        (0, &newest, "1 changed, 0 new"),
        (2, &middle, "1 changed, 0 new"),
        (4, &oldest, "0 changed, 1 new"),
    ] {
        assert!(lines[at].starts_with(&id[..12]), "{printed}");
        assert!(lines[at + 1].contains(counts), "{counts}: {printed}");
    }
}

/// VERIFIES git-save:a-save-can-be-read
#[test]
fn git_save_a_save_can_be_read_in_a_folder_with_a_colon_and_a_quote() {
    let scratch = Scratch::new();
    let repo = scratch.repo("a:b\"c\\d");
    let readme = repo.join("README.md");
    write(&readme, "saved\n");
    let id = scratch.create(&repo);
    write(&readme, "now\n");
    let diff = stdout_of(&scratch.exits(0, &repo, &["diff", &id]));
    assert!(diff.contains("\n-saved\n+now\n"), "{diff}");
    let plan = scratch.json(&repo, &["restore", &id, "--dry-run"]);
    assert_eq!(plan["restored"], serde_json::json!(["README.md"]));
    scratch.exits(0, &repo, &["restore", &id]);
    assert_eq!(read(&readme), "saved\n");
}

/// VERIFIES git-save:the-message-describes-the-save
#[test]
fn git_save_the_message_describes_the_save() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    let readme = repo.join("README.md");
    write(&readme, "in the stash\n");
    scratch.git(&repo, &["stash", "push", "-q"]);
    scratch.git(&repo, &["switch", "-q", "-c", "topic"]);
    write(&readme, "topic\n");
    scratch.git(&repo, &["commit", "-q", "-a", "-m", "take the topic"]);
    scratch.git(&repo, &["switch", "-q", "main"]);
    write(&readme, "main\n");
    scratch.git(&repo, &["commit", "-q", "-a", "-m", "take the trunk"]);
    write(&repo.join("new.txt"), "new\n");

    // The message, with the trailers as git reads them.
    let message = || {
        let id = scratch.create(&repo);
        let view = scratch.json(&repo, &["view", &id]);
        let commit = text(&worktree(&view, &repo)["commit"]);
        let format = "--format=%s%n%(trailers:only)";
        scratch.git(&scratch.parallel(&repo), &["log", "-1", format, &commit])
    };
    let has = |message: &str, lines: &[&str]| {
        for line in lines {
            assert!(message.lines().any(|l| l == *line), "{line}: {message}");
        }
    };
    let head = |message: &str, subject: &str| {
        let line = message.lines().find(|l| l.starts_with("Head: ")).unwrap();
        let commit = scratch.git(&repo, &["rev-parse", "HEAD"]);
        assert!(
            line.contains(&commit[..7]) && line.ends_with(subject),
            "{line}"
        );
    };
    let path = format!("Worktree: {}", repo.display());

    assert!(!scratch.try_git(&repo, &["merge", "topic"]).status.success());
    let merge = message();
    let first = "save foo: 1 changed, 1 new, 0 deleted on main";
    let state = ["Branch: main", "Stashes: 1", "In-progress: merge"];
    has(&merge, &[first, &path]);
    has(&merge, &state);
    head(&merge, "take the trunk");
    assert!(!merge.contains("new.txt"), "{merge}");

    scratch.git(&repo, &["merge", "--abort"]);
    assert!(!message().contains("In-progress"));
    scratch.git(&repo, &["switch", "-q", "topic"]);
    assert!(!scratch.try_git(&repo, &["rebase", "main"]).status.success());
    let rebase = message();
    let first = "save foo: 1 changed, 1 new, 0 deleted on a detached HEAD";
    has(&rebase, &[first, &path, "In-progress: rebase"]);
    head(&rebase, "take the trunk");
    assert!(!rebase.contains("Branch: "), "{rebase}");
}

/// A call that reads the saves of the repository that was at `../foo`.
fn of<'a>(args: &[&'a str]) -> Vec<&'a str> {
    [args, &["--of", "../foo"]].concat()
}

/// VERIFIES git-save:a-moved-repository-keeps-its-saves
#[test]
fn git_save_a_moved_repository_keeps_its_saves() {
    let scratch = Scratch::new();
    let foo = scratch.full_repo("foo");
    let id = scratch.create(&foo);
    let folder = scratch.parallel(&foo);
    let bar = scratch.root().join("bar");
    std::fs::rename(&foo, &bar).unwrap();
    write(&bar.join("README.md"), "later\n");

    assert_eq!(scratch.ids(&bar), Vec::<String>::new());
    let list = scratch.json(&bar, &of(&["list"]));
    assert_eq!(each(&list["saves"], "id"), set([&id]));
    assert_eq!(text(&scratch.json(&bar, &of(&["view", &id]))["id"]), id);
    let path = text(&scratch.json(&bar, &of(&["path"]))["path"]);
    assert_eq!(Path::new(&path), folder);
    let diff = scratch.exits(0, &bar, &of(&["diff", "latest"]));
    assert!(
        stdout_of(&diff).contains("\n-changed\n+later\n"),
        "{diff:?}"
    );

    scratch.exits(0, &bar, &of(&["restore", "latest"]));
    assert_eq!(read(bar.join("README.md")), "changed\n");
    let own = scratch.ids(&bar);
    assert_eq!(own.len(), 1);
    assert_eq!(scratch.saved_file(&bar, &own[0], "README.md"), "later\n");
}

/// VERIFIES git-save:output-serves-a-person-and-a-program
#[test]
fn git_save_output_serves_a_person_and_a_program() {
    let scratch = Scratch::new();
    let repo = scratch.full_repo("foo");
    for command in ["create", "list"] {
        let printed = stdout_of(&scratch.exits(0, &repo, &[command]));
        assert!(printed.contains("exobrain git-save "), "{printed}");
    }
    write(&repo.join("README.md"), "later\n");

    let view = ["id", "time", "worktrees", "stashes", "branches", "tags"];
    let restore = ["id", "saved", "dry_run", "restored", "left_out"];
    let mut objects = Vec::new();
    for (args, expected) in [
        (&["create"][..], &["id", "created"][..]),
        (&["list"], &["total", "saves"]),
        (&["view", "latest"], &view),
        (&["path"], &["path"]),
        (&["restore", "latest", "--dry-run"], &restore),
    ] {
        let out = scratch.exits(0, &repo, &[args, &["--json"]].concat());
        let printed: String = stdout_of(&out).split_whitespace().collect();
        assert!(printed.starts_with("{\"schema_version\":1,"), "{printed}");
        let object: Value = serde_json::from_slice(&out.stdout).unwrap();
        let mut documented: BTreeSet<&str> = expected.iter().copied().collect();
        documented.insert("schema_version");
        assert_eq!(keys(&object), documented, "{args:?}");
        objects.push(object);
    }

    let save = &objects[1]["saves"][0];
    assert_eq!(keys(save), ["id", "time", "worktrees"].into());
    let time = text(&save["time"]);
    assert!(time.ends_with('Z') && time.parse::<jiff::Timestamp>().is_ok());
    let tree = ["path", "branch", "head", "commit"];
    assert_eq!(keys(&save["worktrees"][0]), tree.into());
    let view = &objects[2];
    let mut with_files = BTreeSet::from(tree);
    with_files.insert("files");
    assert_eq!(keys(&view["worktrees"][0]), with_files);
    let stash = &view["stashes"][0];
    assert_eq!(keys(stash), ["number", "message", "commit"].into());
    assert!(text(&stash["message"]).contains("kept aside"), "{stash}");
    for list in ["branches", "tags"] {
        assert_eq!(keys(&view[list][0]), ["name", "commit"].into(), "{list}");
    }
    assert_eq!(objects[4]["saved"], Value::Null);
    assert_eq!(objects[4]["dry_run"], true);

    write(&repo.join("README.md"), "last\n");
    let diff = scratch.json(&repo, &["diff", "latest"]);
    assert_eq!(keys(&diff), ["schema_version", "id", "files"].into());
    assert_eq!(states(&diff["files"]), set(["changed README.md"]));
    let done = scratch.json(&repo, &["restore", "latest"]);
    assert_eq!(text(&done["saved"]), scratch.ids(&repo)[0]);
    assert!(done["restored"].to_string().contains("README.md"), "{done}");

    scratch.git(&repo, &["branch", "-q", "-f", "other", "main"]);
    let id = scratch.ids(&repo).pop().unwrap();
    let args = ["restore", &id, "--branch", "other", "--json"];
    let out = scratch.exits(1, &repo, &args);
    let object: Value = serde_json::from_slice(&out.stdout).unwrap();
    let left = &object["left_out"][0];
    assert_eq!(keys(left), ["name", "reason"].into());
    assert_eq!(text(&left["name"]), "other");
}

/// VERIFIES git-save:output-serves-a-person-and-a-program
#[test]
fn git_save_output_serves_a_person_and_a_program_on_an_error() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    let empty = scratch.root().join("empty");
    std::fs::create_dir(&empty).unwrap();
    let none = scratch.exits(2, &repo, &["view", "latest"]);
    assert!(
        stderr_of(&none).contains("exobrain git-save create"),
        "{none:?}"
    );
    let id = scratch.create(&repo);

    for (dir, args, kind) in [
        (&repo, &["view", "no-such-save"][..], "NoSuchSave"),
        (&repo, &["restore", &id, "absent.txt"], "NotInSave"),
        (&repo, &["restore", &id, "--no-such-option"], "BadUsage"),
        (&empty, &["create"], "NotARepository"),
    ] {
        let out = scratch.exits(2, dir, &[args, &["--json"]].concat());
        assert_eq!(stdout_of(&out), "", "{args:?}");
        let object: Value = serde_json::from_slice(&out.stderr).unwrap();
        let documented = [
            "schema_version",
            "kind",
            "message",
            "where",
            "why",
            "next_step",
        ];
        assert_eq!(keys(&object), documented.into(), "{args:?}");
        assert_eq!(object["schema_version"], 1);
        assert_eq!(object["kind"], kind, "{object}");
    }
}

/// VERIFIES git-save:help-states-the-limits
#[test]
fn git_save_help_states_the_limits_on_each_page() {
    let scratch = Scratch::new();
    let dir = scratch.root();
    let pages = ["", "create", "list", "view", "diff", "restore", "path"];
    for page in pages {
        let args = [page, "--help"];
        let args = if page.is_empty() { &args[1..] } else { &args };
        let help = stdout_of(&scratch.exits(0, &dir, args));
        for part in ["Example:", "Exit codes:", "Limits:", "exobrain git-save"] {
            assert!(help.contains(part), "{page}: {part}: {help}");
        }
    }
}

/// VERIFIES git-save:help-states-the-limits
#[test]
fn git_save_help_states_the_limits() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    let help = stdout_of(&scratch.exits(0, &repo, &["create", "--help"]));
    for word in [
        "ignored",
        "submodule",
        "nested",
        "staged",
        "LFS",
        "partial clone",
        "bare",
        "is gone",
    ] {
        assert!(help.contains(word), "{word}: {help}");
    }

    write(&repo.join(".gitignore"), ".env\n");
    write(&repo.join(".env"), "A=1\n");
    write(&repo.join("README.md"), "staged\n");
    scratch.git(&repo, &["add", "README.md"]);
    write(&repo.join("README.md"), "changed\n");
    scratch.repo("foo/nested");
    let id = scratch.create(&repo);
    assert_eq!(scratch.saved_file(&repo, &id, "README.md"), "changed\n");
    let view = scratch.json(&repo, &["view", &id]);
    let commit = text(&worktree(&view, &repo)["commit"]);
    let tree = ["ls-tree", "-r", "--name-only", &commit];
    let names = scratch.git(&scratch.parallel(&repo), &tree);
    assert!(names.contains(".gitignore"), "{names}");
    for absent in [".env", "nested/README.md"] {
        assert!(!names.lines().any(|name| name == absent), "{names}");
    }
}

/// VERIFIES git-save:output-serves-a-person-and-a-program
#[test]
fn git_save_output_serves_a_person_and_a_program_with_four_parts_of_an_error() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    let blocked = scratch.root().join("blocked");
    write(&blocked, "");
    let create = |args: &[&str]| {
        let mut create = scratch.git_save(&repo, args);
        create.env("XDG_STATE_HOME", &blocked).output().unwrap()
    };
    let out = create(&["create", "--json"]);
    let object: Value = serde_json::from_slice(&out.stderr).unwrap();
    let documented = [
        "schema_version",
        "kind",
        "message",
        "where",
        "why",
        "next_step",
    ];
    assert_eq!(keys(&object), documented.into());
    assert_eq!(object["schema_version"], 1);
    assert!(text(&object["where"]).starts_with(blocked.to_str().unwrap()));

    let error = stderr_of(&create(&["create"]));
    let mut lines = error.lines();
    let first = format!("exobrain git-save: {}", text(&object["message"]));
    assert_eq!(lines.next(), Some(first.as_str()));
    for (part, key) in [
        ("where: ", "where"),
        ("why:   ", "why"),
        ("hint:  ", "next_step"),
    ] {
        let line = format!("  {part}{}", text(&object[key]));
        assert_eq!(lines.next(), Some(line.as_str()));
    }

    // A part that is not known is null, and the text leaves it out.
    let out = scratch.exits(2, &repo, &["list", "--no-such-option", "--json"]);
    let object: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(keys(&object), documented.into());
    assert!(object["where"].is_null(), "{object}");
}

/// VERIFIES git-save:output-serves-a-person-and-a-program
#[test]
fn git_save_output_serves_a_person_and_a_program_with_each_restore_command() {
    let scratch = Scratch::new();
    let full = scratch.full_repo("full");
    let plain = scratch.repo("plain");
    for (repo, has_stash) in [(full, true), (plain, false)] {
        let id = scratch.create(&repo);
        let view = stdout_of(&scratch.exits(0, &repo, &["view", &id]));
        let restore = format!("exobrain git-save restore {}", &id[..12]);
        assert!(view.contains(&restore), "{view}");
        assert!(view.contains(&format!("{restore} --branch")), "{view}");
        for option in ["--stash", "--tag"] {
            let named = view.contains(&format!("{restore} {option}"));
            assert_eq!(named, has_stash, "{option}: {view}");
        }
    }
}

/// VERIFIES git-save:a-moved-repository-keeps-its-saves
#[test]
fn git_save_a_moved_repository_keeps_its_saves_for_a_reader_outside() {
    let scratch = Scratch::new();
    let repo = scratch.full_repo("foo");
    let id = scratch.create(&repo);
    let root = scratch.root();
    for command in [&["list"][..], &["view", &id], &["path"]] {
        let inside = scratch.exits(0, &repo, command);
        let args = [command, &["--of", "foo"]].concat();
        let outside = scratch.exits(0, &root, &args);
        // A command that the text names needs the option too.
        let outside = stdout_of(&outside).replace(" --of foo", "");
        assert_eq!(outside, stdout_of(&inside), "{command:?}");
    }
    scratch.exits(2, &root, &["restore", &id, "--of", "foo"]);
}
