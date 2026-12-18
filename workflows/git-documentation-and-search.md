# Git documentation and search

Version the documentation of a project beside its code. Keep a separate organization-wide documentation repository for shared policies, business processes, conventions, and architecture. Markdown and plain text are durable, portable formats. They work offline, and humans and agents read them directly.

A generated documentation website helps navigation and serves nontechnical readers. Generate it from the canonical Markdown, and enforce the access rules of the source repository. Add an independent authoring database only as a deliberate ownership decision.

## Native search

| Command                                | Searches                                                            |
| -------------------------------------- | ------------------------------------------------------------------- |
| `git grep -n 'query'`                  | Tracked content in the working tree                                 |
| `git grep -n 'query' HEAD`             | The committed tree                                                  |
| `rg 'query'`                           | Local files, under the ignore rules of ripgrep                      |
| `git log -S 'token' -- path/to/file`   | Changes in the number of occurrences of a string                    |
| `git log -G 'pattern' -- path/to/file` | Diffs, by regular expression                                        |
| `git show`, `git blame`                | History and attribution                                             |
| `fzf`                                  | An interactive filter over a list of files, refs, or search results |

A company-wide search can run over a set of authorized clones. A later index respects repository and company boundaries, and has a clear refresh policy. Require a central search service only when the native tools no longer meet the actual needs.

## Sources

- [Git documentation](https://git-scm.com/docs)
- [ripgrep](https://github.com/BurntSushi/ripgrep)
- [fzf](https://github.com/junegunn/fzf)
