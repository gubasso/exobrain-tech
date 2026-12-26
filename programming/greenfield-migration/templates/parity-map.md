# Parity Map

The parity map maps each feature of the source project to its feature in the spec bundle, and to the test that proves it. The spec auditor fills it. It names the source, so it lives only in the clean-room workspace and goes when the workspace goes.

Each source feature has a row, because the new project does everything that the program does. A row is `open` until a test of the new repository proves the bundle feature and passes. The runbook ends the build when no row is `open`.

| Source feature          | Bundle feature   | Rule ID                | Test        | State            |
| ----------------------- | ---------------- | ---------------------- | ----------- | ---------------- |
| <source command or API> | <bundle feature> | `<domain>:<rule-slug>` | `<test id>` | <open or proven> |
