# Config Precedence — Python Pattern

> Prerequisites: [General — Config Precedence](../../../programming/cli-design/03-config-precedence.md) for the canonical rule (`defaults < user file < project file < env vars < CLI flags`), the XDG paths, and the provenance contract, and [Config inspection](../../../programming/cli-design/14-config-inspection.md) for the commands that show the configuration. This file is a worked Python implementation of both.

This chapter shows two Python implementations of the canonical 5-layer ladder:

1. A manual implementation with `platformdirs`, for a small CLI or for a project that cannot use `pydantic-settings`. It includes the commands that show the configuration.
2. A `pydantic-settings` implementation for a larger configuration, with the mapping back to the canonical ladder.

Both implementations:

- Use the app-prefixed env var (`MYAPP_*`), not bare `CONFIG_PATH`.
- Resolve configuration files, not directories: `<app>/config.toml`, not `<app>/`.
- Record which level set each value.

## Pattern 1 — Manual 5-layer loader

The two files of this pattern are one complete program. It needs Python 3.14 or later, for the `msg` and `lineno` attributes of `tomllib.TOMLDecodeError`, and two packages:

```sh
uv add platformdirs typer
```

### `myapp/config.py`

```python
"""Config loading. Later levels win: default < user < project < env < flag."""

from __future__ import annotations

import os
import tomllib
from collections.abc import Mapping
from dataclasses import dataclass, field, fields
from functools import lru_cache
from pathlib import Path
from typing import Any, Literal, get_args, get_origin, get_type_hints

from platformdirs import user_config_path

APP = "myapp"
ENV_PREFIX = f"{APP.upper()}_"  # MYAPP_
CONFIG_FILE_ENV = f"{ENV_PREFIX}CONFIG_FILE"  # explicit file override
PROJECT_FILE = Path(f".{APP}") / "config.toml"


def setting(default: Any, help: str, *, secret: bool = False) -> Any:
    return field(default=default, repr=not secret, metadata={"help": help, "secret": secret})


@dataclass(frozen=True)
class Config:
    editor: str = setting("vi", "The program that opens a file for editing.")
    timeout_secs: int = setting(30, "The number of seconds before a request fails.")
    api_token: str | None = setting(None, "The token for the remote service.", secret=True)
    log_format: Literal["text", "json"] = setting("text", "The format of each log line.")


SETTINGS = {f.name: f for f in fields(Config)}
TYPES = get_type_hints(Config)


@dataclass(frozen=True)
class Context:
    """The project and the flags of one call. It is hashable, so it can be a cache key."""

    general: bool = False
    project: Path | None = None
    flags: tuple[tuple[str, Any], ...] = ()


@dataclass(frozen=True)
class Reading:
    """The value of one key at one level. `origin` is a file, a variable, or a flag."""

    level: str
    origin: str | None
    value: Any = field(repr=False)


@dataclass(frozen=True)
class Problem:
    """One problem, with no value in its text, because a value can be a secret."""

    origin: str
    line: int | None
    message: str
    next: str

    @property
    def place(self) -> str:
        return f"{self.origin}:{self.line}" if self.line else self.origin


class ConfigError(Exception):
    def __init__(self, problems: list[Problem]) -> None:
        super().__init__("\n".join(f"{p.place}: {p.message}" for p in problems))
        self.problems = problems


@dataclass(frozen=True)
class Resolved:
    """Each key with its readings, highest level first. The first one is in use."""

    project: Path | None
    readings: Mapping[str, list[Reading]]
    problems: list[Problem]


def user_file() -> Path:
    # XDG: $XDG_CONFIG_HOME/myapp/config.toml or ~/.config/myapp/config.toml
    return user_config_path(APP) / "config.toml"


def project_folder(context: Context) -> Path | None:
    """The closest folder with a project file, from the current folder up."""
    if context.general:
        return None
    if context.project:
        return context.project.absolute()
    here = Path.cwd()
    return next((d for d in (here, *here.parents) if (d / PROJECT_FILE).is_file()), None)


def coerce(key: str, raw: Any, *, from_text: bool) -> Any:
    """Parse a value at the boundary. The error text never holds the value."""
    kind = TYPES[key]
    if get_origin(kind) is Literal:
        if raw not in get_args(kind):
            raise ValueError(f"{key} must be one of {', '.join(get_args(kind))}")
        return raw
    if kind is int:
        try:
            value = int(raw) if from_text else raw
        except ValueError:
            value = None
        if type(value) is not int:
            raise ValueError(f"{key} must be an integer")
        return value
    if not isinstance(raw, str):
        raise ValueError(f"{key} must be a string")
    return raw


@lru_cache
def resolve(context: Context) -> Resolved:
    """Read every level. A broken level becomes a problem, and the others stay."""
    readings = {key: [Reading("default", None, f.default)] for key, f in SETTINGS.items()}
    problems: list[Problem] = []

    def add(level: str, origin: str, key: str, raw: Any, *, from_text: bool = False) -> None:
        try:
            value = coerce(key, raw, from_text=from_text)
        except ValueError as error:
            step = f"In {origin}, correct {key}."
            problems.append(Problem(origin, None, str(error), step))
        else:
            readings[key].insert(0, Reading(level, origin, value))

    def add_file(level: str, path: Path, named_by: str | None = None) -> None:
        try:
            values = tomllib.loads(path.read_text(encoding="utf-8"))
        except FileNotFoundError:
            if named_by:
                step = f"Correct {named_by}, which names the file."
                problems.append(Problem(named_by, None, f"{path} does not exist", step))
            return
        except tomllib.TOMLDecodeError as error:
            step = f"Correct the TOML syntax of {path}."
            problems.append(Problem(str(path), error.lineno, error.msg, step))
            return
        except (OSError, UnicodeDecodeError):
            step = f"Make {path} readable."
            problems.append(Problem(str(path), None, "cannot read the file", step))
            return
        for key, raw in values.items():
            if key in SETTINGS:
                add(level, str(path), key, raw)
            else:
                step = f"In {path}, correct {key}."
                problems.append(Problem(str(path), None, f"unknown key {key}", step))

    project = project_folder(context)
    add_file("user", user_file())
    # An explicit file replaces the project file of the current folder. A context
    # flag wins over it, as a flag wins over a variable.
    explicit = os.environ.get(CONFIG_FILE_ENV)
    if explicit and not context.general and not context.project:
        add_file("project", Path(explicit).absolute(), named_by=CONFIG_FILE_ENV)
    elif project and not project.is_dir():
        step = "Give an existing folder to --project."
        problems.append(Problem(str(project), None, "the project folder does not exist", step))
    elif project:
        add_file("project", project / PROJECT_FILE)
    for key in SETTINGS:
        name = f"{ENV_PREFIX}{key.upper()}"
        if name in os.environ:
            add("env", name, key, os.environ[name], from_text=True)
    for key, value in context.flags:
        if value is not None:
            add("flag", f"--{key.replace('_', '-')}", key, value)
    return Resolved(project, readings, problems)


def load_config(context: Context) -> Config:
    """The configuration of every other command, from the same readings."""
    resolved = resolve(context)
    if resolved.problems:
        raise ConfigError(resolved.problems)
    return Config(**{key: levels[0].value for key, levels in resolved.readings.items()})
```

