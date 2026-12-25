# 05b — Edge cases (part 2)

Same conventions as 05-edge-cases.md. `IntInterval` is
`class IntInterval(P.AbstractDiscreteInterval): _step = 1` and `D = P.create_api(IntInterval)`.
Note `P.Interval.from_atomic(True, 0, 1, True)` (part 1) prints `(0,1)`: boundaries are
compared with `== CLOSED`, which `True` is not, so non-`Bound` boundaries print as open.

## Comparisons

- `P.closed(0, 1) < P.closed(1, 2), P.closedopen(0, 1) < P.closed(1, 2), P.closed(0, 1) < P.open(1, 2)` → `(False, True, True)`
- `P.closed(0, 2) <= P.closed(1, 3), P.closed(0, 3) <= P.closed(1, 2), P.closed(1, 2) <= P.closed(0, 3)` → `(True, False, True)`
- `P.closed(0, 4) > P.closed(1, 2), P.closed(0, 4) >= P.closed(1, 2), P.closed(1, 2) >= P.closed(0, 4)` → `(False, False, True)`
- `P.empty() < P.closed(0, 1), P.empty() <= P.empty(), P.closed(0, 1) >= P.empty()` → `(False, False, False)`
- `P.closed(0, 1) < 2` → `True` (+ `DeprecationWarning`)
- `P.closed(0, 1) <= 1` → `True` (+ `DeprecationWarning`)
- `P.closedopen(0, 1) < 1` → `True` (+ `DeprecationWarning`)
- `P.openclosed(1, 2) > 1` → `True` (+ `DeprecationWarning`)
- `2 > P.closed(0, 1)` → `True` (+ `DeprecationWarning`)
- `P.inf > P.closed(0, 1)` → `True`
- `P.closed(0, 1) < P.inf` → `True` (+ `DeprecationWarning`)
- `P.empty() < 1` → `False` (+ `DeprecationWarning`)
- `P.closed(0, 1) < 'a'` → raises `TypeError: '<' not supported between instances of 'int' and 'str'` (+ `DeprecationWarning`)
- `P.closed(0, 1) == P.closed('a', 'b')` → `False`
- `P.closed(0, 1) == P.closed(0.0, 1.0)` → `True`
- `P.closed(0, 1) == 1, P.closed(0, 1) != 1` → `(False, True)`
- `sorted([P.closed(0, 5), P.closed(1, 2)])` → `[[0,5], [1,2]]`
- `D.closedopen(0, 2) == P.closed(0, 1)` → `True`

## Infinities and Bound

- `P.inf == float('inf'), P.inf > float('inf'), -P.inf < float('-inf')` → `(False, True, True)`
- `P.inf > None, -P.inf < 'a', None < P.inf` → `(True, True, True)`
- `P.inf >= P.inf, P.inf > P.inf, -P.inf <= -P.inf` → `(True, False, True)`
- `hash(P.inf), hash(-P.inf)` → `(314159, -314159)`
- `P.inf + 1` → raises `TypeError: unsupported operand type(s) for +: '_PInf' and 'int'`
- `-(-P.inf) is P.inf, type(P.inf)() is P.inf` → `(True, True)`
- `{P.inf: 1, float('inf'): 2}` → `{+inf: 1, inf: 2}`
- `bool(P.CLOSED)` → raises `ValueError: The truth value of a bound is ambiguous.`
- `~P.CLOSED, repr(P.OPEN), P.CLOSED.value` → `(OPEN, 'OPEN', True)`
- `type(P.CLOSED)(1), type(P.CLOSED)(0)` → `(CLOSED, OPEN)`
- `type(P.CLOSED)('[')` → raises `ValueError: '[' is not a valid Bound`
- `P.CLOSED < P.OPEN` → raises `TypeError: '<' not supported between instances of 'Bound' and 'Bound'`

## replace / apply

