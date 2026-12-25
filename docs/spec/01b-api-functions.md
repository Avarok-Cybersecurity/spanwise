# 01b — API: constructors, infinities, `Bound`, `iterate`

## Constructors (`portion.func`)

All return a new interval built with `klass.from_atomic(...)` (or `klass()` for `empty`),
so a subclass's `from_atomic` override applies. `klass` is keyword-only and defaults to
`Interval`; a non-class value fails on attribute lookup, e.g. `klass=int` →
`AttributeError: type object 'int' has no attribute 'from_atomic'`, `klass=None` →
`AttributeError: 'NoneType' object has no attribute 'from_atomic'`.

| Function | Signature | Equivalent |
|---|---|---|
| `closed` | `(lower, upper, *, klass=Interval)` | `klass.from_atomic(CLOSED, lower, upper, CLOSED)` |
| `open` | `(lower, upper, *, klass=Interval)` | `klass.from_atomic(OPEN, lower, upper, OPEN)` |
| `openclosed` | `(lower, upper, *, klass=Interval)` | `klass.from_atomic(OPEN, lower, upper, CLOSED)` |
| `closedopen` | `(lower, upper, *, klass=Interval)` | `klass.from_atomic(CLOSED, lower, upper, OPEN)` |
| `singleton` | `(value, *, klass=Interval)` | `klass.from_atomic(CLOSED, value, value, CLOSED)` |
| `empty` | `(*, klass=Interval)` | `klass()` |

`inspect.signature` shows the default as `klass=<class 'portion.interval.Interval'>`.
Docstrings: "Create a closed interval with given bounds." (`open`: "an open interval",
`openclosed`: "a left-open interval", `closedopen`: "a right-open interval"),
"Create a singleton interval.", "Create an empty interval.", each followed by
`:param …:` lines for the bounds and `klass` and `:return: an interval.`

## Infinities (`portion.const`)

`P.inf` is the only instance of class `_PInf`; `-P.inf` is the only instance of `_NInf`
(both subclass a private `_Singleton` base, then `object`). Calling the class returns the
singleton: `type(P.inf)() is P.inf`, `type(-P.inf)() is -P.inf`. Negation swaps them and
`-(-P.inf) is P.inf`. Docstrings: "Represent positive infinity." / "Represent negative
infinity."

| Operation | `P.inf` | `-P.inf` |
|---|---|---|
| `repr` / `str` | `+inf` | `-inf` |
| `x > o`, `x >= o` | `True` for **every** `o` except `P.inf` itself (`inf > inf` is `False`, `inf >= inf` is `True`) | `False` (`-inf >= -inf` is `True`) |
| `x < o`, `x <= o` | `False` (`inf <= inf` is `True`) | `True` for every `o` except itself (`-inf < -inf` is `False`, `<=` is `True`) |
| `x == o` | `True` only for `P.inf` itself | only for `-P.inf` |
| `o < x` etc. with `o` a non-portion value | resolved by the infinity's reflected method: `1 < P.inf`, `None < P.inf`, `'a' > -P.inf`, `date(...) < P.inf` are all `True` |
| vs `float('inf')` | `P.inf == float('inf')` is `False`; `P.inf > float('inf')` is `True`; `-P.inf < float('-inf')` is `True` |
| vs NaN | `P.inf > nan` is `True`, `P.inf == nan` is `False` |
| `hash` | `hash(float('inf'))` (CPython: `314159`) | `hash(float('-inf'))` (`-314159`) |
| `bool` | `True` | `True` |
| arithmetic | not supported: `P.inf + 1` → `TypeError: unsupported operand type(s) for +: '_PInf' and 'int'` (`-`, `*` alike); `abs(P.inf)` → `TypeError: bad operand type for abs(): '_PInf'`; `+P.inf` → `TypeError: bad operand type for unary +: '_PInf'`; `float(P.inf)` → `TypeError: float() argument must be a string or a real number, not '_PInf'`; `int(P.inf)` similar |
| copy / pickle | `copy.copy`, `copy.deepcopy`, `pickle` round trip return the same singleton |

So `P.inf` and `float('inf')` are distinct dict keys (`{P.inf: 1, float('inf'): 2}` has two
entries) although their hashes coincide. `sorted([3, P.inf, -P.inf, 1])` →
`[-inf, 1, 3, +inf]`; `max(1, P.inf)` → `+inf`.

## `Bound` (`portion.const`)

`class Bound(enum.Enum)` with members `CLOSED = True` and `OPEN = False` (member values
are the booleans). `P.CLOSED is P.Bound.CLOSED`. Docstring: "Bound types, either CLOSED
for inclusive, or OPEN for exclusive."