### Why this shape

- `resolve` keeps the reading of each level, not only the last one. `load_config` and the commands that show the configuration use the same readings, so they cannot disagree.
- `lru_cache` resolves each context once per process. The cache key must be hashable, so the flags are a tuple of pairs in a frozen `Context`. A plain `dict` argument raises `TypeError: unhashable type: 'dict'`.
- `MYAPP_CONFIG_FILE` changes which file the project level reads. It does not set a field. If `--project` or `--general` is present, the flag wins and the program ignores the variable.
- A file that `MYAPP_CONFIG_FILE` names must exist, and so must a folder that `--project` names. The user file and the project file are optional.
- `coerce` parses at the boundary. An environment variable is always a string, and a TOML value already has a type.
- An unknown key in a file is a problem. An unknown environment variable is not, because `resolve` looks up only the names of the settings.
- The text of a problem names the key and never the value, because the value can be a secret. `setting(secret=True)` also keeps the value out of the `repr` of `Config`.

### `myapp/cli.py`

[Config inspection](../../../programming/cli-design/14-config-inspection.md) defines `config list`, `config get`, `config options`, and `doctor config`. This file gives them, and one command that does the work of the program. This program knows a project by its folder, so `--project` takes a folder:

```python
"""`config list`, `config get`, `config options`, and `doctor config`."""

from __future__ import annotations

import json
from dataclasses import asdict
from pathlib import Path
from typing import Annotated, Any, Literal, get_args, get_origin

import typer

from myapp.config import (
    SETTINGS,
    TYPES,
    Config,
    ConfigError,
    Context,
    Reading,
    Resolved,
    load_config,
    resolve,
)

app = typer.Typer(no_args_is_help=True)
config_app = typer.Typer(no_args_is_help=True, help="Show the configuration.")
doctor_app = typer.Typer(no_args_is_help=True, help="Find problems.")
app.add_typer(config_app, name="config")
app.add_typer(doctor_app, name="doctor")

General = Annotated[bool, typer.Option("--general", help="Apply no project.")]
Project = Annotated[Path | None, typer.Option(help="Apply the project in this folder.")]
Json = Annotated[bool, typer.Option("--json", help="Print JSON.")]
AllLevels = Annotated[bool, typer.Option("--all-levels", help="Show each level, highest first.")]


SCHEMA_VERSION = 1  # the version of the JSON output
EX_USAGE = 64
EX_CONFIG = 78


def fail(message: str, code: int) -> typer.Exit:
    typer.echo(f"Error: {message}", err=True)
    return typer.Exit(code)


def context_of(general: bool, project: Path | None, **flags: Any) -> Context:
    if general and project:
        raise fail("use --general or --project, not both", EX_USAGE)
    return Context(general, project, flags=tuple(flags.items()))


def shown(key: str, value: Any) -> str:
    if value is None:
        return "<unset>"
    if SETTINGS[key].metadata["secret"]:
        return "<set>"
    # A JSON string or integer is also a TOML value.
    return json.dumps(value, ensure_ascii=False)


def as_dict(key: str, reading: Reading) -> dict[str, Any]:
    secret = SETTINGS[key].metadata["secret"]
    return {
        "key": key,
        "value": None if secret else reading.value,
        "secret": secret,
        "level": reading.level,
        "origin": reading.origin,
        "line": None,  # tomllib gives no line for a value
    }


def as_document(resolved: Resolved, readings: list[tuple[str, Reading]]) -> dict[str, Any]:
    return {
        "schema_version": SCHEMA_VERSION,
        "context": {"project": str(resolved.project) if resolved.project else None},
        "settings": [as_dict(key, reading) for key, reading in readings],
    }


def show(resolved: Resolved, readings: list[tuple[str, Reading]], as_json: bool) -> None:
    if as_json:
        typer.echo(json.dumps(as_document(resolved, readings), indent=2))
        return
    for key, r in readings:
        typer.echo(f"{r.level}\t{r.origin or '-'}\t{key}={shown(key, r.value)}")


def in_use(resolved: Resolved) -> list[tuple[str, Reading]]:
    return [(key, levels[0]) for key, levels in resolved.readings.items()]


def load_or_exit(context: Context) -> Config:
    """No command starts on a broken configuration, except `doctor config`."""
    try:
        return load_config(context)
    except ConfigError as error:
        message = f"{error}\nRun `myapp doctor config` to see every problem."
        raise fail(message, EX_CONFIG) from None


def require_key(key: str) -> None:
    if key not in SETTINGS:
        raise fail(f"{key} is not a setting. Run `myapp config options`.", EX_USAGE)


@config_app.command("list")
def config_list(
    general: General = False,
    project: Project = None,
    as_json: Json = False,
) -> None:
    """Show each value in use and its source."""
    context = context_of(general, project)
    load_or_exit(context)
    resolved = resolve(context)
    show(resolved, in_use(resolved), as_json)


@config_app.command("get")
def config_get(
    key: str,
    all_levels: AllLevels = False,
    general: General = False,
    project: Project = None,
    as_json: Json = False,
) -> None:
    """Show one value and its source."""
    require_key(key)
    context = context_of(general, project)
    load_or_exit(context)
    resolved = resolve(context)
    levels = resolved.readings[key]
    show(resolved, [(key, r) for r in (levels if all_levels else levels[:1])], as_json)


@config_app.command("options")
def config_options(
    key: Annotated[str | None, typer.Argument()] = None,
    as_json: Json = False,
) -> None:
    """Show the settings that exist."""
    if key is not None:
        require_key(key)
    names = {str: "string", int: "integer"}
    options = []
    for name in [key] if key else SETTINGS:
        kind, field = TYPES[name], SETTINGS[name]
        accepted = list(get_args(kind)) if get_origin(kind) is Literal else []
        options.append(
            {
                "key": name,
                "type": names.get(kind, "string"),
                "accepted": accepted,
                "default": field.default,
                "description": field.metadata["help"],
                "secret": field.metadata["secret"],
            }
        )
    if as_json:
        typer.echo(json.dumps({"schema_version": SCHEMA_VERSION, "options": options}, indent=2))
        return
    for o in options:
        values = "|".join(json.dumps(a) for a in o["accepted"]) or "-"
        default = "-" if o["default"] is None else json.dumps(o["default"])
        typer.echo(f"{o['key']}\t{o['type']}\t{values}\t{default}\t{o['description']}")


@doctor_app.command("config")
def doctor_config(
    general: General = False,
    project: Project = None,
    as_json: Json = False,
) -> None:
    """Show the context, the values that load, and each problem with its next step."""
    resolved = resolve(context_of(general, project))
    problems = resolved.problems
    if as_json:
        document = as_document(resolved, in_use(resolved))
        document["problems"] = [asdict(p) for p in problems]
        typer.echo(json.dumps(document, indent=2))
    else:
        typer.echo(
            f"context: project {resolved.project}\n" if resolved.project else "context: general\n"
        )
        if problems:
            typer.echo("No command uses these values until each failure below is fixed:")
        show(resolved, in_use(resolved), as_json=False)
        typer.echo("" if problems else "\nconfig  OK  every value is valid")
        for p in problems:
            typer.echo(f"config  FAIL  {p.place}: {p.message}")
        if problems:
            steps = [p.next for p in problems]
            steps.append("To list every key, run: myapp config options")
            typer.echo("\nNext:\n" + "\n".join(f"  {step}" for step in steps))
    if problems:
        raise typer.Exit(EX_CONFIG)


@app.command()
def sync(
    general: General = False,
    project: Project = None,
    timeout_secs: Annotated[int | None, typer.Option(help="Set the time limit.")] = None,
) -> None:
    """Do the work of the program."""
    config = load_or_exit(context_of(general, project, timeout_secs=timeout_secs))
    typer.echo(f"sync with a timeout of {config.timeout_secs} seconds")


if __name__ == "__main__":
    app()
```

