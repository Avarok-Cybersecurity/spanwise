# Performance: claims and measured baseline

## 1. What the project says about speed

portion does not market itself on speed. Claims, paraphrased from public sources:

- **README**: `iterate` with a `base` that returns a single value for every input may be
  very inefficient on intervals made of many atomics (the caller is advised to make
  `base` cheap, or snap to the step).
- **`IntervalDict` docstring (runtime)**: the structure is not meant to be the fastest
  possible; its performance depends on the number of distinct values stored.
- **CHANGELOG** performance entries: 1.1.0 — simplification of unions in linear time;
  2.0.0 — large speed-ups of interval creation and operations (#21) and a fix for slow
  complement (#20); 2.1.4 — faster `IntervalDict.get`, `copy` and `|`; 2.2.0 — faster
  lookups (#65) and intersections (#66); 2.3.1 — faster lookups and `iterate`;
  2.4.0 — faster `repr`/`to_string` (#76); 2.6.2 — faster creation and union of large
  overlapping disjunctions, faster `in`, binary search in containment (#107), faster
  `IntervalDict.update` for hashable values (#108).
- **GitHub issues** (user reports, not claims): #20 complement of ~800 atomics took ~7 s
  and ~1,400 atomics ~23 s (2020); #21 general slowness report; #49 filling an
  `IntervalDict` towards 600k entries slowed to tens of insertions per second; #50
  iteration speed; #73 performance report; #91 quadratic overlap detection; #104
  (unmerged PR) argues construction merging and `combine` are quadratic / O(n·m); #105
  (unmerged PR) proposes a Rust backend; #107 merged binary search; #108 enum-valued
  `IntervalDict` construction behaving like O(n² log n); #112 (open) asymmetric
  `IntervalDict` query time depending on where in the domain the key lies.

A drop-in reimplementation therefore competes against a modest baseline; the measured
numbers below are the targets to beat.

## 2. Measured baseline (portion 2.6.4)

Machine: Apple M3 Max, 16 CPUs, 64 GB, macOS 27.2 arm64, CPython 3.13.3. The machine
was heavily shared (load average ~52 during the run), so treat numbers as indicative
(likely inflated); re-measure both libraries side by side on a quiet machine. Each figure
is the median of 3–5 runs (lab script `perf/bench2.py`, raw output `perf/results2.txt`).

Data: `X` = 10,000 disjoint closed atomics `[3i, 3i+1]`; `Y` = 10,000 open atomics
`(3i+0.5, 3i+2.5)` overlapping them; IntervalDict built from `[2i, 2i+1]` keys.

| operation | time |
|---|---|
| `P.Interval(*atoms)` with 10k atomics | 6.2 ms |
| `X & Y` (10k × 10k) | 98.8 ms |
| `X | Y` | 14.0 ms |
| `X - Y` | 387.1 ms |
| `~X` | 24.0 ms |
| `X == P.Interval(*atoms)` | 6.9 ms |
| `X & atomic`, `X.overlaps(atomic)` | 0.04 ms, 0.01 ms |
| incremental `x = x | atomic`, 1,000 / 2,000 / 4,000 times | 505 ms / 1,112 ms / 5,464 ms (superlinear) |
| 10k `value in X` (10k atomics) | 39.6 ms |
| 10k `value in` a 2-atomic interval | 2.1 ms |
| 1k `atomic in X` | 7.4 ms |
| `IntervalDict`: 2k assignments, distinct values | 2,748 ms |
| `IntervalDict`: 2k assignments, 10 distinct values | 376 ms |
| `IntervalDict(list of 10k pairs)`, distinct values | 72,257 ms |
| 10k `d.get(value)` on 2k entries | 9,026 ms |
| 1k `d[interval]` slices on 2k entries | 2,147 ms |
| `combine` of two 2k-key, 10-value dicts | 1,301 ms |
| `to_string(X)` | 95.9 ms |
| `from_string(s, int)`, 10k atomics, 152,589 chars | 272.3 ms |
| `to_data(X)` / `from_data(...)` | 25.8 ms / 25.0 ms |
| `list(iterate(P.closed(0, 99999), step=1))` (100k values) | 22.3 ms |
| `list(iterate(X, step=1))` (10k atomics, 20k values) | 71.8 ms |
| `repr(X)` | 3.4 ms |
| `hash(X)` | below timer resolution |

## 3. Observations useful for setting targets

- Operations between two large intervals are roughly linear; the dominant cost in
  workloads is repeated small updates (incremental union is quadratic-ish because every
  result is a new normalised interval) and `IntervalDict`, whose cost grows with the
  number of distinct values (measured: with 2k distinct values a single `get` costs
  ~0.9 ms).
- `IntervalDict` construction from many distinct-valued pairs is the slowest path
  measured (~7 ms per item at 10k items) and matches issues #49, #104 and #108.
- Difference is ~4× slower than intersection on the same inputs.
- The upstream test suite contains pytest-benchmark tests (11, skipped by default; see
  test-suite.md); they can be run with `-o addopts="" --benchmark-enable` to compare.
