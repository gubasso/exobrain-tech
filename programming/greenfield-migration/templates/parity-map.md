# Parity Map

The parity map records the decision of each feature of the source project. It maps the feature to its feature in the spec bundle and to the test that proves it. It names the source, so it lives only in the clean-room workspace and goes when the workspace goes.

Each source feature has a row. A feature that the operator adds has a row with `-` as its source feature. A feature with several rules can take one row per rule. A dropped feature has `-` in each column after its decision.

Write a pipe inside a cell as `\|`, also inside backquotes, such as `list \| head`. A plain pipe starts a new column and breaks the row.

- In the first conversation, the spec writer writes `Source feature` and `Decision`. The decision is `undecided` until the operator makes it, and the spec writer saves it at once. It is `kept`, `dropped`, `changed: <the wanted behavior>`, or `added: <the wanted behavior>`.
- At the audit of the bundle, the spec auditor writes `Bundle feature`, as the feature inventory of `SPEC-program/overview.md` names it, and `Rule ID`, and sets `State` to `open`.
- At the source run, before the build, the spec auditor writes `Test`: each test ID in backquotes, with a comma between two of them. After the run, the auditor adds the way that judged the row:
  - `: passed` if the test passed against the source program.
  - `: command` and the command in backquotes, if a direct command showed the behavior.
  - `: read` and `<path>:<line>` in backquotes, if the auditor compared the rule and the test with the source by reading.
  - `: expected difference` for a changed or added feature only.
- A test ID alone means that no way judged the row. After the source run, that is correct only for a row that the operator accepted and that `accepted-limits.md` records. When the rule or the test changes, the auditor takes the way out again.
- After the last slice, a fresh spec-auditor session runs every test on the new program, and sets `State` to `proven` where the tests of the row pass.

The workspace is deleted only when no row is `open`.

| Source feature          | Decision   | Bundle feature   | Rule ID                | Test        | State            |
| ----------------------- | ---------- | ---------------- | ---------------------- | ----------- | ---------------- |
| <source command or API> | <decision> | <bundle feature> | `<domain>:<rule-slug>` | `<test id>` | <open or proven> |
