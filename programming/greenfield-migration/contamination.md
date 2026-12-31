# Contamination

Contamination is any trace of the source project in the bundle or in the new repository: an identifier, a path, an old name, a copied structure, or a word that tells the new project it comes from a migration. Five records in the clean-room workspace guard against it, and two audits read them.

## The deny list

The deny list holds the words that must never appear in the bundle or in the new repository. [`templates/deny-list.txt`](./templates/deny-list.txt) states the format: one case-insensitive fixed string per line, `#` for a comment, and a blank line skipped. An entry also matches inside a longer word. The prefix `word:` makes an entry match only as a whole word. The prefix `allow:` makes a line an exception, as [Allow an exact name](#allow-an-exact-name) says.

A script generates the first list from the source:

- the symbols, from universal-ctags or tree-sitter, for the programming languages of the source only
- the paths and the file names, from `git ls-files`
- the name-bearing items, from the name map

Both read only the tracked files that the migration covers, so a build folder and the rest of a larger repository stay out. A person then tunes the list, as [Tune a long deny list](#tune-a-long-deny-list) says.

A short source name needs the whole-word form. A source named `aim` gives the entry `aim`, which also matches "claim", and the scan then fails on clean text. Replace the plain line with `word:aim`. A plain line that stays in the list still matches "claim".

A whole-word entry matches where no letter and no digit touches it. An underscore and a hyphen are boundaries:

- `word:aim` matches `aim`, `Aim.`, `AIM_NAME`, and `aim-launch`.
- It does not match `claim`, `aiming`, or `aim2`.
- It also misses a camel-case name such as `aimList`. Give each name that it misses, such as `aimList` or `aim2`, its own entry.

The list carries the migration vocabulary by default: rewrite, legacy, original, source project, and their kin. A short word such as port matches support, and it is a common word on its own too, so it enters only inside a phrase. The spec auditor deletes a word of that part only when it is a real feature of the new project, as "migration" can be in a database tool.

The deny list names the source, so it never enters the new repository. It lives in the workspace and goes when the workspace goes.

### Allow an exact name

An entry can match inside a name that another program or the stack fixes. A word of the migration vocabulary does so in `SSH_ORIGINAL_COMMAND` of OpenSSH. A source function `desktop_names` does so in `_NET_DESKTOP_NAMES`, a window property of the EWMH standard. No role can reword such a name. The list then takes an exception: the prefix `allow:` with the exact name, below a comment that says who fixes the name.

```text
# OpenSSH sets this variable for a forced command.
allow:SSH_ORIGINAL_COMMAND
```

A match that lies completely inside an occurrence of the exact text does not count. The text occurs only where no letter and no digit touches it, as for a whole-word entry. Each other match on the line still counts. With the entry `original` and this exception, the scan reports only the second of these lines:

```text
SSH_ORIGINAL_COMMAND
SSH_ORIGINAL_COMMAND  # the original way
```

An exception for a source name stands below the line `# Source names`, directly above that name:

```text
# EWMH fixes the name of this window property.
allow:_NET_DESKTOP_NAMES
desktop_names
```

These rules bind each exception:

- Only the spec auditor or the spec writer adds it. The build roles never do. The runner never does either, and [a runner that is also the spec writer](./roles.md#a-runner-that-is-also-the-spec-writer) adds it only for a name in a spec.
- The auditor judges each exception of the spec writer, at the audit and at each repeated source run, and removes one that breaks a rule of this list.
- It holds one exact name that another program or the stack fixes, or one whole line of the official text of a license. It never holds a common phrase, and its text is never itself a source name.
- A comment line directly above it names the program, the standard, or the license.
- An exception for a word of the vocabulary stands above the line `# Source names`. An exception for a source name stands directly above that name, also when its text holds a word of the vocabulary too.
- The bare word or the source name stays in the list. If a source name leaves the list, its exception and the comment leave too. If the exception also serves another source name, it moves above that name.

A correct sentence can hold such a word in the words of its writer, such as "Returns the original input". It gets no exception, and the writer rewords it.

### Tune a long deny list

A source can give more than a thousand names, and nobody reads such a list well line by line. Two questions decide each name:

- Is the name distinctive? Keep it. `jot_index` and `NoteStore` say where they come from.
- Can any program use the name? Delete it. Examples are `run`, `src`, `README.md`, and `parse_args`. The name of a test function that holds only plain words, such as `test_adds_a_note`, is common too.

The line `# Source names` splits the list. The migration vocabulary and its exceptions stand above it, and the source names and their exceptions stand below it. The scans of the rules of the host and of the shared rules beside the plan read only the part below the line. A source name above the line escapes these scans, and an exception for a source name above the line has no effect there. If the line is missing, the scan has no entry to match, and it exits 2.

A short name is no reason to delete an entry, because `word:<name>` keeps it out of longer words.

The runbook finds the common names in two passes, so that a person reads only the likely ones:

1. A pattern picks the names of one plain word and the names of test functions. The person rescues the distinctive ones, and a command deletes the rest.
2. A scan of the exobrain-tech shelf for the new language reports each entry that ordinary text of the new stack holds. It finds common names of more than one word, such as `parse_args`, and short names that longer words contain.

## The deny-list scan

`exobrain deny-scan --list <file> [--exclude <pathspec>...] [<path>...]` matches the deny list against the files under each path. It prints each match as `<file>:<line>: <entry>` on stdout, and each other line on stderr. It exits with one of three codes:

- 0: no file that it read holds an entry.
- 1: at least one line holds an entry.
- 2: an error stopped the scan, for example a missing list, a wrong path, or a file that it cannot read. The scan proves nothing. Correct the call or the path, and run it again. Never read this code as a pass.

The scan reads each file that the call names, tracked or not. In a folder inside a repository, it reads only the tracked files. If a path of the call gives nothing to read, the scan prints `exobrain deny-scan: skipped <path>: <reason>`, for example `git tracks no file under it`. The hook of the workspace prints such a line while the bundle holds only the excluded files of sdd, and it still passes. prek shows the output of a hook that passes only with `--verbose`.

In a folder outside git, such as the folder of the plan, the scan prints a skipped line for each entry that it did not read. A symbolic link and a file with a NUL byte are examples. The exit code stays 0, so the reviewer reads the output too. The result does not cover a skipped entry. A plan needs only text files, so the reviewer returns each skipped entry to the build lead, who removes it. The line `<path> holds no file to scan` means that the folder is empty, and the reviewer returns it too.

The scan runs at three points:

- In the workspace, the published `deny-scan` hook runs it on each commit over the bundle, the stack sheet, `read-log-build.md`, and `reviewed-rules.txt`.
- On the plan of the build, the reviewer runs it before the first slice and after each change of the plan. The folder of the plan holds only that plan and lies outside every git repository, so the scan reads the whole folder. Never name the folder above the plan, because the other plans there can hold any word. The runner gives the queue item of the build to the reviewer, who reads it.
- On the new repository, it always runs from the workspace. The runner runs it after each copy of the specs and after the tests land. The reviewer runs it on each slice, with the slice head checked out, and once at the close. The list stays outside the new repository.

## The scan excludes

The files that a tool renders hold words of the migration vocabulary. The specs, the skills, and the configuration of sdd hold "original" and "rewrite". The skills of release-kit hold "legacy", and each `flake.lock` holds the key `original`. A scan that reads them fails on a clean repository, and no role can fix a file that its tool owns. The text of a standard license can hold such a word too. Apache-2.0 holds "original", no tool rendered it, and nobody can reword it. `scan-excludes.txt` in the workspace therefore lists both classes of files, one `--exclude=<path>` per line, and each scan of a repository passes the list.

- For sdd, the list holds each file that the landing installed. It leaves out `AGENTS.md`, `.pre-commit-config.yaml`, and the root `.markdownlint-cli2.jsonc`, which each project edits, and the manifest of sdd, which holds the time of the landing.
- For another tool, the list holds only the files that the tool rendered whole and that the scan of the scaffold reports.
- For a standard license, the list holds only a file with the unchanged official text that the scan reports, such as `LICENSE-APACHE`. Before a role adds it, that role [compares it with the official text](#compare-a-license-with-the-official-text).

An excluded file is a hole in the guard as soon as somebody edits it, so these conditions hold:

- The list holds only exact paths. It never holds a folder or a glob.
- An excluded file stays as its tool rendered it, and a license stays as its official text. A role that edits one removes its line first, from the list and from the `args` of the workspace hook, and the scan then reads the file. A role that never writes the workspace asks the spec auditor to remove the line.
- The spec auditor in the workspace and the reviewer in the new repository compare each listed file with its recorded commit. `sdd verify` does not prove it, because it passes when an adopted spec changed.
- The two repositories land the same sdd version. Otherwise, each repository has its own list, as [Two versions of sdd](#two-versions-of-sdd) says.
- The list stays in the workspace and never enters the new repository.

The comparison reads two commits. For a file of sdd, it reads the tag `sdd-landed` of the workspace. For a file of another tool and for a license, it reads the commit of the new repository that `rendered-commit.txt` in the workspace names. At first, that is the trunk commit of the scaffold. The reviewer runs this command in the workspace, and it prints each listed file that differs:

```sh
sed 's/^--exclude=//' scan-excludes.txt | while read -r f; do { git show "sdd-landed:$f" 2>/dev/null || git -C ../<new-project> show "$(cat rendered-commit.txt):$f"; } | cmp -s - "../<new-project>/$f" || echo "$f"; done
```

The spec auditor runs this command for the workspace itself:

```sh
git diff --name-only sdd-landed -- $(sed 's/^--exclude=//' scan-excludes.txt)
```

A tool can render a listed file again, for example `flake.lock` at an input update. A role can also replace the copy of a license. The new file gets a new base in this order, so that an edit of any other listed file never gets one:

1. The role that runs the tool commits the output alone. A role that replaces a license commits the license alone.
2. The reviewer runs the comparison against the old commit. It prints only files of that tool, or only the license.
3. The reviewer runs the check of the tool on the new commit, in the new repository. Where a tool has no check, the reviewer reads the diff of the file. For a license, the check is the comparison with the official text.
4. After the reviewer passes the commit and it is on the trunk, the spec auditor writes the trunk commit to `rendered-commit.txt`. The comparison then prints nothing.

A commit of its own proves only which files changed. The check of the tool gives evidence that the tool wrote the bytes, and the check of a license shows that the text is the official one:

| Tool                    | Check                                                                                              | What it finds                                                                                                         | What it does not prove                                                                                                                        |
| ----------------------- | -------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| release-kit             | `rk status --check --target "$PWD"`, with no `DRIFT` or `PENDING` line that names the file         | A rendered file that differs from what this version of `rk` renders, also when its digest in the manifest changed too | Anything about a file that the project owns, such as a seeded `flake.nix`. The exit code is also 1 for an open setup step, so read the lines. |
| Nix                     | `nix flake archive --no-update-lock-file`, which exits 0                                           | A `flake.lock` that does not match `flake.nix`, and an input whose content does not match its hash                    | That nobody added a key, because Nix ignores an unknown key. Read the diff of the file too.                                                   |
| A license, with no tool | The comparison with [the official text](#compare-a-license-with-the-official-text), with no output | Each word that somebody added, removed, or changed                                                                    | That the project chose this license.                                                                                                          |

A file that the project edits never enters the list. In the scaffold, the runner rewrites the word there. If a tool owns a block of that file, the runner records the edit as the tool allows. If the stack fixes a name that holds the word, such as `legacyPackages` in a flake, the spec auditor [adds an exception](#allow-an-exact-name).

The handbook refuses a shorter default vocabulary, because that weakens the guard of every migration.

### Compare a license with the official text

The runner does this comparison in the workspace, before a license enters the list. If a license enters it later, the spec auditor does it. `<official-text>` is the address of the text:

- For Apache-2.0, it is `https://www.apache.org/licenses/LICENSE-2.0.txt`.
- For another license, it is `https://raw.githubusercontent.com/spdx/license-list-data/main/text/<id>.txt`, the text of the [SPDX license list](https://spdx.org/licenses/), with the SPDX identifier as `<id>`.

The command compares the two texts word by word, so spaces and line breaks do not count:

```sh
diff <(curl -fsSL <official-text> | tr -s '[:space:]' '\n' | sed '/^$/d') <(tr -s '[:space:]' '\n' < ../<new-project>/<license-file> | sed '/^$/d')
```

Expected: no output. Each line that it prints is a word that differs. If `curl` prints an error, the command did not read the official text, and it proves nothing.

A license file with a filled-in copyright line is not the unchanged text. For Apache-2.0, the command then prints this:

```text
1499,1503c1499,1501
< [yyyy]
< [name
< of
< copyright
< owner]
---
> 2027
> Ana
> Silva
```

The runner then does one of these:

- If the license does not need the line in this file, the runner puts the official text back, and the copyright line goes in another file, such as `NOTICE` or `README.md`. The appendix of Apache-2.0 is a template for the header of a source file, so its text stays as it is. Then the runner repeats the comparison.
- If the line must stay, the file never enters the list, and the scan reads it. For each line of the official text that the scan reports, the spec auditor [adds an exception](#allow-an-exact-name) that holds the whole line. Copy the line from the official text, not from the file. For Apache-2.0 and the entry `original`, these are the lines:

  ```text
  # Apache-2.0, a line of the official text.
  allow:represent, as a whole, an original work of authorship. For the purposes
  # Apache-2.0, a line of the official text.
  allow:the original version of the Work and any modifications or additions
  ```

### Two versions of sdd

The workspace and the new repository each run their own `sdd`:

- The workspace runs the `sdd` of the host, because the clean-room skill is a skill of a host tool. The landing, the hooks, and each `sdd` command in the workspace use that copy.
- The new repository pins `sdd` as a dev dependency. Its landing, its hooks, and its `sdd verify` use that copy, in the dev environment of the new repository.

The scaffold pins the version that the workspace landed, so one list serves both. If the host moves to a newer `sdd` during the migration, that `sdd` prints a warning in the workspace and still runs. Do not upgrade the workspace. An older `sdd` refuses to run there, so install the landed version on the host again.

If the new repository lands another version, or upgrades its `sdd` during the build, it gets its own list:

1. The runner writes the list from the commit that landed sdd in the new repository. The list has its own name, `scan-excludes-new.txt`:

   ```sh
   git -C ../<new-project> diff-tree -r --root --no-commit-id --name-only <landing-commit> | grep -vxE 'AGENTS\.md|\.markdownlint-cli2\.jsonc|\.pre-commit-config\.yaml|\.spec-driven-docs/manifest\.json' | sed 's/^/--exclude=/' > scan-excludes-new.txt
   ```

2. The runner adds each line for a file of another tool or for a license, such as `--exclude=flake.lock`, to that list.
3. Each scan of the new repository reads `scan-excludes-new.txt`. The hook and the scans of the workspace keep `scan-excludes.txt`.
4. The reviewer compares each file with the commit in `rendered-commit.txt`, and never with `sdd-landed`:

   ```sh
   sed 's/^--exclude=//' scan-excludes-new.txt | while read -r f; do git -C ../<new-project> show "$(cat rendered-commit.txt):$f" | cmp -s - "../<new-project>/$f" || echo "$f"; done
   ```

An upgrade of `sdd` in the new repository renders listed files again, so it follows the order above for a new base.

## The rules of the host

A coding agent loads more than its brief. It also loads the rules of its host and its user into each session, such as a global rules folder. When such a rule names or describes the source, the build side sees it. No wall of the workspace stops it, and no scan finds an idea without its name.

The runner looks at these rules before the first session of the build side, by the runbook:

- The scan reads only the source names of the deny list, because ordinary rules hold words of the migration vocabulary.
- The scan reads a copy of the rules, made outside every git repository. In a folder, `exobrain deny-scan` skips a symbolic link. In a folder inside a repository, it also leaves out each file that git does not track, with no line for it. A rules folder often holds both.
- The runner also reads each rule for a description of the source without its name.

If the sessions can work without a rule that shows the source, the operator leaves it out for the build side. If they need it, the rule stays as an accepted limit. The runner records it in `accepted-limits.md` of the workspace, one line per rule:

```text
- <path of the rule>: shows <what it shows of the source>. The sessions need it, because <reason>.
```

The file also holds each row of the parity map that no way of the source run shows and that the operator accepts, by [The ways of a kept row](./tests-and-the-source-run.md#the-ways-of-a-kept-row). The runner writes one line per rule ID:

```text
- `<rule-id>`: no way of the source run shows it. The operator accepts it, because <reason of the operator>.
```

The file can name the source, so no role of the build side reads it, and no brief and no line of `read-log-build.md` speaks of it. It never enters the new repository, and it goes when the workspace goes.

Three rules of the skill hold in every migration, so their presence tells a session nothing:

- The rules of the host and of the user say how the session works. They are never an input for the product.
- A tool of the host that does what the new project will do serves only the work of the session. The session can run it for that work, and its output is never an input for the product. The session never reads its source, its help, or its docs for the design, also when a spec names the tool.
- The reviewer traces each behavior of the plan and of the code to a rule ID. A behavior with no rule ID is a finding, also when the scan prints nothing. This check catches an idea that no word shows.

## The facts of an outside program

An outside program is a program that the product calls, such as `git`. The specs state what the product does with it. They do not have to repeat its options, its events, or its file formats, because its public documentation holds them.

The build lead, the test writer, the builder, and the reviewer can read the official public documentation and the help text of an outside program that a spec or an interface contract names. They read it for facts only, such as an option, an event, or a file format. It is never a source of behavior for the product. Each behavior still needs its rule ID, and a fact needs none.

These limits hold:

- The source is never an outside program, under any of its names.
- [The rules of the host](#the-rules-of-the-host) stay. Nobody reads the docs or the help of a host tool that does what the new project will do, also when a spec names it.
- If a page or a help text turns out to show the source, it counts as a closed path of [the read log](#the-read-log), and the session stops.
- If a contract says that it holds every fact of a program, no build role opens the documentation or the help of that program.

The build side cannot learn the facts itself when a program has no public documentation, when its documentation shows the source, or when a limit closes it. The spec writer then puts the needed facts into the interface contract before the build. They say what that program accepts and returns, never how the source uses it. The contract also says that it holds every fact of the program that the product needs. [Spec bundle](./spec-bundle.md#the-facts-of-an-outside-program-in-a-contract) gives the form.

At the audit of the bundle, the spec auditor looks at each outside program that a contract names. The contract holds the facts, or public documentation exists that the build side can read. A gap returns to the spec writer. If a gap shows up during the build, the session stops and reports the missing fact, and the gap takes [the return path](./tests-and-the-source-run.md#the-return-path-of-a-wrong-rule).

Each session notes each page and each help command in the read log of its side.

## Trials of an outside program

A trial runs an outside program to find out a fact. If a protection rests on a fact, try the fact. These rules hold for each trial:

- From the first trial on, use a network of loopback only and a throwaway home. A stop on a missing address is not enough, because the program can call public addresses itself.
- Never give a real login to a stand-in, a test program that takes the place of a real program or service.
- Run the trial without the protection first. It must show the harm.
- Repeat the decisive case with the committed program and no extra argument.

## The parity map

The parity map records the decision of each source feature, and maps the feature to its bundle feature and to the test that proves it. The decision is `kept`, `changed`, or `dropped`. A feature that the operator adds has the decision `added` and no source feature. The map lets a fresh session continue the first conversation, and it proves that every kept feature is in the new program. [`templates/parity-map.md`](./templates/parity-map.md) is its skeleton.

The spec auditor names the test of each row before the build, and marks each row as proven after the last slice:

1. In the first conversation, the spec writer writes one row per feature, and saves each decision when the operator makes it.
2. At the audit of the bundle, the auditor makes sure that no source feature lacks a row. The auditor writes the bundle feature and the rule ID of each row, and sets it to `open`. A dropped feature has `-` in these columns.
3. At the source run, the auditor writes the test of each row, and after it [the way that judged the row](./tests-and-the-source-run.md#the-ways-of-a-kept-row). A row with no test returns to the test writer, unless [only a reviewer proves its rules](./tests-and-the-source-run.md#a-row-that-only-a-reviewer-proves).
4. After the last slice, a fresh auditor session runs every test on the new program, and sets each row with passing tests to `proven`. A rule that only a reviewer proves needs its line in [the reviewed rules](#the-reviewed-rules). The way in the `Test` cell stays as it is, because it speaks of the source and `proven` speaks of the new program. A row that stays `open` starts another slice, except a row whose mark [can stay](./tests-and-the-source-run.md#the-tests-of-a-later-slice).

The map names the source, so the builder and the reviewer cannot edit it. The handbook refuses an auditor session after each slice. The reviewer already runs the tests on each slice, so the extra session finds little.

The parity map lives only in the workspace, never in the bundle, because it names the source. The new project never learns what changed. The name map, [`templates/name-map.md`](./templates/name-map.md), sits beside it.

### The reviewed rules

`reviewed-rules.txt` of the workspace keeps what a reviewer confirmed for each rule that no test proves, so that the last auditor session can read it. The reviewer adds one line per rule ID when the slice passes:

```text
`<rule-id>`: confirmed in the slice <slice>. <what the reviewer confirmed>
```

The reviewer writes the file in the words of the specs, and the spec auditor only reads it. The `deny-scan` hook of the workspace scans it, so it carries no source name to the build side. It is not part of the read log, because the auditor never opens the log of the build side. It never enters the new repository.

## The read log

The read log records what each session read: one line per session, with its role, its date, the paths that it opened, and each page and help command of [an outside program](#the-facts-of-an-outside-program). A session that reads the source and then writes the new repository breaks the clean room, and the read log shows it. The one exception is a runner that is also the spec writer, inside [its limits](./roles.md#a-runner-that-is-also-the-spec-writer).

The log has one file for each side, because the line of a spec role names the source. A role reads, writes, and commits only the file of its side. The operator can read both. Write each path relative to the workspace, or with `~` for the home folder, because a hook of the workspace rejects a personal path.

`read-log-spec.md` is for the spec writer and the spec auditor:

```text
2027-01-04 spec-writer   read: ../jotter/  wrote: docs/specs/ parity-map.md
2027-01-05 spec-auditor  read: ../jotter/ docs/specs/  wrote: parity-map.md deny-list.txt
```

`read-log-build.md` is for the build lead, the test writer, the builder, and the reviewer. [A separate session for the scaffold](./roles.md#a-separate-session-for-the-scaffold) uses it too, with `scaffold` in the place of the role:

```text
2027-01-07 build-lead   read: docs/specs/  wrote: stack-sheet.md, the plan
2027-01-08 scaffold     read: stack-sheet.md ~/exobrain-tech/programming/project-bootstrap/  wrote: ../notewell/
2027-01-09 test-writer  read: docs/specs/ stack-sheet.md  wrote: ../notewell/tests/
2027-01-11 builder      read: docs/specs/ https://git-scm.com/docs/git-log `git log --help`  wrote: ../notewell/src/
```

Write a page as its full address, with no part after `#`. Write a help command in backquotes, as the session ran it.

These rules keep the source out of the build side:

- Every line that names the source goes in `read-log-spec.md`, whatever step writes it. The spec roles write such lines in the first conversation, at the audit, at each source run, at the close of the parity map, and on each return path during the build.
- The work of the runner is not a role, so the runner writes no line, also when it makes the scaffold itself. If it is also the spec writer, it writes its lines as `spec-writer` in `read-log-spec.md`, with each path of the new repository that it opened or wrote, and never opens `read-log-build.md`. If a runner, or a session with no role, records a step that reads the source, such as the similarity audit, that line also goes in `read-log-spec.md`.
- A line of `read-log-build.md` holds only the paths, the page addresses, and the help commands that the session can read, and the paths that it can write. If a build session opened another path, it stops. Its line then says `read: a closed path`, and the session gives the path only to the operator.
- The `deny-scan` hook of the workspace reads `read-log-build.md`, so a commit of a source name in it fails. The session then follows the rules for [a refused line](#a-refused-line).
- No build role opens `read-log-spec.md`, not even to find out if its session is fresh. A session that worked on one side and then takes a role of the other side does not see its old line. The session therefore looks at its own conversation first. It stops if it held another role or read a file of the other side.

No tool proves that a clean room is clean, and a model can hold the source in its training data. The read log is the best record that the method offers.

### A refused line

The `deny-scan` hook prints an entry only where it matches, so a refusal shows only a word that the scanned files already hold. The session learns that the word is on the list. This is an accepted limit, and no option of the scan hides the entry.

These rules bind each session that writes in `read-log-build.md`:

- The build lead, the test writer, the builder, and the scaffold session never open the deny list. The reviewer opens it for its scans.
- No session commits or scans other words to find more entries. The scans that the role of the reviewer requires stay as they are.
- If the refused word is a loose word of the session, the session takes it out of the line and goes on in its role.
- If the word is part of a path, a page address, or a help command, the session gives the line to the runner. The spec auditor judges the word before the session commits the line, as for [a match in a test](./roles.md#who-fixes-each-finding).
- The session tells the runner about each refusal. If it reaches the runner only through another build session, such as the build lead, it writes the refused line to a file outside the workspace and the new repository. The other session passes on only the path of that file, so it sees no entry of the list.
- If the entry stands below the line `# Source names`, the runner gives the refusal to the spec auditor. The auditor judges how the word came into the line, and deletes an entry that any program can use. Nobody tells the session that the word is a source name.

## The similarity audit

A rename defeats the deny list. A structural similarity audit catches a renamed copy, and it runs when the source and the new project share a language. [JPlag](https://github.com/jplag/JPlag) and [Dolos](https://dolos.ugent.be/) both compare token structure and survive renames, but only inside one language. No mature tool compares across languages, so a migration to a new language relies on the deny list, the read log, and the review.

The copy of the source and the report hold the code of the source. The runner deletes both as soon as the audit has its result, before a session of the build side opens again. If the runner is also the spec writer, [somebody else](./roles.md#a-runner-that-is-also-the-spec-writer) does the audit and deletes both.

A license scan with ScanCode toolkit finds copied notices and snippets. A low score is evidence, not proof: renamed variables give surface variation, not originality.

### Get JPlag

JPlag is a prerequisite only for a migration inside one language. The [README of JPlag](https://github.com/jplag/JPlag#download-and-installation) and its [latest release](https://github.com/jplag/JPlag/releases/latest), both read on 2026-12-27, give these facts:

- JPlag needs Java SE 25. `java -version` prints the version of the host.
- The latest release is 6.3.0. Download its file `jplag-6.3.0-jar-with-dependencies.jar`, which is the `<jplag-jar>` of the runbook.
- `java -jar <jplag-jar> -l <language>` runs it. The README lists the name of each language, such as `rust` or `python3`.
- `-M RUN` writes the report `results.jplag` and opens no viewer. `java -jar <jplag-jar> -M VIEW results.jplag` opens the report in a local viewer.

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

3. The builder named a helper after a bash function of the source. The line of the builder in `read-log-build.md` names no path outside its role, so the name came from elsewhere, possibly from training data. The deny list caught it because ctags listed `jot_index`.
4. The reviewer fails the slice. The builder renames the helper by the idioms of Rust, and the scan exits 0.
5. The reviewer adds a line to `read-log-build.md` for the review session.

## References

- [Roles](./roles.md) states who runs each record.
- [`runbook.md`](./runbook.md) places each scan in the order of the work.