`config options` reads the type, the default, and the description from the fields of `Config`.

### The output

The user file sets three values:

```toml
editor = "nvim"
timeout_secs = 45
log_format = "json"
```

The project file replaces one of them:

```toml
# This project has slow requests.
timeout_secs = 60
```

In `/repo`, the program prints the level, the origin, and the value, with a tab between them:

```text
$ myapp config list
user	/home/you/.config/myapp/config.toml	editor="nvim"
project	/repo/.myapp/config.toml	timeout_secs=60
default	-	api_token=<unset>
user	/home/you/.config/myapp/config.toml	log_format="json"

$ myapp config get timeout_secs --all-levels
project	/repo/.myapp/config.toml	timeout_secs=60
user	/home/you/.config/myapp/config.toml	timeout_secs=45
default	-	timeout_secs=30
```

If the project file has the typo `timeut_secs`, `config list` and `sync` stop with the exit code 78. `doctor config` still runs, and it exits with 78 too:

```text
$ myapp doctor config
context: project /repo

No command uses these values until each failure below is fixed:
user	/home/you/.config/myapp/config.toml	editor="nvim"
user	/home/you/.config/myapp/config.toml	timeout_secs=45
default	-	api_token=<unset>
user	/home/you/.config/myapp/config.toml	log_format="json"

config  FAIL  /repo/.myapp/config.toml: unknown key timeut_secs

Next:
  In /repo/.myapp/config.toml, correct timeut_secs.
  To list every key, run: myapp config options
```

