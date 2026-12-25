# golden.jsonl — format and replay

`golden.jsonl` holds **4,297** black-box cases recorded from portion 2.6.4 on CPython
3.13.3 by the lab generator `gen_golden.py` (fixed seed 20261225; output identical under
different `PYTHONHASHSEED` values). One JSON object per line.

## Fields

| field | presence | meaning |
|---|---|---|
| `id` | always | `<cat>-<5-digit sequence>`; unique |
| `cat` | always | category (table below) |
| `setup` | optional (622) | list of Python statements to `exec`, in order, in the case's namespace (may define classes, an `IntervalDict` `d`, helpers) |
| `expr` | always | a Python expression to `eval` in that namespace |
| `repr` | on success (4,067) | `repr()` of the value |
| `type` | on success | `type(value).__name__` |
| `raises` | on failure (230) | `{"type": <exception class name>, "message": str(exc), "msg_exact": bool}` |
| `warnings` | optional (334) | list of `[category name, message]` emitted during setup+expr, in order |

`msg_exact: true` (160 cases) means the message is interface and must match exactly;
`false` (70) means the message comes from Python operating on user values (bound
comparisons, string concatenation, unpacking, `int()` parsing, regex type checks): only
the exception type must match.

The namespace for each case is fresh and contains only `P` (the package),
`datetime` (module) and `islice` (`itertools.islice`). Discrete-interval cases define
their classes in `setup` (`IntInterval` with `_step = 1`, `CharInterval` with
`_incr`/`_decr`, `NaturalInterval` overriding `from_atomic`) and the matching
`create_api` modules `D`, `C`, `N`.

## Categories

| cat | cases | content |
|---|---|---|
| binop | 851 | `|`, `&`, `-` between random intervals (ints, floats, strings, dates, infinities) |
| method | 504 | `contains`/`in`, `overlaps`, `adjacent`, `enclosure`, `atomic`, `empty`, indexing, `len`, `list` |
| scalar | 482 | interval vs value comparisons and membership (with `DeprecationWarning`) |
| unary | 473 | `~`, properties, `repr`, `hash` equalities |
| idict | 448 | `IntervalDict` operation sequences in `setup`, queried by `expr` |
| replace | 217 | `replace` with values, callables, `ignore_inf` |
| iterate | 197 | `list(P.iterate(...))` / `islice` with steps, `base`, `reverse` |
| to_string | 185 | default and custom `to_string` parameters |
| discrete | 183 | `IntInterval`, `CharInterval`, `NaturalInterval` operations |
| ctor | 179 | constructors, `from_atomic`, invalid arguments |
| from_string | 162 | parsing, custom patterns, failures |
| roundtrip | 145 | `from_string(to_string(x))`, `from_data(to_data(x))` |
| apply | 104 | `apply` with tuples, intervals, bad returns |
| to_data | 92 | `to_data` with `conv`, `pinf`, `ninf` |
| const | 54 | `inf`, `Bound`, comparisons and hashes of constants |
| from_data | 21 | `from_data` conversions and errors |

## Replay

```python
import datetime, itertools, json, warnings
import spanwise as P

def replay(path="golden.jsonl"):
    failures = []
    for line in open(path):
        case = json.loads(line)
        ns = {"P": P, "datetime": datetime, "islice": itertools.islice}
        got = {}
        with warnings.catch_warnings(record=True) as caught:
            warnings.simplefilter("always")
            try:
                for stmt in case.get("setup", []):
                    exec(stmt, ns)
                value = eval(case["expr"], ns)
                got = {"repr": repr(value), "type": type(value).__name__}
            except Exception as exc:
                got = {"raises": {"type": type(exc).__name__, "message": str(exc)}}
        ok = True
        if "raises" in case:
            want = case["raises"]
            ok = "raises" in got and got["raises"]["type"] == want["type"] and (
                not want["msg_exact"] or got["raises"]["message"] == want["message"])
        else:
            ok = got.get("repr") == case["repr"] and got.get("type") == case["type"]
        warned = [[w.category.__name__, str(w.message)] for w in caught]
        if warned != case.get("warnings", []):
            ok = False
        if not ok:
            failures.append((case["id"], case, got, warned))
    return failures
```

Notes for a reimplementation:

- `type` names are compared literally: values must have the class names portion uses
  (`Interval`, `IntervalDict`, `Bound`, `_PInf`, `_NInf`, `list`, …), and user subclasses
  keep their own names.
- Python-generated messages in `msg_exact: true` cases (for example `list index out of
  range` from interval indexing) are part of the recorded behaviour; matching them is
  easiest by delegating to the same Python operations.
- Warnings are compared including count: one `DeprecationWarning` per deprecated
  interval/value comparison performed.
- The corpus was recorded under Python 3.13; `re` error class names (`PatternError`) and
  some built-in messages differ on older interpreters.
