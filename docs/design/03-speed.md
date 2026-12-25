# 03 Speed

## Where portion spends its time

portion is pure Python. Its black-box timings (docs/spec/performance-claims.md, measured on a
loaded machine) show three kinds of cost:

- **Per-atomic interpreter work** in operations between large intervals: 10,000-atomic `&` took
  about 99 ms, `-` about 387 ms, `~` about 24 ms.
- **Repeated small updates.** Every operation returns a new normalised interval, so a loop of
  `x = x | atomic` re-processes the whole interval each time: 2,000 steps took about 1.1 s and
  4,000 about 5.5 s.
- **`IntervalDict` scans.** An assignment visits every stored entry and a point lookup searches
  them, so 2,000 assignments with distinct values took about 2.7 s, 10,000 lookups on 2,000
  entries about 9 s, and building from 10,000 distinct-valued pairs about 72 s.

## What spanwise does instead

- **Compiled sweeps over sorted atomics.** Union is a merge of two sorted runs; intersection,
  complement and difference are single passes; value containment is a binary search. The
  algorithms are the specified ones (same results, same surviving bound objects), executed in
  Rust over a contiguous vector.
- **Native keys.** Exact `int`, `float` and the infinity singletons are compared in Rust without
  calling back into Python; any other type is compared by Python's own operators, so dates,
  decimals, strings and user classes keep their semantics and still skip the interpreter
  overhead around each comparison.
- **No hook calls unless a class asks for them.** `Interval` itself (and subclasses that override
  neither `from_atomic` nor `_mergeable`) never call back into Python to create or merge atomics.
- **Indexed `IntervalDict`.** A sorted index of owned atomics answers point lookups and finds the
  entries an assignment overlaps by binary search, and a hash index finds the entry holding an
  equal value for built-in value types, so an assignment touches only what it changes.

## Prediction

Made before measuring: 10-50× on operations between large intervals (interpreter loop to
compiled loop), more on incremental unions (a quadratic interpreter loop becomes a quadratic
memory copy of pointers, which is cheap at these sizes), two to three orders of magnitude on
`IntervalDict` assignment and lookup with many distinct values (a scan becomes a binary search),
and the smallest gain (2-5×) on tiny intervals, where per-call overhead dominates. The measured
results are in the README's benchmark table and in [05 Benchmarks](05-bench.md).
