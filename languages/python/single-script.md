# A single Python script

The rules of one `.py` file that a person, a recipe, or a hook runs, and that stays one file. It declares its packages in a PEP 723 block, a comment at the top of the file that uv reads, and it has no `pyproject.toml` of its own. A project follows [Toolchain & layout](./project-bootstrap-spec/00-toolchain-and-layout.md) and [Typing a Python project](./typing.md) instead.

## When one file is enough

A script stays a script while it does one short job. It becomes a project with `pyproject.toml` at the first of these signs:

- It needs a second file of code.
- Other code imports it.
- Users install it as a command.

Tests are no reason to move it. A test file beside the script is not a second file of code, and its import of the script is not an import by other code.

## The file, its packages, and its lock

The complete example below starts with this head:

```python
#!/usr/bin/env -S uv run --locked --script
# /// script
# requires-python = ">=3.13"
# dependencies = [
#   "packaging==26.4",
# ]
# ///
```

- Keep the `.py` suffix. The hooks select Python files, and prek does not see the uv shebang as Python.
- Write each package with `==` and one version, in double quotes. `uv add --script <file>.py "<package>==<version>"` edits the block.
- Lock the script with `uv lock --script <file>.py`, and commit the `<file>.py.lock` that it writes. The lock also pins the packages that your packages need. A script with no package has a lock too.
- Keep `--locked` in the shebang. With it, uv stops on a stale or a missing lock. Without it, uv rewrites a stale lock and prints no warning.
- Mark the file executable, and run it by its path or with `uv run --locked --script <file>.py`.
- Pin the interpreter with an exact patch in `.python-version` at the root of the repository. uv reads it for the script and for the tools below.

## The enforced rules, and what each check misses

A check holds each rule of this table, for the forms that it catches. The last column names what passes the check, so a reviewer looks for it.

| Rule                                       | Check                                                                                                                              | What the check misses                                                                                          |
| ------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| ruff and mypy run in strict form           | The ruff hooks and the `mypy` hook, at pinned versions                                                                             | A script with no `.py` suffix                                                                                  |
| Each package has an exact version          | The `exact-versions` hook. `uv lock --check` accepts a package with no version                                                     | A version in another place, such as a table of `[tool.uv]`                                                     |
| The lock matches the block                 | The `script-lock` hook. It fails on a stale and on a missing lock                                                                  | A script that has no `script-lock` entry of its own                                                            |
| The script holds no secret                 | ripsecrets and gitleaks of the common hook set, and ruff `S105`                                                                    | A value with no known form, such as the token in a `Bearer` header                                             |
| The script starts no shell                 | ruff `S602` and `S605` for `shell=True` and `os.system`. semgrep `shell-as-a-program` for `["bash", "-c", text]`, also in a helper | A shell behind a name, such as `[SHELL, "-c", text]`, another interpreter, and the text that `ssh` sends       |
| Each command has a time limit              | semgrep `command-without-time-limit` and `command-form-without-time-limit`                                                         | A second name for the function, such as `start = subprocess.run`, and the `os.exec` and `os.spawn` families    |
| No handler catches an error and hides it   | ruff `E722`, `BLE001`, `B012`, `S110`, `S112`, and `TID251` for `contextlib.suppress`. `PLW1510` for a `run` without `check`       | A handler that only prints or logs, and a handler that returns `None`                                          |
| The caller handles each case of an outcome | pyright `reportUnusedCallResult` for a bare call. mypy `exhaustive-match` for a missed case. ruff `F841` for a name never read     | `_ = push()`, a name at module level that nothing reads, an outcome that is only printed, and one `isinstance` |

Two semgrep reports can meet correct code. `subprocess.run(command, **options)` fails even where `options` holds the limit, so write `timeout=` in the call. `subprocess.Popen` and the `asyncio` forms fail even where a later wait has a limit, so use `subprocess.run`.

`_ = push()` is a visible choice of the author. No check judges it, because no tool here can tell an outcome from a value that nobody needs, such as the path that `shutil.copy` returns. `reportUnusedCallResult` asks for that form where the value is not needed, as in `_ = parser.add_argument("--apply")`.

An inline exception, such as `# noqa: S602`, `# nosemgrep: <rule>`, or `# pyright: ignore[<rule>]`, turns a check off for one line. Give its reason in the same comment.

