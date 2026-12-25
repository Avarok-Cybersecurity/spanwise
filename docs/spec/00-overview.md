# 00 — Overview of the target: portion 2.6.4

This is a black-box specification of the PyPI package **portion 2.6.4**, written so that an
independent implementation, **spanwise** (MIT OR Apache-2.0, Rust core through PyO3 and
maturin plus a Python layer), can be a drop-in replacement. It was produced clean-room:
only packaging metadata, the README and changelog, GitHub issue texts, file names,
signatures and docstrings read at run time, and observed behaviour were used (see
`SOURCES.md`). Nothing here comes from portion's implementation or test source code.

## What it does

portion models **intervals over any totally ordered Python values** (ints, floats,
strings, dates, datetimes, Decimals, tuples, user classes) and offers:

- closed, open and half-open intervals, bounded or (semi-)infinite (with its own `inf`);
- an `Interval` is a *set*: an automatically simplified, sorted union of disjoint atomic
  intervals (the empty union is the empty interval);
- union, intersection, difference, complement, containment of values and intervals,
  emptiness/atomicity/overlap/adjacency tests and an unusual family of `<`, `<=`, `>`, `>=`;
- transformations (`replace`, `apply`), discrete iteration (`iterate`);
- `IntervalDict`, a mutable mapping from intervals to values with range queries;
- conversion to and from strings (`to_string`, `from_string`) and lists of 4-tuples
  (`to_data`, `from_data`);
- experimental specialisation: `AbstractDiscreteInterval` and `create_api`, which build an
  API bound to an `Interval` subclass.

## Identity

| Item | Value |
|---|---|
| Distribution | `portion`, version `2.6.4` (wheel `portion-2.6.4-py3-none-any.whl`) |
| `portion.__version__` | `'2.6.4'` (read from installed metadata; changelog 2.6.1 says it uses `importlib.metadata`) |
| Summary | `Python data structure and operations for intervals` |
| Licence | `LGPL-3.0-or-later` — `License-Expression` field of `portion-2.6.4.dist-info/METADATA`, and `license = "LGPL-3.0-or-later"` in `pyproject.toml` at tag `2.6.4` (commit `d3d738bb0671850c385f021ad963c8f0e90f26d6`); licence file `LICENSE.txt` (name only) |
| Requires-Python | `>=3.10` (classifiers 3.10 … 3.15, CPython only) |
| Runtime dependency | `sortedcontainers~=2.4` (it shows through: see 01c-api-intervaldict.md, views) |
| Build backend | hatchling |
| Typed | **no** — no `py.typed`, no stubs; signatures carry no annotations |
| Repository | https://github.com/AlexandreDecan/portion, tag `2.6.4` → `d3d738bb0671850c385f021ad963c8f0e90f26d6` (2026-12-10) |
| Author | Alexandre Decan |

Wheel layout (file names from `RECORD`): `portion/__init__.py`, `api.py`, `const.py`,
`dict.py`, `func.py`, `interval.py`, `io.py`. Each is importable as a submodule and the
package exposes them as attributes (`portion.api`, `portion.const`, `portion.dict`,
`portion.func`, `portion.interval`, `portion.io`).

## Public names

`portion.__all__` (exact order):

```
['CLOSED', 'OPEN', 'AbstractDiscreteInterval', 'Interval', 'IntervalDict', 'closed',
 'closedopen', 'create_api', 'empty', 'from_data', 'from_string', 'inf', 'iterate',
 'open', 'openclosed', 'singleton', 'to_data', 'to_string']
```

`sorted(dir(portion))` additionally contains `Bound`, `__version__`, the six submodules
above and `importlib` (a stray module reference). `Bound` is reachable as `portion.Bound`
but is **not** in `__all__`, so `from portion import *` does not bind it.

Where each public object lives (its `__module__`, which shows in reprs such as
`<class 'portion.interval.Interval'>`):

| Name | Kind | `__module__` / home |
|---|---|---|
| `Interval`, `AbstractDiscreteInterval` | classes | `portion.interval` |
| `IntervalDict` | class (subclass of `collections.abc.MutableMapping`) | `portion.dict` |
| `Bound` (`CLOSED`, `OPEN`) | `enum.Enum` subclass | `portion.const` |
| `inf` | singleton instance of `_PInf`; `-inf` is the singleton `_NInf` | `portion.const` |
| `closed`, `open`, `openclosed`, `closedopen`, `singleton`, `empty`, `iterate` | functions | `portion.func` |
| `to_string`, `from_string`, `to_data`, `from_data` | functions | `portion.io` |
| `create_api` | function | `portion.api` |

Submodule contents a compatibility shim may need (names visible with `dir()`):
`portion.const` has `Bound`, `inf`, `_PInf`, `_NInf` (portion's own test suite imports
`_PInf`, `_NInf`, `Bound` from here — see test-suite.md); `portion.interval` has
`Interval`, `AbstractDiscreteInterval`, `Atomic` (a namedtuple, see 01d) and a deprecated
function `mergeable(a, b)` that emits `DeprecationWarning('This function is deprecated,
use Interval._mergeable instead.')` and returns `Interval._mergeable(a, b)`;
`portion.func` has the constructors and `iterate`; `portion.io` the four converters;
`portion.dict` has `IntervalDict`; `portion.api` has `create_api`.

## Documents in this spec

| File | Content |
|---|---|
| `01-api-interval.md` | `Interval`: construction, properties, operators, dunders |
| `01b-api-functions.md` | constructors, `inf`/`-inf`, `Bound`, `iterate` |
| `01c-api-intervaldict.md` | `IntervalDict` API |
| `01d-api-io-ext.md` | `to/from_string`, `to/from_data` signatures; `create_api`, `AbstractDiscreteInterval`, subclass hooks |
| `02-semantics.md` | normalisation and set-operation algorithms (verified models) |
| `02b-semantics-compare.md` | comparisons, containment, equality, hashing, bound requirements |
| `03-intervaldict.md` | IntervalDict semantics |
| `04-strings-data.md` | string grammar, round trips, data format |
| `05-edge-cases.md`, `05b-edge-cases.md` | observed input/output pairs |
| `golden.jsonl`, `golden-format.md` | 4,297 replayable black-box records |
| `performance-claims.md` | performance documentation, issues and measured timings |
| `test-suite.md` | running portion's own suite against spanwise |
| `SOURCES.md` | sources and the clean-room record |

## Conventions used in this spec

- `P` is `import portion as P` (for spanwise: `import spanwise as P`).
- "atomic" means one contiguous interval `(left, lower, upper, right)`; an `Interval` holds
  a sorted list of non-empty, pairwise non-mergeable atomics.
- `C`/`O` abbreviate `P.CLOSED`/`P.OPEN`.
- Every error string quoted in backticks is the exact `str(exception)`.
- Where an error arises from Python itself while comparing or converting *user values*
  (e.g. `'<' not supported between instances of 'int' and 'str'`), only the exception
  type is contractual; the operand order in such messages depends on which comparison the
  implementation happens to perform first.
