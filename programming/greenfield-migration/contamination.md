# Contamination

Contamination is any trace of the source project in the bundle or in the new repository: an identifier, a path, an old name, a copied structure, or a word that tells the new project it comes from a migration. Five records in the clean-room workspace guard against it, and two audits read them.

## The deny list

The deny list holds the words that must never appear in the bundle or in the new repository. [`templates/deny-list.txt`](./templates/deny-list.txt) states the format: one case-insensitive fixed string per line, `#` for a comment, and a blank line skipped.

A script generates the first list from the source:

- the symbols, from universal-ctags or tree-sitter
- the paths and the file names, from `git ls-files`
- the name-bearing items, from the name map

A person then edits it. A generated list holds common words, such as `main` or `run`, that every program uses, and a person deletes them.

The list carries the migration vocabulary by default: rewrite, legacy, original, source project, and their kin. A fixed string matches inside a longer word, so a short word such as port, which matches support, enters only inside a phrase. The spec auditor tunes that part, because a word like "migration" can be a real feature of the new project, for example in a database tool.

The deny list names the source, so it never enters the new repository. It lives in the workspace and goes when the workspace goes.

## The deny-list scan

`exobrain deny-scan --list <file> [--exclude <pathspec>...] [<path>...]` matches the deny list against the files under each path. It prints each match as `<file>:<line>: <entry>` on stderr, and it exits 0 with no match and 1 with a match.

The scan runs at three points:

- In the workspace, the published `deny-scan` hook runs it on each commit over the bundle and the stack sheet.
- On the plan of the build, the reviewer runs it before the first slice and after each change of the plan. The plan folder lies outside every git repository, so the scan reads the whole folder. In a folder inside a repository, it reads only the tracked files.
- On the new repository, the reviewer runs it from the workspace on each slice and once at the close, with the slice head checked out. The list stays outside the new repository.

## The scan excludes

The specs, the skills, and the configuration that sdd installs hold words of the migration vocabulary, such as "original" and "rewrite". A scan that reads them fails on a clean repository. `scan-excludes.txt` in the workspace therefore lists each file that sdd installed, one `--exclude=<path>` per line, and each scan command passes the list. The list leaves out `AGENTS.md` and `.pre-commit-config.yaml`, which each project edits, and the manifest of sdd, which holds the time of the landing.

An excluded file is a hole in the guard as soon as somebody edits it, so these conditions hold:

- The list holds only the exact paths of files that sdd installed. It never holds a folder or a glob.
- An excluded file stays as sdd installed it. A role that edits one removes its line first, from the list and from the `args` of the workspace hook, and the scan then reads the file. A role that never writes the workspace asks the spec auditor to remove the line.
- The spec auditor in the workspace and the reviewer in the new repository make sure that no listed file differs from the commit that landed sdd. `sdd verify` does not prove it, because it passes when an adopted spec changed.
- The two repositories land the same sdd version. Otherwise, each repository has its own list, and the comparison reads the landing commit of that repository.
- The list stays in the workspace and never enters the new repository.

This command runs in the workspace and prints each listed file that differs from the landing. The workspace tags its landing commit `sdd-landed`. The reviewer writes `../<new-project>` for `<repository>`, and the spec auditor writes `.`:

```sh
sed 's/^--exclude=//' scan-excludes.txt | while read -r f; do git show "sdd-landed:$f" | cmp -s - "<repository>/$f" || echo "$f"; done
```

The handbook refuses a shorter default vocabulary, because that weakens the guard of every migration.

## The parity map

The parity map records the decision of each source feature, and maps the feature to its bundle feature and to the test that proves it. The decision is `kept`, `changed`, or `dropped`. A feature that the operator adds has the decision `added` and no source feature. The map lets a fresh session continue the first conversation, and it proves that every kept feature is in the new program. [`templates/parity-map.md`](./templates/parity-map.md) is its skeleton.

The spec auditor names the test of each row before the build, and marks each row as proven after the last slice:

1. In the first conversation, the spec writer writes one row per feature, and saves each decision when the operator makes it.
2. At the audit of the bundle, the auditor makes sure that no source feature lacks a row. The auditor writes the bundle feature and the rule ID of each row, and sets it to `open`. A dropped feature has `-` in these columns.
3. At the source run, the auditor writes the test of each row. A row with no test returns to the test writer.
4. After the last slice, a fresh auditor session runs every test on the new program, and sets each row with passing tests to `proven`. A row that stays `open` starts another slice.

The map names the source, so the builder and the reviewer cannot edit it. The handbook refuses an auditor session after each slice. The reviewer already runs the tests on each slice, so the extra session finds little.

The parity map lives only in the workspace, never in the bundle, because it names the source. The new project never learns what changed. The name map, [`templates/name-map.md`](./templates/name-map.md), sits beside it.

## The read log

The read log records what each session read: one line per session, with its role, its date, and the paths that it opened. A session that reads the source and then writes the new repository breaks the clean room, and the read log shows it.

```text
2027-01-04 spec-writer  read: ../jotter/  wrote: _docs/specs/ parity-map.md
2027-01-07 build-lead   read: _docs/specs/  wrote: stack-sheet.md, the plan
2027-01-09 test-writer  read: _docs/specs/ stack-sheet.md  wrote: ../notewell/tests/
```

No tool proves that a clean room is clean, and a model can hold the source in its training data. The read log is the best record that the method offers.

## The similarity audit

A rename defeats the deny list. A structural similarity audit catches a renamed copy, and it runs when the source and the new project share a language. [JPlag](https://github.com/jplag/JPlag) and [Dolos](https://dolos.ugent.be/) both compare token structure and survive renames, but only inside one language. No mature tool compares across languages, so a migration to a new language relies on the deny list, the read log, and the review.

A license scan with ScanCode toolkit finds copied notices and snippets. A low score is evidence, not proof: renamed variables give surface variation, not originality.

## Worked scenario

The reviewer of `notewell` judges a slice of the `list` command.

1. The reviewer runs the scan from the workspace:

   ```sh
   exobrain deny-scan --list deny-list.txt $(cat scan-excludes.txt) ../notewell
   ```

2. The scan prints one match and exits 1:

   ```text
   ../notewell/src/list.rs:14: jot_index
   ```

3. The builder named a helper after a bash function of the source. The read log shows that the builder never read the source, so the name came from elsewhere, possibly from training data. The deny list caught it because ctags listed `jot_index`.
4. The reviewer fails the slice. The builder renames the helper by the idioms of Rust, and the scan exits 0.
5. The reviewer adds a line to the read log for the review session.

## References

- [Roles](./roles.md) states who runs each record.
- [`runbook.md`](./runbook.md) places each scan in the order of the work.
