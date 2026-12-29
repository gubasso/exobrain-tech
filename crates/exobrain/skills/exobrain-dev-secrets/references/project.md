# Task: project

Work under the rules of the project, on the branch that its workflow names.

1. Find the variables that the project reads, in its code, its scripts, its documentation, and its loader files. Never open a file of values, such as an ignored `.env`. Ask the user for the names in it.
2. Ask the user which of them are secrets, and which command needs each one.
3. Document the names, for example in a tracked template with empty values. State which command needs each secret. Name no value, no private path, and no secret tool as the only way.
4. In each committed loader file, such as `.envrc`, remove each line that loads a secret, calls a secret tool, or names a private path of a user. Keep the lines that load tools and plain values of the project. If a line holds a secret as text, tell the user to replace that secret at its service, because the git history keeps it.
5. After a change of `.envrc`, the user reads it and runs `direnv allow`. Never run it yourself.
6. Tell the user how each value arrives now: a plain value from the own loader, and a secret in the command form of the owner page. Name each plain value that nothing loads after the change, and let the user arrange its loader before the removal.
