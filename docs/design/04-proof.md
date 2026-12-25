# 04 Proof

The drop-in claim rests on five kinds of evidence, all run in CI on every change.

| Evidence | What it checks | Where |
|---|---|---|
| portion's own test suite | 246 tests at tag 2.6.4 (commit `d3d738bb`), unmodified, benchmarks run as plain tests, through a test-only `portion` shim; expected 246 passed and nothing else, on CPython 3.10-3.14 | `upstream-suite.yml`, `compat/` |
| recorded behaviours | 4,297 black-box cases from `docs/spec/golden.jsonl` replayed with none skipped on CPython 3.13.3, where they were recorded; results, types, exceptions, messages and warnings | `tests/test_golden.py`, `ci.yml` golden job |
| differential tests | seeded random intervals and operations compared with portion 2.6.4 installed as an oracle | `tests/test_differential.py`, `ci.yml` differential job |
| property tests | the core's algorithms against a naive model written from the specification, on integer bounds with every boundary kind | `crates/spanwise-core/tests/`, `tests/` |
| fuzzing | set-algebra laws of the core on decoded random intervals (commutativity, `~~a == a`, `a - b == a & ~b`, containment against a linear scan, normal form) | `fuzz/`, `ci.yml` fuzz job |

portion's suite is cloned when the job runs and never committed; the people writing spanwise
read only its pass/fail output and assertion messages (see NOTICE).

## Negative controls

Each check was shown to fail once against deliberately broken code (for example a union that
drops the adjacency rule, an intersection that keeps the right operand's bound object on ties,
a hook dispatch that ignores an overridden `_mergeable`) and to pass again once the code was
restored.
