# Contamination

Contamination is any trace of the source project in the bundle or in the new repository: an identifier, a path, an old name, a copied structure, or a word that tells the new project it comes from a migration. Four records in the clean-room workspace guard against it, and two audits read them.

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

`exobrain deny-scan --list <file> [<path>...]` matches the deny list against the files that git tracks under each path. It prints each match as `<file>:<line>: <entry>` on stderr, and it exits 0 with no match and 1 with a match. `--exclude <pathspec>` leaves a path out.

The scan runs at two points:

- In the workspace, the published `deny-scan` hook runs it on each commit over the bundle and the stack sheet.
- On the new repository, the reviewer runs it from the workspace on each slice and once at the close. The list stays outside the new repository.

## The parity map

The parity map maps each source feature to its bundle feature, with the test that proves it. The spec auditor fills it and proves with it that every feature made it. [`templates/parity-map.md`](./templates/parity-map.md) is its skeleton.

The parity map lives only in the workspace, never in the bundle, because it names the source. A notation of added, modified, and removed rows fits here, and only here. The name map, [`templates/name-map.md`](./templates/name-map.md), sits beside it.

## The read log

The read log records what each session read: one line per session, with its role, its date, and the paths that it opened. A session that reads the source and then writes the new repository breaks the clean room, and the read log shows it.

```text
2027-01-04 spec-writer  read: ../jotter/  wrote: _docs/specs/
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
   exobrain deny-scan --list deny-list.txt ../notewell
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
