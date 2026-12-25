# 02b — Semantics: comparisons, equality, hashing, bound requirements

All models here were verified exhaustively over every atomic on `{0,1,2,3}` with all
boundary combinations plus unions, half-infinite and empty intervals, against values
`-1, 0, 0.5, 1, 1.5, 2, 3, 4` (lab script `hyp_cmp.py`: 0 mismatches).

## 1. Interval vs interval: `<`, `<=`, `>`, `>=`

These are not a total order; they read "entirely to the left/right of". For non-atomic
operands only the enclosure bounds matter (`lower/left` of the first atomic,
`upper/right` of the last). **If either operand is empty, all four are `False`.**
Otherwise, with `a` on the left:

| Operator | True iff |
|---|---|
| `a < b` | `a.upper < b.lower`, or `a.upper == b.lower` and (`a.right == O` or `b.left == O`) |
| `a <= b` | `a.upper < b.upper`, or `a.upper == b.upper` and (`a.right == O` or `b.right == C`) |
| `a > b` | `a.lower > b.upper`, or `a.lower == b.upper` and (`a.left == O` or `b.right == O`) |
| `a >= b` | `a.lower > b.lower`, or `a.lower == b.lower` and (`a.left == O` or `b.left == C`) |

So `P.closed(0,1) < P.closed(1,2)` is `False` but `P.closedopen(0,1) < P.closed(1,2)` is
`True`; `P.closed(0, 2) <= P.closed(1, 3)` is `True`; with `a, b = P.closed(0, 4),
P.closed(1, 2)` none of `a < b`, `a > b`, `a <= b`, `a >= b` hold while `b <= a` and
`b >= a` both do. If `a < b` then `a <= b`, `b > a`, `b >= a`, and none of the converse
relations hold. `sorted()`/`max()` on intervals use these (`sorted([P.closed(0,5),
P.closed(1,2)])` keeps input order because neither is `<` the other).

A subclass on either side changes nothing (portion fixed an infinite recursion for
`subclass > Interval` in 2.3.1; spanwise must not recurse either).

## 2. Interval vs value (deprecated, still supported)

Any non-`Interval` right operand `v` is treated as a value. Each comparison first emits
`DeprecationWarning` with message `Comparing an interval and a value is deprecated.
Convert value to singleton first.` (category `DeprecationWarning`; it is emitted even
when the interval is empty and even when the comparison then raises), then:

| Operator | True iff (empty interval → always `False`) |
|---|---|
| `a < v` | `a.upper < v`, or `a.upper == v` and `a.right == O` |
| `a <= v` | `a.upper < v` or `a.upper == v` |
| `a > v` | `a.lower > v`, or `a.lower == v` and `a.left == O` |
| `a >= v` | `a.lower > v` or `a.lower == v` |

Value on the left goes through Python's reflection: `2 > P.closed(0,1)` calls
`int.__gt__` (→ `NotImplemented`) then `Interval.__lt__(2)` (warning included), so
`v op a` ≡ `a reflected-op v` exactly. When the value is `P.inf`/`-P.inf` on the left, the
infinity's own method answers first and **no warning** is emitted (`P.inf > P.closed(0,1)`
is `True`, `P.inf < P.closed(0,1)` is `False`, `-P.inf < P.closed(0,1)` is `True`); on the
right (`P.closed(0,1) < P.inf`) the interval answers and warns. Incomparable values raise
the Python `TypeError` after the warning (`P.closed(0,1) < 'a'`). The README's advice:
compare with `P.singleton(v)` instead (`P.singleton(0) < P.closed(0, 10)` is `False`,
`P.singleton(0) <= P.closed(0, 10)` is `True`).

## 3. Equality and inequality

