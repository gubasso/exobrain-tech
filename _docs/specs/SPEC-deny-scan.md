# Deny-Scan Specification

<!--TOC-->

- [Purpose](#purpose)
- [Requirements](#requirements)
  - [`deny-scan:reads-the-list` — deny-scan reads one fixed string per line](#deny-scanreads-the-list--deny-scan-reads-one-fixed-string-per-line)
    - [Scenario: A list names a symbol in lowercase](#scenario-a-list-names-a-symbol-in-lowercase)
    - [Scenario: A source has a short name](#scenario-a-source-has-a-short-name)
  - [`deny-scan:allows-an-exact-name` — deny-scan allows an exact name that the list states](#deny-scanallows-an-exact-name--deny-scan-allows-an-exact-name-that-the-list-states)
    - [Scenario: A name of another program holds an entry](#scenario-a-name-of-another-program-holds-an-entry)
    - [Scenario: A longer name holds the text of an exception](#scenario-a-longer-name-holds-the-text-of-an-exception)
  - [`deny-scan:scans-the-tracked-files` — deny-scan scans the files that git tracks](#deny-scanscans-the-tracked-files--deny-scan-scans-the-files-that-git-tracks)
    - [Scenario: A reviewer scans the new repository from the workspace](#scenario-a-reviewer-scans-the-new-repository-from-the-workspace)
  - [`deny-scan:scans-a-named-file` — deny-scan scans each file that the call names](#deny-scanscans-a-named-file--deny-scan-scans-each-file-that-the-call-names)
    - [Scenario: A hook names a file before the first commit of it](#scenario-a-hook-names-a-file-before-the-first-commit-of-it)
  - [`deny-scan:names-a-path-with-nothing-to-read` — deny-scan names a path that gives nothing to read](#deny-scannames-a-path-with-nothing-to-read--deny-scan-names-a-path-that-gives-nothing-to-read)
    - [Scenario: A hook scans an empty bundle](#scenario-a-hook-scans-an-empty-bundle)
  - [`deny-scan:scans-a-path-outside-git-whole` — deny-scan scans a named path outside git whole](#deny-scanscans-a-path-outside-git-whole--deny-scan-scans-a-named-path-outside-git-whole)
    - [Scenario: A reviewer scans a folder of notes that no repository holds](#scenario-a-reviewer-scans-a-folder-of-notes-that-no-repository-holds)
    - [Scenario: A named folder holds a repository](#scenario-a-named-folder-holds-a-repository)
  - [`deny-scan:exit-codes` — deny-scan exits by what it found](#deny-scanexit-codes--deny-scan-exits-by-what-it-found)
    - [Scenario: The list path is wrong](#scenario-the-list-path-is-wrong)
    - [Scenario: The repository of a path is broken](#scenario-the-repository-of-a-path-is-broken)

<!--TOC-->

## Purpose

These rules govern `exobrain deny-scan`, the verb of the `exobrain` binary that matches a deny list against the files that git tracks, each file that the call names, and a named folder outside git. This spec owns the format of the list, the scope of the scan, its report, and its exit codes. `programming/greenfield-migration/` states where a list comes from and when the scan runs. The hook `deny-scan`, which this repository publishes in `.pre-commit-hooks.yaml`, runs the verb with the list and the paths that a project names in its `args`. `SPEC-cli.md` owns the rest of the binary, its output streams included.

## Requirements

### `deny-scan:reads-the-list` — deny-scan reads one fixed string per line

When `exobrain deny-scan --list <file>` runs, the scan MUST read the list as one entry per line, except a line that `deny-scan:allows-an-exact-name` owns. It trims each line. It skips a blank line and a line that starts with `#`. Each entry is a fixed string, never a pattern, and it matches without regard to case. A plain entry matches inside a longer word too. The scan folds the case of the entry and of each line with the Unicode lowercase mapping. A list that holds no entry is an error, because a scan with nothing to match proves nothing.

A line that starts with the prefix `word:`, in any case, is a whole-word entry. Its fixed string is the text after the prefix, trimmed, and it can hold a phrase. The scan MUST match it only where the character before the match and the character after it are each absent or not a Unicode letter or digit. An underscore, a dot, and a hyphen are therefore boundaries. An occurrence inside a longer word does not hide a whole word on the same line. A prefix with no text after it is an error that names its line. A plain entry and a whole-word entry with the same text are two entries.

#### Scenario: A list names a symbol in lowercase

- GIVEN a list with the comment line `# helpers`, a blank line, and the entry `jot_index`
- WHEN a tracked file holds `JOT_INDEX = 1` on one line and `helpers` on another
- THEN the scan reports the first line with the entry `jot_index`, and reports nothing for the second

#### Scenario: A source has a short name

- GIVEN a list with the entry `word:aim`
- WHEN a tracked file holds `claim`, `aiming`, and `aim2` on its first line, `claim aim` on its second, and `AIM_NAME` on its third
- THEN the scan reports the second and the third line with the entry `word:aim`, and reports nothing for the first

Verify: `cargo nextest run -E 'test(deny_scan_reads_the_list)'`

### `deny-scan:allows-an-exact-name` — deny-scan allows an exact name that the list states

When a line of the list starts with the prefix `allow:`, in any case, the scan MUST read it as an exception and not as an entry. The text of the exception is the text after the prefix, trimmed. It is a fixed string that can hold a phrase, and the scan folds its case as it folds the case of an entry. An exception covers one exact name, such as the name of a setting of another program that holds a word of the list. `programming/greenfield-migration/` states who adds one.

When a match of an entry lies completely inside one occurrence of an exception, the scan MUST NOT count that match. The text occurs only where the boundaries of a `word:` entry hold on both sides of it. These rules bind the exception:

- It applies to a plain entry and to a `word:` entry. The scan judges the boundaries of a `word:` entry first.
- Each other match on the same line counts, also a match of the same entry.
- A match that is only partly inside an occurrence counts. Two occurrences never join to cover one match.
- When an exception has the text of a plain entry, a match inside a longer word still counts.

The scan MUST NOT print an exception or say that one applied. An exception that matches nothing is no error. A list that holds only exceptions holds no entry, so it is an error. A prefix with no text after it is an error that names its line.

#### Scenario: A name of another program holds an entry

- GIVEN a list with the entry `original` and the exception `allow:SSH_ORIGINAL_COMMAND`
- WHEN a tracked file holds `SSH_ORIGINAL_COMMAND` on its first line and `SSH_ORIGINAL_COMMAND  # the original way` on its second
- THEN the scan reports the second line once with the entry `original`, and prints nothing for the first

#### Scenario: A longer name holds the text of an exception

- GIVEN a list with the entry `legacy` and the exception `allow:legacy_tiocsti`
- WHEN a tracked file holds `dev.tty.legacy_tiocsti` on its first line and `my2legacy_tiocsti` on its second
- THEN the scan reports only the second line, because a digit touches the text there

Verify: `cargo nextest run -E 'test(deny_scan_allows_an_exact_name)'`

### `deny-scan:scans-the-tracked-files` — deny-scan scans the files that git tracks

`exobrain deny-scan --list <file> [<path>...] [--exclude <pathspec>]` MUST scan only the files that `git ls-files` names under each folder of the call that lies in a git repository, or under the current folder when the call names no path. A folder can lie in another repository than the current folder. An untracked file, an ignored file, and a build output under it are out of scope. Each `--exclude` is a git pathspec from the root of the repository that holds the path, and the call can repeat it. Under a folder, the scan skips a tracked file that the work tree no longer holds, a file that is not a regular file, and a file that holds a NUL byte.

Two other rules own the other paths. `deny-scan:scans-a-named-file` owns a path that is a file, and `deny-scan:scans-a-path-outside-git-whole` owns a path that lies outside every repository.

For each line that holds an entry, the scan MUST print `<file>:<line>: <entry>` on stdout, because the matches are the result of the scan. Every other line of the scan goes to stderr. `<file>` is the path of the call joined with the path that git names, `<line>` counts from 1, and `<entry>` is the entry as the list writes it. A line that holds two entries prints two lines. The scan prints the entry and never the matched line, so the report repeats no text around the match.

#### Scenario: A reviewer scans the new repository from the workspace

- GIVEN a workspace that holds the list, and a new repository at `../notewell` whose tracked `src/list.rs` holds `jot_index` on line 14
- WHEN the reviewer runs `exobrain deny-scan --list deny-list.txt ../notewell` in the workspace
- THEN stdout holds the one line `../notewell/src/list.rs:14: jot_index`, and stderr stays empty

Verify: `cargo nextest run -E 'test(deny_scan_scans_the_tracked_files)'`

### `deny-scan:scans-a-named-file` — deny-scan scans each file that the call names

When a path of the call is a file, the scan MUST read it, also when git does not track it or ignores it. The caller named the file, so a pass that skips it in silence is wrong. The scan reports each match as `deny-scan:scans-the-tracked-files` states. A file that the call names and that a named folder also holds is read once.

An `--exclude` wins over a named file in a repository. The pathspec matches the path that the call names, tracked or not. A hook can then name a file in its `args` and leave it out by the shared list of excludes.

The scan MUST follow a symbolic link that the call names, tracked or not. A link to a file is read as that file, and the report holds the path of the link. An `--exclude` reads the path of the link too, in the repository that holds the link. A link to a folder follows the rule of the folder that it points to.

A named path that does not exist is an error. A broken link is such a path, and so is a tracked file that the work tree no longer holds.

#### Scenario: A hook names a file before the first commit of it

- GIVEN a workspace whose `stack-sheet.md` is untracked and holds `jot_index` on line 2
- WHEN a hook runs `exobrain deny-scan --list deny-list.txt stack-sheet.md`
- THEN stdout holds `stack-sheet.md:2: jot_index`, and the scan exits 1

Verify: `cargo nextest run -E 'test(deny_scan_scans_a_named_file)'`

### `deny-scan:names-a-path-with-nothing-to-read` — deny-scan names a path that gives nothing to read

When the scan reads no file under a path of the call in a repository, it MUST print `exobrain deny-scan: skipped <path>: <reason>` on stderr. The line does not change the exit code, so an empty folder still passes. The table gives each reason:

| Path                   | State                                                          | Reason                                                                                      |
| ---------------------- | -------------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| A file                 | An `--exclude` matches it                                      | `an --exclude matches it`                                                                   |
| A file                 | It holds a NUL byte                                            | `it holds a NUL byte`                                                                       |
| Not a file or a folder | It is a socket, a pipe, or a device                            | `not a regular file`                                                                        |
| A folder               | Git tracks no file under it                                    | `git tracks no file under it`                                                               |
| A folder               | Git tracks files under it, and an `--exclude` matches each one | `an --exclude matches each file that git tracks under it`                                   |
| A folder               | The scan skips each tracked file that remains                  | `each file that git tracks under it is deleted, is not a regular file, or holds a NUL byte` |

A call that names no path scans the current folder, so it follows the rule of a folder, with `.` as its path. When the scan reads at least one file under a folder in a repository, it prints no line for the files that it skips there.

#### Scenario: A hook scans an empty bundle

- GIVEN a workspace where the one tracked file under `_docs/specs` is `_docs/specs/SPEC-guides.md`
- WHEN a hook runs `exobrain deny-scan --list deny-list.txt --exclude=_docs/specs/SPEC-guides.md _docs/specs`
- THEN stderr holds `exobrain deny-scan: skipped _docs/specs: an --exclude matches each file that git tracks under it`, and the scan exits 0

Verify: `cargo nextest run -E 'test(deny_scan_names_a_path_with_nothing_to_read)'`

### `deny-scan:scans-a-path-outside-git-whole` — deny-scan scans a named path outside git whole

When a path of the call lies outside every git repository, the scan MUST read each regular file under it, hidden files included. A named file is read the same way. The scan reports each match as `deny-scan:scans-the-tracked-files` states. An `--exclude` does not apply to these files, because it is a pathspec of a repository. Only a path that the call names is scanned whole. A call that names no path and runs outside every repository is an error, so a hook that runs in the wrong folder fails.

The scan MUST treat a path as outside every repository only when both of these conditions hold:

- git reports that the path is not in a repository
- no folder at or above the path holds a `.git` entry, or both an `objects` and a `refs` folder

Git gives the same report for a broken repository, so its report alone proves nothing. Every other failure of git is an error.

The scan MUST print `exobrain deny-scan: skipped <path>: <reason>` on stderr for each entry under the path that it does not read. A skipped entry does not change the exit code. These entries have their own treatment:

- A symbolic link is skipped, because its target can lie outside the named path. A link that the call names itself is followed.
- A file that holds a NUL byte and a file that is not a regular file, such as a socket, are skipped.
- A nested git repository follows `deny-scan:scans-the-tracked-files`, with each `--exclude` read from its root. The scan prints one skipped line for the files that the repository does not track. A nested repository that is broken or has no work tree is an error.
- A file or a folder that cannot be read is an error.

When the scan finds no file to read under a folder, it MUST print `exobrain deny-scan: <path> holds no file to scan` on stderr. An empty folder holds no entry, so the scan still exits 0.

#### Scenario: A reviewer scans a folder of notes that no repository holds

- GIVEN a folder `../notes` outside every repository, whose `order.md` holds `jot_index` on line 3 and whose `latest.md` is a symbolic link
- WHEN the reviewer runs `exobrain deny-scan --list deny-list.txt ../notes`
- THEN stdout holds `../notes/order.md:3: jot_index`, stderr holds `exobrain deny-scan: skipped ../notes/latest.md: a symbolic link`, and the scan exits 1

#### Scenario: A named folder holds a repository

- GIVEN a folder outside every repository that holds the repository `notewell`, whose untracked `target/out.txt` holds an entry
- WHEN the reviewer scans the folder
- THEN the scan reports no match in `target/out.txt`, and stderr says that it skipped the untracked files of `notewell`

Verify: `cargo nextest run -E 'test(deny_scan_scans_a_path_outside_git_whole)'`

### `deny-scan:exit-codes` — deny-scan exits by what it found

The scan MUST exit with one of these codes:

- 0 when no scanned file holds an entry
- 1 when at least one line holds an entry
- 2 when one of these errors stops the scan, which prints the error on stderr:
  - the list is missing, unreadable, or holds no entry
  - a line of the list holds the prefix `word:` or `allow:` with no text after it
  - a path does not exist, or lies in a git folder with no work tree
  - the call names no path, and the current folder lies outside every repository
  - git does not run, refuses the repository, such as for its owner, or finds the repository broken
  - a file or a folder in scope cannot be read

#### Scenario: The list path is wrong

- GIVEN a workspace whose list is `deny-list.txt`
- WHEN a hook runs `exobrain deny-scan --list deny.txt _docs/specs`
- THEN the scan exits 2 and names `deny.txt` on stderr, so the hook fails rather than passes a scan that never ran

#### Scenario: The repository of a path is broken

- GIVEN a new repository at `../notewell` whose `.git/HEAD` is missing
- WHEN the reviewer runs `exobrain deny-scan --list deny-list.txt ../notewell`
- THEN the scan exits 2 and names the broken repository on stderr, and it does not scan the folder whole

Verify: `cargo nextest run -E 'test(deny_scan_exit_codes)'`