The origin is the file without the line. `tomllib` returns plain values, and `tomlkit` has no public API for the position of a key. The `line` key of `--json` is thus `null`. Only a syntax error has a line, because `TOMLDecodeError` carries it.

## Pattern 2 — `pydantic-settings` for larger configs

For more than about three settings, use [`pydantic-settings`](https://docs.pydantic.dev/latest/concepts/pydantic_settings/). It gives the ladder, the validation, and the binding of nested keys.

```python
from pathlib import Path
from typing import Any

from platformdirs import user_config_path
from pydantic import SecretStr
from pydantic_settings import (
    BaseSettings,
    PydanticBaseSettingsSource,
    SettingsConfigDict,
    TomlConfigSettingsSource,
)

APP = "myapp"
USER_CONFIG = user_config_path(APP) / "config.toml"
PROJECT_CONFIG = Path.cwd() / f".{APP}" / "config.toml"  # for repo-walking, do it externally


# pydantic-settings records what each source gave under the name of its class,
# so the two files need two classes.
class UserFile(TomlConfigSettingsSource):
    pass


class ProjectFile(TomlConfigSettingsSource):
    pass


LEVELS = {
    "InitSettingsSource": ("flag", None),
    "EnvSettingsSource": ("env", None),
    "ProjectFile": ("project", PROJECT_CONFIG),
    "UserFile": ("user", USER_CONFIG),
}


class Recorder(PydanticBaseSettingsSource):
    """The last source. It adds no value, and it keeps what each earlier source gave."""

    seen: dict[str, dict[str, Any]] = {}

    def get_field_value(self, field: Any, field_name: str) -> tuple[Any, str, bool]:
        return None, field_name, False

    def __call__(self) -> dict[str, Any]:
        Recorder.seen = dict(self.settings_sources_data)
        return {}


class Config(BaseSettings):
    timeout_secs: int = 30
    editor: str = "vi"
    api_token: SecretStr | None = None

    model_config = SettingsConfigDict(
        env_prefix=f"{APP.upper()}_",  # MYAPP_
        env_nested_delimiter="__",  # MYAPP_LOG__FORMAT -> log.format
        extra="forbid",  # unknown keys at the file layer = error
        hide_input_in_errors=True,  # an error does not print a wrong value
    )

    @classmethod
    def settings_customise_sources(
        cls,
        settings_cls: type[BaseSettings],
        init_settings: PydanticBaseSettingsSource,
        env_settings: PydanticBaseSettingsSource,
        dotenv_settings: PydanticBaseSettingsSource,
        file_secret_settings: PydanticBaseSettingsSource,
    ) -> tuple[PydanticBaseSettingsSource, ...]:
        # pydantic-settings calls sources high-precedence-first.
        return (
            init_settings,  # 5: CLI flags (pass via Config(**cli_kwargs))
            env_settings,  # 4: MYAPP_* env vars
            ProjectFile(settings_cls, PROJECT_CONFIG),  # 3: project file
            UserFile(settings_cls, USER_CONFIG),  # 2: user file
            Recorder(settings_cls),
            # 1: defaults are taken from the field declarations automatically.
        )


def levels_of(key: str) -> list[tuple[str, Path | None]]:
    """The levels that set `key`, highest first. The first one is in use."""
    set_by = [LEVELS[name] for name, values in Recorder.seen.items() if key in values]
    return [*set_by, ("default", None)]


if __name__ == "__main__":
    config = Config()
    for key in Config.model_fields:
        level, file = levels_of(key)[0]
        print(f"{level}\t{file or '-'}\t{key}={getattr(config, key)!r}")
```

### Mapping back to the canonical ladder

| Canonical layer (low → high) | `pydantic-settings` source                                                    |
| ---------------------------- | ----------------------------------------------------------------------------- |
| 1. Defaults                  | Field default values on the `Config` class                                    |
| 2. User file                 | `UserFile(..., USER_CONFIG)`                                                  |
| 3. Project file              | `ProjectFile(..., PROJECT_CONFIG)`                                            |
| 4. Env vars                  | `env_settings` (uses `env_prefix="MYAPP_"`)                                   |
| 5. CLI flags                 | `init_settings`: pass only the flags that the user set, as `Config(**kwargs)` |

The tuple returned by `settings_customise_sources` has the highest precedence first. The canonical ladder reads from low to high. The contract is the same.

### Provenance with `pydantic-settings`

A `Config` instance does not record the source of a value. The library gives that record to each source instead: `settings_sources_data` holds what every earlier source gave. `Recorder` is the last source, so it sees all of them.

With the files of Pattern 1 and no `log_format`, the program prints:

```text
project	/repo/.myapp/config.toml	timeout_secs=60
user	/home/you/.config/myapp/config.toml	editor='nvim'
default	-	api_token=None
```

- `levels_of` returns every level that sets a key, so it also answers `config get <key> --all-levels`.
- The record has no line, for the reason that Pattern 1 gives.
- `SecretStr` hides a secret in the output, and `hide_input_in_errors` hides a wrong value in an error.

## See also

- [General — Config Precedence](../../../programming/cli-design/03-config-precedence.md) — the canonical rule and XDG paths.
- [General — Config inspection](../../../programming/cli-design/14-config-inspection.md) — the commands and their output.
- [General — Logging & Output](../../../programming/cli-design/01-logging-and-output.md) — same provenance discipline applies to log destinations.
- [`typer-patterns.md`](./typer-patterns.md) — wiring this into Typer commands.