`a == b` (both `Interval`, any classes): same number of atomics and, pairwise,
`left == left`, `lower == lower`, `upper == upper`, `right == right`. No ordering
comparison is involved, so intervals of incomparable types compare unequal without error
(`P.closed(0,1) == P.closed('a','b')` → `False`). Equal-valued bounds of different types
are equal (`P.closed(0, 1) == P.closed(0.0, 1.0)`). All empty intervals are equal. A
non-`Interval` operand → `NotImplemented` (so `== 1` is `False`, `== None` is `False`,
`== (P.CLOSED, 0, 1, P.CLOSED)` is `False`). `!=` is the negation via Python's default.
The class is ignored: `P.closed(0,1) == D.closed(0,1)` for a `create_api` module `D`.

## 4. Hashing

`hash(i) == hash((i.lower, i.upper))` — only the enclosure's bound *values* participate,
not the boundaries and not inner atomics: `hash(P.closed(0,1)) == hash(P.open(0,1)) ==
hash((0, 1))`, `hash(P.closed(0,1) | P.closed(2,3)) == hash((0, 3))`,
`hash(P.empty()) == hash((P.inf, -P.inf))`, and with portion's infinity hashes
`hash(P.open(-P.inf, P.inf)) == hash((-P.inf, P.inf)) == hash((float('-inf'),
float('inf')))`. Intervals are hashable iff their (enclosure) bounds are (`P.closed([1],
[2])` builds fine, `hash()` raises `TypeError: unhashable type: 'list'`). Equal intervals
hash equal, so `{P.closed(0,1): 1, P.closed(0,1) | P.singleton(1): 2}` has one key.

## 5. Bounds of arbitrary types

Bounds are compared only with Python rich comparisons and `==`; portion never converts
them. Requirements and consequences:

- Within one interval (and between intervals that are combined) bounds must be mutually
  comparable; otherwise the Python `TypeError` propagates from construction, `|`, `&`,
  `-`, `in`, `<`… e.g. `P.closed(0, 1) |
  P.closed('a','b')`, `'a' in P.closed(0,1)`, `datetime.datetime(2020,1,5) in
  P.closed(date(2020,1,1), date(2020,1,10))` all raise `TypeError`.
- `None` is not orderable: `P.closed(None, 1)` raises `TypeError`.
- Mixed numeric types work (`P.closed(True, 1)` → `[True]`; ints with floats; `Decimal`).
- Tuples, strings, dates, datetimes compare lexicographically/chronologically as Python
  does (`(1,2) in P.closed((1,1),(1,3))` is `True`; `'bb' in P.closed('b','c')` is `True`).
- `float('inf')`/`float('-inf')` are ordinary values: they do not open the boundary and
  are not converted (`P.closed(0, float('inf'))` → `[0,inf]`, which unions with
  `P.closed(5, P.inf)` to `[0,+inf)`).
- NaN: every atomic touching NaN is empty at construction (01-api-interval.md).
- Portion's infinities compare against anything, so mixing them with any type is fine.

Observed with a bound class that defines **only `__lt__` and `__eq__`** (Python derives
`>` by reflection but not `<=`/`>=`): these work — construction, `singleton`, union,
intersection, value and interval containment, complement, `adjacent`, interval `<`/`>`,
`==`, `hash`, unions with infinities; these raise `TypeError: '<=' not supported…` (or
`'>='`) — difference, `overlaps`, interval `<=`/`>=`, `IntervalDict` assignment and
`iterate`. A drop-in should use the same operators where it matters: to be safe, compute
with `<` and `==` only in the operations listed as working.

## 6. Identity of bound objects

Results never copy bound objects; they reuse the operands' objects. Which object survives
when several compare equal is fully determined by the rules in 02-semantics.md (first in
stable sort order for unions; the left operand's on ties for intersections; differences
follow from `a & ~b`, so a cut point comes from `b`). For example
`P.closed(0, 1) & P.closed(0.0, 1.0)` → `[0,1]`, the reverse → `[0.0,1.0]`, and
`P.closed(0, 5) - P.closed(0.0, 1.0)` → `(1.0,5]`.