## Guidance

No check holds these rules:

- Choose the format that fits the job: plain text for a person, JSON for a program.
- Use the types of [Typing a Python project](./typing.md#which-type-carries-which-data), such as a frozen dataclass and a `StrEnum`.
- Take a good library in place of your own parser or protocol code.
- Do one short job that is safe to run twice.
- Write a pytest test where a function has logic.

## Read and change are separate

Give a script that changes something a preview, and make the preview the default or a `--dry-run` flag. [Designing for LLM agents](../../programming/cli-design/05-designing-for-llm-agents.md) states the flag. One function runs the commands that change nothing, and it also runs them in a preview. Another function runs the commands that make a change, and in a preview it only prints them. The preview then shows the real commands, from real data. No static check holds this form. A reviewer or a test does.

## Start a program

Start each program with an argument list and a time limit in seconds, through `subprocess.run`. An argument list passes a file name with a space or a `$` unchanged, and a shell reads it as code. Set `check=True`, so a failed command raises. Leave `stderr` to the terminal, so that the reader sees the reason that the program gives. For a pipe, pass the output of one command as `input=` to the next, or filter it in Python.

## Errors are typed errors

A failure raises a typed error and stops the script. `main` catches it once, prints it to `stderr`, and returns an exit code of [Error handling](./cli-spec/error-handling-python.md#bsd-sysexits-cheat-sheet). No other function exits. An error that nobody expects keeps its traceback.

A failure that is a normal case can be a typed outcome instead: a union of frozen dataclasses, such as `Release | OtherTag` in the example. The caller matches on it, and `exhaustive-match` fails a `match` that misses a case.

A single script does not use `Result`, the container of a project. A raised error that nobody handles stops the script, and a `Failure` that nobody reads does not.

## The configuration

These files sit at the root of a repository that has no `pyproject.toml`. Where the script sits in a Python project, ruff and mypy take their configuration from its `pyproject.toml`.

ruff does not read `requires-python` from the PEP 723 block, so `target-version` states it. The file is `ruff.toml`:

```toml
target-version = "py313"
line-length = 100

[lint]
select = ["ALL"]
ignore = [
    "COM812", # ruff format owns the trailing commas
    "D203",   # excludes D211
    "D213",   # excludes D212
    "CPY001", # the root LICENSE covers every file
    "INP001", # a script is no package
    "T201",   # a script prints its result
    "S603",   # reports each command, an argument list included
    "S607",   # a script starts a program by name
    "SIM105", # proposes contextlib.suppress, which the ban below refuses
]

[lint.per-file-ignores]
"test_*.py" = ["S101"] # pytest reads assert

[lint.flake8-bandit]
check-typed-exception = true

[lint.flake8-tidy-imports.banned-api]
"contextlib.suppress".msg = "Raise, or return a typed outcome."
```

mypy owns the types. The file is `mypy.ini`:

```ini
[mypy]
strict = True
warn_unreachable = True
enable_error_code = exhaustive-match, explicit-override, possibly-undefined, redundant-expr, truthy-bool, truthy-iterable, ignore-without-code, unused-awaitable, deprecated, mutable-override, redundant-self, unimported-reveal, explicit-any
```

pyright holds one rule that mypy does not have. Without the packages of the script it reports nothing for a function that returns a type of a package, so a missing import is an error. The file is `pyrightconfig.json`:

```json
{
  "typeCheckingMode": "off",
  "reportUnusedCallResult": "error",
  "reportMissingImports": "error"
}
```

semgrep reads only this file and takes no rule from its registry. The file is `semgrep.yaml`:

```yaml
rules:
  - id: command-without-time-limit
    languages: [python]
    severity: ERROR
    message: Give the command a time limit in seconds.
    patterns:
      - pattern-either:
          - pattern: subprocess.run(...)
          - pattern: subprocess.call(...)
          - pattern: subprocess.check_call(...)
          - pattern: subprocess.check_output(...)
      - pattern-either:
          - pattern: subprocess.$F(..., timeout=None, ...)
          - patterns:
              - pattern: subprocess.$F(...)
              - pattern-not: subprocess.$F(..., timeout=$T, ...)
  - id: command-form-without-time-limit
    languages: [python]
    severity: ERROR
    message: This call takes no time limit. Use subprocess.run.
    pattern-either:
      - pattern: subprocess.Popen(...)
      - pattern: subprocess.getoutput(...)
      - pattern: subprocess.getstatusoutput(...)
      - pattern: os.system(...)
      - pattern: os.popen(...)
      - pattern: asyncio.create_subprocess_exec(...)
      - pattern: asyncio.create_subprocess_shell(...)
  - id: shell-as-a-program
    languages: [python]
    severity: ERROR
    message: Start the program itself, not a shell with a command text.
    patterns:
      - pattern-either:
          - patterns:
              - pattern: $F(..., $SH, "$FIRST", ...)
              - pattern: $F(..., $SH, ..., "$FLAG", ...)
          - patterns:
              - pattern: "[..., $SH, '$FIRST', ...]"
              - pattern: "[..., $SH, ..., '$FLAG', ...]"
          - patterns:
              - pattern: "(..., $SH, '$FIRST', ...)"
              - pattern: "(..., $SH, ..., '$FLAG', ...)"
      # In a file with a `match` statement, semgrep gives the text of a string without its quotes.
      - metavariable-regex:
          metavariable: $SH
          regex: ^['"]?(.*/)?(sh|bash|zsh|dash|ksh|fish)['"]?$
      - metavariable-regex:
          metavariable: $FIRST
          regex: ^[-+]
      - metavariable-regex:
          metavariable: $FLAG
          regex: ^-[a-zA-Z]*c$
```

## The tests

pytest runs beside the script, with the packages of its lock. `uv export` prints the locked versions, and `uv run` reads them from the pipe:

```bash
uv export -q --script prune_tags.py --locked |
  uv run --no-project --with-requirements - --with pytest==9.2.0 pytest -q test_prune_tags.py
```

`--with-requirements prune_tags.py` also works, but it ignores the lock.

## The hooks

Take the [common hook set](../../programming/project-bootstrap/hook-sets/common.yaml), and only the ruff hooks of the [Python hook set](../../programming/project-bootstrap/hook-sets/python.yaml). Add these entries to `.pre-commit-config.yaml`, and list `uv` in `host-requirements.toml`. Each script has its own `script-lock`, `mypy`, `pyright`, and `pytest` entries, because each has its own packages:

```yaml
- repo: https://github.com/semgrep/pre-commit
  rev: v1.190.0
  hooks:
    # The last two arguments keep the hook off the network: no metrics, and no version check.
    - id: semgrep
      args: [--config, semgrep.yaml, --error, --quiet, --metrics=off, --disable-version-check]
      types: [python]
- repo: local
  hooks:
    # The pattern finds a package in the PEP 723 block that has no exact version in double quotes.
    - id: exact-versions
      name: exact versions
      language: pygrep
      args: [--multiline]
      entry: '^# /// script\n(#(?! ///$)[^\n]*\n)*?#\s*dependencies\s*=\s*\[([^"''\]]*"[\w.-]+(\[[^\]]*\])?\s*==\s*[0-9][^*",;]*(;[^"]*)?")*[^"''\]]*(''|(?!"[\w.-]+(\[[^\]]*\])?\s*==\s*[0-9][^*",;]*(;[^"]*)?")")'
      types: [python]
    # owner: host (host-tool) uv compares the lock with the PEP 723 block.
    - id: script-lock
      name: script lock
      language: system
      entry: uv lock --check --script prune_tags.py
      pass_filenames: false
    # owner: .pre-commit-config.yaml (project-environment) mypy reads the locked packages of the script, and the entry pins it.
    - id: mypy
      name: mypy
      language: system
      entry: bash -euo pipefail -c 'uv export -q --script prune_tags.py --locked | uv run --no-project --with-requirements - --with mypy==2.5.0 --with pytest==9.2.0 mypy prune_tags.py test_prune_tags.py'
      pass_filenames: false
    # owner: .pre-commit-config.yaml (project-environment) pyright reads the locked packages of the script, and the entry pins it.
    - id: pyright
      name: pyright
      language: system
      entry: bash -euo pipefail -c 'uv export -q --script prune_tags.py --locked | uv run --no-project --with-requirements - --with pyright==1.1.414 --with pytest==9.2.0 pyright prune_tags.py test_prune_tags.py'
      pass_filenames: false
    # owner: .pre-commit-config.yaml (project-environment) pytest imports the script with its locked packages, and the entry pins it.
    - id: pytest
      name: pytest
      language: system
      entry: bash -euo pipefail -c 'uv export -q --script prune_tags.py --locked | uv run --no-project --with-requirements - --with pytest==9.2.0 pytest -q test_prune_tags.py'
      pass_filenames: false
```

`prek update` does not move the versions in an `entry`. Move them by hand. A tool that runs scripts across projects can hold the pins of pytest and mypy in its own configuration.

A script that uses only the standard library, and has no test, needs no such entry for types. It takes mypy from `pre-commit/mirrors-mypy` and pyright from `RobertCraigie/pyright-python`.

## The complete example

The script deletes every release tag except the newest ones. Without `--apply`, it prints the commands and deletes nothing. The file is `prune_tags.py`:

```python
#!/usr/bin/env -S uv run --locked --script
# /// script
# requires-python = ">=3.13"
# dependencies = [
#   "packaging==26.4",
# ]
# ///
"""Delete every release tag except the newest ones. Without --apply, only print."""

import argparse
import shlex
import subprocess
import sys
from collections.abc import Sequence
from dataclasses import dataclass

from packaging.version import InvalidVersion, Version

TIME_LIMIT_SECONDS = 30
EX_UNAVAILABLE = 69


class CommandError(Exception):
    """A command failed, so the script stops."""


@dataclass(frozen=True, slots=True, kw_only=True)
class Release:
    """A tag that names a version."""

    tag: str
    version: Version


@dataclass(frozen=True, slots=True, kw_only=True)
class OtherTag:
    """A tag that names no version. This is a normal case."""

    tag: str


def run(command: Sequence[str]) -> str:
    """Run one command to its end, and raise when it fails."""
    try:
        done = subprocess.run(
            command, check=True, stdout=subprocess.PIPE, text=True, timeout=TIME_LIMIT_SECONDS
        )
    except (OSError, subprocess.SubprocessError) as error:
        message = f"{shlex.join(command)}: {error}"
        raise CommandError(message) from error
    return done.stdout


def read(*command: str) -> str:
    """Run a command that changes nothing, in a preview too."""
    return run(command)


def change(*command: str, apply: bool) -> None:
    """Run a command that makes a change, or only print it in a preview."""
    print(shlex.join(command))
    if apply:
        print(run(command), end="")


def parse_tag(tag: str) -> Release | OtherTag:
    """Read the version in a tag."""
    try:
        return Release(tag=tag, version=Version(tag))
    except InvalidVersion:
        return OtherTag(tag=tag)


def old_releases(tags: Sequence[str], *, keep: int) -> list[str]:
    """Name the releases after the newest ones."""
    releases: list[Release] = []
    for tag in tags:
        match parse_tag(tag):
            case Release() as release:
                releases.append(release)
            case OtherTag():
                print(f"keep {tag}: not a version")
    releases.sort(key=lambda release: release.version, reverse=True)
    return [release.tag for release in releases[keep:]]


def main() -> int:
    """Run the script, and map a failure to an exit code."""
    parser = argparse.ArgumentParser(description=__doc__)
    _ = parser.add_argument("--keep", type=int, default=3)
    _ = parser.add_argument("--apply", action="store_true")
    options = parser.parse_args()
    try:
        for tag in old_releases(read("git", "tag", "--list").splitlines(), keep=options.keep):
            change("git", "tag", "--delete", tag, apply=options.apply)
    except CommandError as error:
        print(error, file=sys.stderr)
        return EX_UNAVAILABLE
    return 0


if __name__ == "__main__":
    sys.exit(main())
```

Its test is `test_prune_tags.py`:

```python
"""Tests of the logic in prune_tags.py."""

from prune_tags import old_releases


def test_versions_sort_by_number_and_other_tags_stay() -> None:
    """v1.10 is newer than v1.9, and a tag with no version is not deleted."""
    assert old_releases(["v1.9", "nightly", "v1.10", "v1.8"], keep=1) == ["v1.9", "v1.8"]
```
