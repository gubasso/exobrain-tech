# Typing a Python project

The typing contract of a Python project: which type carries which data, how a fallible operation reports a failure, and how an untyped library enters the code. mypy and ruff hold the types, and one pyright rule refuses a call that ignores its `Result`. [01 — Quality gates](./project-bootstrap-spec/01-quality-gates.md#typecheck--mypy-strict) configures them. No check holds the whole contract, as [What each check holds](#what-each-check-holds) states. The `Result` rule at the exit boundary is in [Error handling](./cli-spec/error-handling-python.md#a-result-inside-the-program). The worked example is the vitals project, a Textual dashboard ([gubasso/vitals](https://github.com/gubasso/vitals), v0.1.0). `Result` binds a project. A single script raises typed errors instead, as [A single Python script](./single-script.md#errors-are-typed-errors) states.

## Which type carries which data

| Data                                                          | Type                                                        |
| ------------------------------------------------------------- | ----------------------------------------------------------- |
| Outside data: a configuration file, the environment, a flag   | a pydantic model with `frozen=True` and `extra="forbid"`    |
| An internal value that crosses a module: a sample, a snapshot | `@dataclass(frozen=True, slots=True, kw_only=True)`         |
| A quantity with a unit                                        | a `NewType`, such as `Percent`, `Celsius`, `Bytes`, `Watts` |
| A closed set of names                                         | an `enum.StrEnum`                                           |
| The interface of an adapter                                   | a `typing.Protocol`, so a test passes a fake                |
| The outcome of a fallible operation                           | `Result[T, E]` from `returns`, with a typed `E`             |

pydantic validates where data enters, and nowhere else: inside the program a frozen dataclass is cheaper and cannot change. No `dict[str, Any]` crosses a module boundary.

```python
Celsius = NewType("Celsius", float)


@dataclass(frozen=True, slots=True, kw_only=True)
class TemperatureSample:
    cpu_package: Celsius | None
    nvme: Celsius | None
```

## A fallible operation returns a Result

A function that can fail returns `Result[T, E]` from [returns](https://returns.readthedocs.io/en/latest/pages/result.html), and `E` is a typed error of its domain: a frozen dataclass with a `StrEnum` kind and a detail. It never raises the failure to its caller. Compose results with `bind`, `map`, and the do-notation of `Result.do`:

```python
def collect_memory(source: MemorySource) -> Result[MemorySample, CollectorError]:
    return Result.do(
        MemorySample(memory=memory, swap=swap)
        for memory in source.memory()
        for swap in source.swap()
    )
```

`Result` is an abstract class, not a union of `Success` and `Failure`, so mypy cannot prove a `match` on it exhaustive. Match on a helper that returns the union, and `exhaustive-match` fails the `match` that misses a case:

```python
def outcome[T, E](result: Result[T, E]) -> Success[T] | Failure[E]:
    if isinstance(result, Success):
        return result
    if isinstance(result, Failure):
        return result
    raise TypeError(type(result).__name__)  # returns defines no third case


match outcome(snapshot.gpu):
    case Success(gpu):
        panel.show(gpu)
    case Failure(error):
        panel.show_failure(error)
```

`Result.value_or(None)` does not type-check where the value type excludes `None`. A helper `value_or_none(result) -> T | None` that matches on `outcome` does.

### What each check holds

A caller reads each `Result`. A raised exception that nobody handles stops the program. A `Failure` that nobody reads disappears, and the program goes on.

| The caller writes             | What holds it                                                  |
| ----------------------------- | -------------------------------------------------------------- |
| A `match` that misses a case  | mypy `exhaustive-match`, on the union that `outcome` returns   |
| `push()`, and reads no result | pyright `reportUnusedCallResult`. mypy and ruff report nothing |
| `_ = push()`                  | No check. A reviewer reads the reason                          |

`reportUnusedCallResult` reports each call whose value nobody uses, not only a `Result`. Write `_ =` where nobody needs the value, as in `_ = path.write_text(text)`. Where `_ =` drops a `Result`, give the reason in a comment on that line. In a test, assert on the `Result` instead.

## An untyped library enters through one adapter

One adapter module imports an untyped or partly typed library, and nothing else does. The adapter wraps each call with `@safe`, maps the caught exception to an error kind with `.alt`, and exposes a typed facade. `@safe` appears in an adapter and nowhere else. The one `# type: ignore` names its code:

```python
import pynvml  # type: ignore[import-untyped]


def first_gpu(self) -> Result[GpuSample, CollectorError]:
    return safe(_read_first_gpu)().alt(nvml_error)
```

A library can raise an error that no type shows. The adapter turns that error into a `Result`, and no check proves that every call has an adapter.

A test of the import boundary parses every module with `ast` and fails when a second module imports the library.

## Python 3.15 lazy imports

With `requires-python = ">=3.15"`, ruff proposes `lazy from` imports ([PEP 810](https://peps.python.org/pep-0810/)) for a name that only annotations use, where older targets moved it under `if TYPE_CHECKING:`. A lazy import loads on first use, so a dataclass and a pydantic model still resolve their annotations at runtime.
