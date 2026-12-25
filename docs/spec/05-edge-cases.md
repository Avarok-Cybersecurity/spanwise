# 05 — Edge cases (part 1)

Every line below was produced by running the expression against portion 2.6.4 (lab script
`gen_edges.py`); outputs are reprs, `raises` shows the exception type and message, and
`(+ DeprecationWarning)` marks a warning emitted during evaluation. Message strings marked
as interface in 01-api*.md must match exactly; messages produced by Python itself (list
indexing, operator fallbacks, unpacking) need only match type and meaning. Namespace: `P`
is the package, plus `datetime`, `Decimal`, `islice`. Part 2: 05b-edge-cases.md.

## Construction and normalisation

- `P.closed(2, 1)` → `()`
- `P.open(1, 1)` → `()`
- `P.closedopen(1, 1)` → `()`
- `P.closed(1, 1)` → `[1]`
- `P.closed(-P.inf, P.inf)` → `(-inf,+inf)`
- `P.closed(P.inf, P.inf)` → `()`
- `P.singleton(-P.inf)` → `()`
- `P.closed(float('nan'), 1)` → `()`
- `P.closed(float('-inf'), float('inf'))` → `[-inf,inf]`
- `P.closed(1, 1.0)` → `[1]`
- `P.closed(True, 1)` → `[True]`
- `P.closed(Decimal('0.1'), 1) | P.open(Decimal('0.5'), 2.5)` → `[Decimal('0.1'),2.5)`
- `P.closed(1, 'a')` → raises `TypeError: '<' not supported between instances of 'int' and 'str'`
- `P.Interval(P.closed(0, 1), 5)` → raises `TypeError: Parameters must be Interval instances`
- `P.Interval.from_atomic(P.CLOSED, -P.inf, 1, P.CLOSED).left` → `OPEN`
- `P.Interval.from_atomic(True, 0, 1, True)` → `(0,1)`
- `P.closed(0, 1) | P.closed(1, 2)` → `[0,2]`
- `P.closed(0, 1) | P.open(1, 2)` → `[0,2)`
- `P.closedopen(0, 1) | P.openclosed(1, 2)` → `[0,1) | (1,2]`
- `P.closedopen(0, 1) | P.closedopen(1, 2)` → `[0,2)`
- `P.open(0, 1) | P.singleton(1) | P.open(1, 2)` → `(0,2)`
- `P.open(0, 1) | P.singleton(0)` → `[0,1)`
- `P.closed(1, 2) | P.closed(3, 4) | P.closed(2, 3)` → `[1,4]`
- `P.closed(0, 1) | P.closed(0.0, 1.0)` → `[0,1]`
- `P.closed(0.0, 1.0) | P.closed(0, 1)` → `[0.0,1.0]`
- `P.closed(0, float('inf')) | P.closed(5, P.inf)` → `[0,+inf)`
- `P.singleton(0) | P.singleton(1)` → `[0] | [1]`
- `P.empty() == P.open(3, 3) == P.closed(5, 4)` → `True`

## Properties and indexing

- `P.empty().left, P.empty().lower, P.empty().upper, P.empty().right` → `(OPEN, +inf, -inf, OPEN)`
- `(P.open(0, 1) | P.closed(3, 4)).left, (P.open(0, 1) | P.closed(3, 4)).upper` → `(OPEN, 4)`
- `(P.closed(0, 1) | P.open(2, 3)).enclosure` → `[0,3)`
- `P.empty().enclosure` → `()`
- `(P.closed(0, 1) | P.closed(1, 2)).atomic` → `True`
- `len(P.empty()), list(P.empty())` → `(0, [])`
- `(P.closed(0, 1) | P.closed(2, 3) | P.closed(4, 5))[::2]` → `[0,1] | [4,5]`
- `(P.closed(0, 1) | P.closed(2, 3))[::-1]` → `[0,1] | [2,3]`
- `(P.closed(0, 1) | P.closed(2, 3))[-1]` → `[2,3]`
- `(P.closed(0, 1) | P.closed(2, 3))[2]` → raises `IndexError: list index out of range`
- `(P.closed(0, 1) | P.closed(2, 3))[1.0]` → raises `TypeError: list indices must be integers or slices, not float`
- `P.empty()[0]` → raises `IndexError: list index out of range`
- `bool(P.empty()), bool(P.singleton(0))` → `(False, True)`
- `P.closed(0, 1).foo` → raises `AttributeError` (empty message)
- `str(P.closed(0, 1) | P.open(2, 3)), format(P.closed(0, 1))` → `('[0,1] | (2,3)', '[0,1]')`
- `format(P.closed(0, 1), '>9')` → raises `TypeError: unsupported format string passed to Interval.__format__`
- `hash(P.closed(0, 1)) == hash(P.open(0, 1)) == hash((0, 1))` → `True`
- `hash(P.closed(0, 1) | P.closed(5, 6)) == hash((0, 6))` → `True`
- `hash(P.empty()) == hash((P.inf, -P.inf))` → `True`
- `hash(P.closed([1], [2]))` → raises `TypeError: unhashable type: 'list'`

