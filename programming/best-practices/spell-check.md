# Spell check by repository language

The language of the prose of a repository picks its spell checker. The hooks and the configuration come from the [reference hook sets](../project-bootstrap/04-quality-gates.md#reference-hook-sets): typos in the common set, and cspell in the cspell set.

| Prose of the repository             | Spell checker | Configuration                                            |
| ----------------------------------- | ------------- | -------------------------------------------------------- |
| English only                        | typos         | `_typos.toml`, from the common set                       |
| Brazilian Portuguese only           | cspell        | `cspell.config.yaml` with `language: pt-BR`              |
| English and pt-BR in the same files | cspell        | `cspell.config.yaml` with `language: en,pt-BR`, no typos |

A repository that keeps English in some paths and pt-BR in other paths, such as English code beside pt-BR content, has no canon case yet. It keeps typos until a trial settles the shape.

## Why typos does not serve pt-BR

typos has English locales only. On 3,917 lines of correct official Portuguese text, it flagged 143 distinct correct words, such as "ser", "processos", and "controle", and found no real typo. Each new document grows the allowlist, so a repository with pt-BR prose leaves the typos hook out.

## Adopt cspell

1. Leave the typos hook of the common set out of `.pre-commit-config.yaml`, and delete `_typos.toml`.
2. Copy the hook of [`hook-sets/cspell.yaml`](../project-bootstrap/hook-sets/cspell.yaml) with its comment, and add `--set cspell` to the `args` of `hook-revisions`.
3. Copy [`hook-sets/cspell.config.yaml`](../project-bootstrap/hook-sets/cspell.config.yaml) to the root, and set `language`.
4. Add `nodejs` to the devshell where it lacks it.
5. Run `prek run cspell --all-files`, and add each right word that it reports to `words`.

## How the hook meets the dev-environment rules

- Owner. The upstream hook is `language: node`, so `.pre-commit-config.yaml` owns it: its `rev` pins cspell-cli, and its `additional_dependencies` pin the pt-BR dictionary. A managed hook carries no `# owner:` comment. The devshell gives `nodejs` as the runtime that prek builds the environment with, as [chapter 03](../project-bootstrap/03-local-dev-environment.md#who-owns-each-dependency) states, and that is no second owner.
- Blocking. cspell has no fix mode, so the hook fails the commit on each unknown word. Fix a real typo by hand.
- Stages. The upstream manifest declares no `stages:`, so the hook runs at the `default_stages` of the configuration, and CI runs it in its commit-stage step. It needs no group.
- Arguments. The upstream `args` end with `--files`. A project that sets `args` replaces them all, and keeps `--files` last.
- Generated files. The exclusions go in `ignorePaths` of `cspell.config.yaml`, the tool's own configuration, as [chapter 04](../project-bootstrap/04-quality-gates.md#generated-files) states. The hook takes no `exclude:`.
- Revisions. `hook-revisions` and `exobrain hooks sync` move the `rev` of cspell-cli with the exobrain-tech tag. They do not read `additional_dependencies`, so the project copies the dictionary pin from the set of its tag.

## The configuration groups

Each group of `cspell.config.yaml` carries a comment that states what goes in it.

- `language` selects `en`, which is American English, and `pt-BR`. `en-GB` stays off.
- `overrides` keeps both languages on the tool files, such as `.pre-commit-config.yaml`, `flake.nix`, and the `justfile`. Their comments are English in every project, so a pt-BR-only repository still checks them in both languages.
- `dictionaries` turns on the bundled `bash` and `softwareTerms` dictionaries for the tool files.
- `ignorePaths` lists the generated files and the configuration file itself, because `flagWords` names the misspellings that it forbids.
- `words` holds the names and acronyms that the dictionaries lack, in lowercase, so one entry matches a name and its slug. Each kind of name sits in its own group under a comment.
- `flagWords` holds a misspelling that a dictionary accepts. The pt-BR dictionary accepts `nao`, so the template flags it.
- `ignoreRegExpList` holds a pattern for each exact name that a source writes without accents, such as a file name. The same words stay misspellings in prose.

## Known limit

A spell checker reads each word alone. With both dictionaries on, it cannot catch a correctly spelled wrong word, such as "e" for "é", or "pais" for "país". A review of the prose catches those.

## Worked scenario

A repository holds `Os processos de controle não falham.` in `notas.md`, and adopts the cspell set with `language: pt-BR`.

```bash
prek run cspell --all-files
```

```text
cspell...................................................................Passed
```

A commit then adds `Isso nao funciona.` The pt-BR dictionary accepts `nao`, and `flagWords` refuses it, so the hook fails the commit:

```text
cspell...................................................................Failed
- hook id: cspell
- exit code: 1
```
