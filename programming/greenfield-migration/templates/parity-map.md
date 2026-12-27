# Parity Map

The parity map maps each feature of the source project to its feature in the spec bundle, and to the test that proves it. The spec auditor fills it at three moments. It names the source, so it lives only in the clean-room workspace and goes when the workspace goes.

Each source feature has a row, because the new project does everything that the program does. A feature with several rules can take one row per rule.

- At the audit of the bundle, the auditor writes `Source feature`, `Bundle feature`, and `Rule ID`, and sets `State` to `open`.
- At the source run, before the build, the auditor writes `Test`.
- After the last slice, a fresh auditor session runs every test on the new program, and sets `State` to `proven` where the tests of the row pass.

The workspace is deleted only when no row is `open`.

| Source feature          | Bundle feature   | Rule ID                | Test        | State            |
| ----------------------- | ---------------- | ---------------------- | ----------- | ---------------- |
| <source command or API> | <bundle feature> | `<domain>:<rule-slug>` | `<test id>` | <open or proven> |
