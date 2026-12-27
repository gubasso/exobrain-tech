# Deny-Scan Specification

<!--TOC-->

- [Purpose](#purpose)
- [Requirements](#requirements)
  - [`deny-scan:reads-the-list` — deny-scan reads one fixed string per line](#deny-scanreads-the-list--deny-scan-reads-one-fixed-string-per-line)
    - [Scenario: A list names a symbol in lowercase](#scenario-a-list-names-a-symbol-in-lowercase)
  - [`deny-scan:scans-the-tracked-files` — deny-scan scans the files that git tracks](#deny-scanscans-the-tracked-files--deny-scan-scans-the-files-that-git-tracks)
    - [Scenario: A reviewer scans the new repository from the workspace](#scenario-a-reviewer-scans-the-new-repository-from-the-workspace)
  - [`deny-scan:exit-codes` — deny-scan exits by what it found](#deny-scanexit-codes--deny-scan-exits-by-what-it-found)
    - [Scenario: The list path is wrong](#scenario-the-list-path-is-wrong)

<!--TOC-->

## Purpose

These rules govern `exobrain deny-scan`, the verb of the `exobrain` binary that matches a deny list against the files that git tracks. This spec owns the format of the list, the scope of the scan, its report, and its exit codes. `programming/greenfield-migration/` states where a list comes from and when the scan runs. The hook `deny-scan`, which this repository publishes in `.pre-commit-hooks.yaml`, runs the verb with the list and the paths that a project names in its `args`. `SPEC-cli.md` owns the rest of the binary, its output streams included.

## Requirements

### `deny-scan:reads-the-list` — deny-scan reads one fixed string per line

When `exobrain deny-scan --list <file>` runs, the scan MUST read the list as one entry per line. It trims each line. It skips a blank line and a line that starts with `#`. Each entry is a fixed string, never a pattern, and it matches without regard to case, inside a longer word too. The scan folds the case of the entry and of each line with the Unicode lowercase mapping. A list that holds no entry is an error, because a scan with nothing to match proves nothing.

#### Scenario: A list names a symbol in lowercase

- GIVEN a list with the comment line `# helpers`, a blank line, and the entry `jot_index`
- WHEN a tracked file holds `JOT_INDEX = 1` on one line and `helpers` on another
- THEN the scan reports the first line with the entry `jot_index`, and reports nothing for the second

Verify: `cargo nextest run -E 'test(deny_scan_reads_the_list)'`

### `deny-scan:scans-the-tracked-files` — deny-scan scans the files that git tracks

`exobrain deny-scan --list <file> [<path>...] [--exclude <pathspec>]` MUST scan only the files that `git ls-files` names under each path, or under the current folder when the call names no path. A path is a folder or a file, and it can lie in another repository than the current folder. An untracked file, an ignored file, and a build output are out of scope. Each `--exclude` is a git pathspec from the root of the repository that holds the path, and the call can repeat it. The scan skips a tracked file that the work tree no longer holds, a file that is not a regular file, and a file that holds a NUL byte.

For each line that holds an entry, the scan MUST print `<file>:<line>: <entry>` on stderr. `<file>` is the path of the call joined with the path that git names, `<line>` counts from 1, and `<entry>` is the entry as the list writes it. A line that holds two entries prints two lines. The scan prints the entry and never the matched line, so the report repeats no text around the match.

#### Scenario: A reviewer scans the new repository from the workspace

- GIVEN a workspace that holds the list, and a new repository at `../notewell` whose tracked `src/list.rs` holds `jot_index` on line 14
- WHEN the reviewer runs `exobrain deny-scan --list deny-list.txt ../notewell` in the workspace
- THEN stderr holds the one line `../notewell/src/list.rs:14: jot_index`, and stdout stays empty

Verify: `cargo nextest run -E 'test(deny_scan_scans_the_tracked_files)'`

### `deny-scan:exit-codes` — deny-scan exits by what it found

The scan MUST exit with one of these codes:

- 0 when no tracked file holds an entry
- 1 when at least one line holds an entry
- 2 when the list is missing, unreadable, or holds no entry, when a path does not exist or lies outside a git work tree, or when a tracked file cannot be read

#### Scenario: The list path is wrong

- GIVEN a workspace whose list is `deny-list.txt`
- WHEN a hook runs `exobrain deny-scan --list deny.txt _docs/specs`
- THEN the scan exits 2 and names `deny.txt`, so the hook fails rather than passes a scan that never ran

Verify: `cargo nextest run -E 'test(deny_scan_exit_codes)'`
