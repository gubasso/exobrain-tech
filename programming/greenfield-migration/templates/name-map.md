# Name Map

The name map pairs each old name-bearing item of the source program with its new form. The spec auditor uses it for the source run: a wrapper in the workspace maps each new form back to the old one, so that the new tests run against the source program. The name map names the source, so it lives only in the clean-room workspace.

| Kind                 | Old form      | New form      |
| -------------------- | ------------- | ------------- |
| Binary name          | `<old-name>`  | `<new-name>`  |
| Configuration path   | `<old path>`  | `<new path>`  |
| Environment variable | `<OLD>_<VAR>` | `<NEW>_<VAR>` |
| File extension       | `.<old>`      | `.<new>`      |
