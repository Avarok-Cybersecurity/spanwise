# spanwise design

spanwise is a Python library of intervals with the interface and the results of the Python
package portion 2.6.4, computed by a Rust core. These notes describe how it is built and how its
claims are proven. The chapters:

| Chapter | What it covers |
|---|---|
| [01 Interface](design/01-interface.md) | the exact interface matched, where it is specified, what differs |
| [02 Architecture](design/02-architecture.md) | the generic Rust core, the PyO3 binding, the Python package, subclass hooks |
| [03 Speed](design/03-speed.md) | why it is faster: the mechanism and the predicted numbers |
| [04 Proof](design/04-proof.md) | the upstream suite, recorded behaviours, differential and property tests, fuzzing, negative controls |
| [05 Benchmarks](design/05-bench.md) | workloads, method, runner and the raw data |

The behaviour being matched is written down in [`docs/spec/`](spec/), a black-box specification
produced before any implementation existed (see [NOTICE](../NOTICE)). Item-by-item compatibility
is in [COMPAT.md](COMPAT.md).

## Rules the code follows

- The core (`crates/spanwise-core`) is `no_std` + `alloc`, performs no I/O and knows nothing
  about Python: bound comparison and the two subclass hooks reach it through traits, so the same
  algorithms run on plain integers in the property tests and on Python objects in the extension.
- No implicit defaults in the core: every operation receives its comparison and hook
  implementations explicitly. portion's documented defaults (`conv=repr`, the string patterns,
  `klass=Interval`) live only in the Python signatures that expose them.
- `#![forbid(unsafe_code)]` in both crates; every tracked source file is at most 250 lines
  (`scripts/guards.sh`, run in CI).
- One source for each fact: the benchmark charts and tables are generated from the committed JSON
  Lines; the compatibility table names the test that checks each row.
- Every check was shown to fail once against deliberately broken code before it was trusted.

## Fuzzing

`fuzz/` holds one cargo-fuzz target. It runs for two minutes on every change and for half an hour every week, with
overflow checks on, from the seeds and what earlier runs collected.

- `algebra`: two sets of intervals: normal form, and the laws of union, intersection, complement and difference against a linear scan.

Without a target: bounds whose comparison fails, interval dictionaries, reading and writing text, and the Python layer.