## Operations

- `P.closed(0, 2) & P.closed(2, 3)` → `[2]`
- `P.closedopen(0, 2) & P.closed(2, 3)` → `()`
- `P.closed(0, 1) & P.closed(0.0, 1.0)` → `[0,1]`
- `P.closed(0, 2) - P.open(0, 2)` → `[0] | [2]`
- `P.open(0, 2) - P.closed(0, 2)` → `()`
- `P.closed(0, 5) - P.closed(0.0, 1.0)` → `(1.0,5]`
- `~P.singleton(0)` → `(-inf,0) | (0,+inf)`
- `~P.closed(0, P.inf)` → `(-inf,0)`
- `~P.empty()` → `(-inf,+inf)`
- `~P.open(-P.inf, P.inf)` → `()`
- `P.closed(0, 1) | 1` → raises `TypeError: unsupported operand type(s) for |: 'Interval' and 'int'`
- `1 | P.closed(0, 1)` → raises `TypeError: unsupported operand type(s) for |: 'int' and 'Interval'`
- `P.closed(0, 1).overlaps(1)` → raises `TypeError: Unsupported type <class 'int'> for 1`
- `P.closed(0, 1).adjacent(1)` → raises `TypeError: unsupported operand type(s) for &: 'Interval' and 'int'`
- `P.closed(0, 1) ^ P.closed(0, 2)` → raises `TypeError: unsupported operand type(s) for ^: 'Interval' and 'Interval'`
- `P.closed(0, 1).adjacent(P.openclosed(1, 2)), P.closed(0, 1).adjacent(P.closed(1, 2))` → `(True, False)`
- `P.closedopen(0, 1).adjacent(P.open(1, 2))` → `False`
- `P.empty().adjacent(P.closed(0, 1)), P.empty().adjacent(P.empty())` → `(True, True)`
- `(P.closed(0, 1) | P.closed(5, 6)).adjacent(P.empty())` → `False`
- `P.closed(0, 1).adjacent(~P.closed(0, 1))` → `True`
- `P.closed(1, 2).overlaps(P.closed(2, 3)), P.closed(1, 2).overlaps(P.open(2, 3))` → `(True, False)`
- `P.empty().overlaps(P.empty())` → `False`

## Containment

- `P.empty() in P.empty(), P.empty() in P.closed(0, 1), P.closed(0, 1) in P.empty()` → `(True, True, False)`
- `P.inf in P.closed(0, P.inf)` → `False`
- `2 in P.open(0, 2), 2 in P.openclosed(0, 2)` → `(False, True)`
- `P.closed(0, 1) in (P.closed(0, 1) | P.closed(2, 3)), P.closed(0, 3) in (P.closed(0, 1) | P.closed(2, 3))` → `(True, False)`
- `(P.closed(0, 1) | P.closed(2, 3)) in P.closed(0, 3)` → `True`
- `'a' in P.closed(0, 1)` → raises `TypeError: '<' not supported between instances of 'int' and 'str'`
- `(1, 2) in P.closed((1, 1), (1, 3))` → `True`
- `datetime.datetime(2020, 1, 5) in P.closed(datetime.date(2020, 1, 1), datetime.date(2020, 1, 10))` → raises `TypeError: '<' not supported between instances of 'datetime.date' and 'datetime.datetime'`