| Operation | Result |
|---|---|
| `repr(P.CLOSED)`, `str(P.CLOSED)` | `CLOSED` (bare name; same for `OPEN`) |
| `~P.CLOSED` / `~P.OPEN` | `OPEN` / `CLOSED` |
| `bool(P.CLOSED)`, `not P.OPEN`, `if P.CLOSED:` | `ValueError: The truth value of a bound is ambiguous.` |
| `P.CLOSED == True` | `False` (ordinary Enum equality); `P.CLOSED != P.OPEN` is `True` |
| `P.CLOSED < P.OPEN` | `TypeError: '<' not supported between instances of 'Bound' and 'Bound'` |
| `P.Bound(True)` / `P.Bound(1)` / `P.Bound(False)` | `CLOSED` / `CLOSED` / `OPEN` (Enum value lookup) |
| `P.Bound('[')` | `ValueError: '[' is not a valid Bound` |
| `list(P.Bound)`, `P.Bound['OPEN']`, `.name`, `.value`, `__members__` | standard Enum behaviour; `isinstance(P.CLOSED, int)` is `False` |
| hash, pickle | hashable; pickle returns the same member |

## `iterate` (`portion.func`)

`iterate(interval, step, *, base=None, reverse=False)` → a **generator object** (its
`__name__` is `iterate`). Nothing is evaluated until the first `next()`; e.g.
`P.iterate(5, step=1)` returns a generator whose first `next()` raises
`AttributeError: 'int' object has no attribute 'empty'`. Missing `step` →
`TypeError: iterate() missing 1 required positional argument: 'step'`; a third positional
argument → `TypeError: iterate() takes 2 positional arguments but 3 were given`.

Parameters: `step` is a value added to the current value (`value + step`, i.e. the
current value is the **left** operand — fixed in 2.6.4) or a callable returning the next
value from the current one. `base` (default `None` = identity) maps the starting bound to
the first candidate value; the docs ask for it to be side-effect-free. `reverse=True`
walks atomics from last to first and starts each from its upper bound; the step is still
*added*, so a negative step (or a decreasing callable) is needed, as with `range`.
`reverse` is only tested for truthiness (`reverse=None` acts as `False`).

Exact algorithm (verified black-box; see 02-semantics.md §8 for edge cases):

1. If `interval.empty`: yield nothing (and never call `base`).
2. Call `base` once on `interval.lower` (`interval.upper` if `reverse`). If the result is
   `-inf` (forward) / `+inf` (reverse) raise `ValueError: Cannot start iteration with
   infinity.` This check happens at the first `next()`.
3. For each atomic `i` (ascending; descending if `reverse`) compute
   `value = base(i.lower)` (`base(i.upper)` if `reverse`). All of these `base` calls happen
   at the first `next()`, before anything is yielded (observed sequence for
   `[0,1] | [3,4]`: `base(0), base(0), base(3)`).
4. Forward, per atomic: while `value` is left of `i` (`value < i.lower`, or
   `value == i.lower` with `i.left == OPEN`) advance it. Then, while `value` is not right
   of `i` (`value < i.upper`, or `value == i.upper` with `i.right == CLOSED`): yield it and
   advance. Reverse mirrors this (skip while right of `i`, yield while not left of `i`).
   Only the "skip" side and the "stop" side are checked: with a step of the wrong sign the
   generator runs forever (`iterate(P.closed(0,3), step=-1)` yields `0, -1, -2, …`;
   `iterate(P.closed(0,3), step=1, reverse=True)` yields `3, 4, 5, …`).
5. Advancing is `step(value)` if `callable(step)` else `value + step`.

Examples: `list(P.iterate(P.closed(0, 3), step=2))` → `[0, 2]`;
`P.open(0, 3), step=2` → `[2]`; `P.closed(0.3, 4.9), step=1, base=int` → `[1, 2, 3, 4]`;
`P.closed(0, 2) | P.closed(4, 6), step=3` → `[0, 4]`, with `base=lambda x: 0` → `[0, 6]`;
`P.closed(0, 3), step=-1, reverse=True` → `[3, 2, 1, 0]`;
`P.openclosed(-P.inf, 2), step=1, base=lambda x: max(0, x)` → `[0, 1, 2]`;
`P.closed(0, 1), step=0.1` → `[0, 0.1, 0.2, 0.30000000000000004, …, 0.9999999999999999]`;
`P.closedopen(0, P.inf), step=1` is infinite (`islice` it);
`P.openclosed(-P.inf, 3), step=1` → `ValueError: Cannot start iteration with infinity.`;
`step=None` → `TypeError: unsupported operand type(s) for +: 'int' and 'NoneType'`.
