# Upstream test suite: pin, runner, results, shim

## 1. Pin

- Repository: https://github.com/AlexandreDecan/portion
- Tag `2.6.4` (lightweight) → commit `d3d738bb0671850c385f021ad963c8f0e90f26d6`
  (2026-12-10), resolved with `git ls-remote`.
- The same test files ship in the PyPI sdist `portion-2.6.4.tar.gz`; the spec author's
  copy was taken from the sdist, with `README.md` and
  `pyproject.toml` beside `tests/`.

Test file names at the tag (contents not read by the spec author):

```
tests/__init__.py
tests/test_const.py
tests/test_dict.py
tests/test_discrete.py
tests/test_doc.py
tests/test_func.py
tests/test_interval.py
tests/test_io.py
```

## 2. Runner configuration (from `pyproject.toml` and `.github/workflows/test.yaml`)

- `[tool.pytest.ini_options] addopts = "--benchmark-skip"` — benchmark tests are skipped
  unless overridden.
- Dev dependency group: `pytest>=8.4.2`, `pytest-benchmark>=5.2.3`, `pytest-cov>=7.0.0`,
  `ruff>=0.14.7`. Runtime dependency: `sortedcontainers` (~=2.2 range per metadata; 2.4.0
  installed in the lab).
- CI: `uv sync --locked`, then `uv run pytest --cov-report lcov --cov portion`, on
  Python 3.10, 3.11, 3.12, 3.13, 3.14 and 3.15 (ubuntu-latest).
- `tests/test_doc.py` runs the doctests of the repository's `README.md`, located as
  `<tests dir>/../README.md`, with the globals `{'P': portion}`. The README must sit next
  to `tests/`.

## 3. Collected ids

246 tests. Per class (counts; parametrised ids included):

| file | classes (tests) |
|---|---|
| test_const.py | TestBounds (3), TestInfinities (5) |
| test_dict.py | TestIntervalDict (62) |
| test_discrete.py | TestCreateAPI (4), TestIntInterval (3), TestCharInterval (2) |
| test_doc.py | module-level `test_readme` (1) |
| test_func.py | TestIterate (10) |
| test_interval.py | TestHelpers (3), TestRepr (5), TestInterval (10), TestIntervalReplace (5), TestIntervalApply (4), TestIntervalAdjacent (8), TestIntervalOverlaps (10), TestIntervalComparison (9), TestIntervalContainment (8), TestIntervalIntersection (12), TestIntervalUnion (12), TestIntervalComplement (9), TestIntervalDifference (12), TestIntervalIteration (7) |
| test_io.py | TestToString (7), TestFromString (19), TestStringIdentity (1), TestToData (7), TestFromData (7), TestDataIdentity (1) |

Notable ids (full list: lab file `out/collected.txt`, grouped in `out/ids.md`):
`test_dict.py::TestIntervalDict::test_init_repeating_values[10|100|1000]`,
`test_update_last_value_wins[...]` (7 parametrisations: same-interval-repeated,
fully-covered-by-later, same-bound-with-different-openness, touching-intervals,
single-value-between-intervals, unbounded-intervals,
non-hashable-values-around-hashable-value), the `test_combine_*` family (11 tests),
`test_interval.py::TestIntervalOverlaps::test_overlaps_benchmark[10|100|1000|10000]`,
`TestIntervalIntersection::test_intersect_benchmark[10|100|1000|10000]`,
`TestIntervalComparison::test_equalities[i10-i20-i30]` / `[i11-i21-i31]`,
`TestIntervalComplement::test_identity[i0..i3]`, `TestIntervalDifference::test_with_itself[i0..i5]`,
`test_io.py::TestFromString::test_invalid_strings[...]` with the ids ` `, `1`, `[1`, `1)`,
`)1,2]`, `|`, `[0,1] | `, `[0,1] | 1`, `1 | [0,1]`, `[0,1] | 1 | [2,3]`, `[0,1] || [2,3]`.

## 4. Result against the real package (lab, Python 3.13.3, pytest 9.2.0, pytest-benchmark 5.3.1, pytest-cov 7.1.0)

- Default configuration (`pytest`, run from the suite directory): **235 passed,
  11 skipped**. The skips are the benchmark tests: `test_init_repeating_values` ×3,
  `test_overlaps_benchmark` ×4, `test_intersect_benchmark` ×4.
- `pytest -o addopts="" --benchmark-disable`: **246 passed** (benchmarks run once as
  plain tests).
- 21 `DeprecationWarning`s are emitted during the run (all of them the interval/value
  comparison warning); none is turned into an error.

## 5. What the suite reaches (black-box instrumentation)

Recorded with an import hook and a call profiler (lab `instr/`), without reading the
tests:

- Imports: `import portion as P` in test_dict, test_discrete, test_doc, test_func,
  test_interval, test_io; test_const does `from portion import inf, CLOSED, OPEN` and
  `from portion.const import _PInf, _NInf, Bound`.
- Module attributes used: `AbstractDiscreteInterval`, `CLOSED`, `OPEN`, `Interval`,
  `IntervalDict`, `closed`, `open`, `closedopen`, `openclosed`, `singleton`, `empty`,
  `inf`, `iterate`, `create_api`, `to_string`, `from_string`, `to_data`, `from_data`;
  and `portion.const.Bound`, `portion.const._PInf`, `portion.const._NInf` (the tests
  call `_PInf()` / `_NInf()` and expect the existing singletons back).
- Called from test code: only public API — the constructors, every public `Interval`
  method/property and operator (`&`, `|`, `-`, `~`, comparisons, `in`, `len`, iteration,
  indexing, `hash`, `repr`), every public `IntervalDict` method and the mapping dunders,
  `Bound.__bool__`/`__invert__`, infinity comparisons, negation and hashing, and the four
  converters and `create_api`. No private method is called directly (frame attribution
  of a private generator during `iterate` was confirmed to come from `P.iterate`).
- `test_readme` exercises every README example, including subclassing with
  `from_atomic`, `_mergeable`, discrete intervals and IntervalDict joins.

## 6. Running the suite against spanwise

1. Provide a top-level package named `portion` that re-exports spanwise's public API
   (everything in 00-overview.md's `__all__`, plus `Bound`, `__version__`), and a
   submodule `portion/const.py` exposing `Bound`, `inf`, `_PInf`, `_NInf` (with the
   infinities' classes callable with no arguments and returning the singletons).
   Other submodule paths (`portion.interval`, `portion.dict`, `portion.func`,
   `portion.io`, `portion.api`) are not imported by the tests but are imported by user
   code (00-overview.md lists their contents).
2. Copy `tests/` and `README.md` from the tag (or the sdist) into a directory with this
   layout: `README.md`, `pyproject.toml` (for `addopts`), `tests/`.
3. Install `pytest`, `pytest-benchmark` (needed even when skipping: the `benchmark`
   fixture and `--benchmark-skip` option come from it) and run
   `pytest -p no:cacheprovider -n 4` (with pytest-xdist) or plain `pytest`.
4. Expected: 235 passed, 11 skipped; with `-o addopts="" --benchmark-enable` the
   benchmark tables give a direct speed comparison.