- `P.closed(0, 1).replace(lower=5)` → `()`
- `P.closed(0, 1).replace(lower=-P.inf, left=P.CLOSED)` → `(-inf,1]`
- `P.closedopen(0, P.inf).replace(upper=lambda v: 10)` → `[0,+inf)`
- `P.closedopen(0, P.inf).replace(upper=lambda v: 10, ignore_inf=False)` → `[0,10)`
- `P.empty().replace(lower=1, upper=2)` → `(1,2)`
- `P.empty().replace(P.CLOSED, 1, 2, P.CLOSED)` → `[1,2]`
- `(P.closed(0, 1) | P.closed(5, 10)).replace(lower=3, upper=4)` → `[3,4]`
- `(P.closed(0, 1) | P.closed(5, 10)).replace(lower=20)` → `()`
- `(P.closed(0, 1) | P.closed(5, 10)).replace(left=P.OPEN)` → `(0,1] | [5,10]`
- `P.closed(0, 1).replace(left=True).left` → `True`
- `P.closed(0, 1).apply(lambda x: 5)` → raises `TypeError: Unsupported return type <class 'int'> for 5`
- `P.closed(0, 1).apply(lambda x: (1, 2))` → raises `TypeError: Interval.from_atomic() missing 2 required positional arguments: 'upper' and 'right'`
- `P.closed(0, 1).apply(lambda x: [P.CLOSED, 1, 2, P.CLOSED])` → raises `TypeError: Unsupported return type <class 'list'> for [CLOSED, 1, 2, CLOSED]`
- `P.empty().apply(lambda x: P.closed(0, 1))` → `()`
- `(P.closed(0, 1) | P.closed(3, 4)).apply(lambda x: P.closed(0, 5))` → `[0,5]`

## iterate

- `list(P.iterate(P.closed(0, 3), step=1, base=lambda x: 3))` → `[3]`
- `list(P.iterate(P.closedopen(0, 3), step=1, base=lambda x: 3))` → `[]`
- `list(P.iterate(P.closed(0, 10), step=3, base=lambda x: -4))` → `[2, 5, 8]`
- `list(P.iterate(P.closed(0, 10), step=3, base=lambda x: 20))` → `[]`
- `list(P.iterate(P.closed(0, 3), step=1, base=lambda x: P.inf))` → `[]`
- `list(P.iterate(P.closed(0, 3), step=1, base=lambda x: -P.inf))` → raises `ValueError: Cannot start iteration with infinity.`
- `list(P.iterate(P.closed(0, 3), step=-1, base=lambda x: -P.inf, reverse=True))` → `[]`
- `list(P.iterate(P.closed(0, 1) | P.closed(3, 4), step=1, base=lambda x: -P.inf if x == 3 else x))` → raises `TypeError: unsupported operand type(s) for +: '_NInf' and 'int'`
- `list(islice(P.iterate(P.closed(0, 3), step=1, reverse=True), 5))` → `[3, 4, 5, 6, 7]`
- `list(islice(P.iterate(P.closed(0, 3), step=0), 3))` → `[0, 0, 0]`
- `list(P.iterate(P.closed(0, 2) | P.closed(5, 7), step=-2, reverse=True, base=lambda x: 10))` → `[6, 2, 0]`
- `list(P.iterate(P.closed(0, 3), step=1.5))` → `[0, 1.5, 3.0]`
- `list(P.iterate(P.empty(), step=1, base=lambda x: 1 / 0))` → `[]`
- `list(P.iterate(P.closed('a', 'c'), step=lambda c: chr(ord(c) + 1)))` → `['a', 'b', 'c']`

## Discrete (`D = P.create_api(IntInterval)`, `_step = 1`)

- `D.open(0, 1), D.closedopen(0, 1), D.open(1, 3).left, D.open(1, 3).lower` → `((), [0], CLOSED, 2)`
- `~D.closed(0, 3)` → `(-inf,-1] | [4,+inf)`
- `D.closed(0, 10) - D.closed(3, 4)` → `[0,2] | [5,10]`
- `D.closed(0, 1).adjacent(D.closed(2, 3))` → `True`
- `IntInterval.from_atomic(P.OPEN, 0.5, 2.5, P.OPEN)` → `[1.5]`
- `P.closed(2, 3) | D.closed(0, 1)` → `[0,1] | [2,3]`
- `D.closed(0, 1) | P.closed(2, 3)` → `[0,3]`
- `D.IntervalDict({D.closed(0, 1): 'a', D.closed(2, 3): 'a'})` → `{[0,3]: 'a'}`
- `P.AbstractDiscreteInterval.from_atomic(P.OPEN, 0, 1, P.OPEN)` → raises `TypeError: unsupported operand type(s) for +: 'int' and 'NoneType'`
- `P.create_api(5)` → raises `AttributeError: 'int' object has no attribute '__name__'`

