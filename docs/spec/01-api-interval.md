# 01 — API: `Interval`

`class Interval(*intervals)` — `portion.interval.Interval`, a plain class (`__mro__` is
`(Interval, object)`), **not** a tuple/sequence ABC. Instances are immutable in practice
(see "Mutation" below). `__slots__ == ('_intervals',)`: no `__dict__`, no `__weakref__`.

## Construction

| Call | Result |
|---|---|
| `Interval()` | a new empty interval (a fresh object each time; `P.empty() is P.empty()` is `False`) |
| `Interval(*intervals)` | union of the given `Interval` instances (any subclass accepted), normalised (02-semantics.md). The result's class is the class called, e.g. `Weird(P.closed(0,1))` is a `Weird`; `P.Interval(weird)` is an `Interval`. Merging decisions use the **called class's** `_mergeable` |
| `Interval(1)`, `Interval([i])`, `Interval(None)`, `Interval(i, 5)` | `TypeError: Parameters must be Interval instances` |
| `Interval(a=1)` | `TypeError: Interval.__init__() got an unexpected keyword argument 'a'` |

Docstring of `__init__`: one line saying it creates a disjunction of zero, one or more
intervals, plus a `:param intervals:` line.

### `Interval.from_atomic(left, lower, upper, right)` — classmethod

Signature `(left, lower, upper, right)` (all positional-or-keyword, no defaults). Returns
an instance of `cls` holding at most one atomic interval:

1. If `lower == -inf` (the portion infinity, compared with `==`) then `left` becomes `OPEN`;
   if `upper == inf` then `right` becomes `OPEN`.
2. The atomic is **non-empty** iff `lower < upper`, or `lower == upper` and both `left`
   and `right` equal `CLOSED` (any other object counts as not closed). Otherwise `cls()`
   (empty) is returned. Consequently `from_atomic(C, inf, inf, C)`,
   `from_atomic(C, -inf, -inf, C)` and `from_atomic(C, inf, -inf, C)` are empty (step 1
   opened them first), and any atomic with a NaN bound is empty (`nan < x` and `nan == x`
   are both false): `P.closed(float('nan'), 1)`, `P.singleton(float('nan'))` print `()`.
3. `left`/`right` are **stored as given** (no validation, no coercion to `Bound`):
   `from_atomic(True, 0, 1, 'y').left` is `True`. The repr prints `[`/`]` only for
   `CLOSED`, and `(`/`)` for anything else; `to_data` on such an interval raises
   `AttributeError: 'bool' object has no attribute 'value'`.
4. Equal-but-distinct bound objects are kept as passed: `P.closed(1, 1.0)` is `[1]`,
   `P.closed(1.0, 1)` is `[1.0]`.

Incomparable bounds raise whatever Python raises when comparing them:
`P.closed(1, 'a')` → `TypeError` (`'<' not supported between instances of 'int' and 'str'`
in portion — operand order not contractual).

## Read-only properties

All are `property` objects (assignment raises `AttributeError: property 'lower' of
'Interval' object has no setter`).

| Property | Value |
|---|---|
| `left` | boundary of the first atomic (`CLOSED`/`OPEN`); `OPEN` for empty |
| `lower` | lower bound of the first atomic; `P.inf` for empty |
| `upper` | upper bound of the last atomic; `-P.inf` for empty |
| `right` | boundary of the last atomic; `OPEN` for empty |
| `empty` | `True` iff no atomic |
| `atomic` | `True` iff at most one atomic (empty is atomic) |
| `enclosure` | `cls.from_atomic(left, lower, upper, right)` — the smallest atomic interval containing self; empty → empty |

`__match_args__ == ('left', 'lower', 'upper', 'right')` (class attribute), so
`case P.Interval(P.CLOSED, lo, hi, P.CLOSED):` matches a closed (enclosure) shape.

`_intervals` (private, but observable through `dir()`): a `list` of `Atomic` namedtuples
`Atomic(left=..., lower=..., upper=..., right=...)` in sorted order. Not used by portion's
test suite; providing it read-only helps code that pokes at it.

## Set operations

| Method / operator | Signature | Result |
|---|---|---|
| `union(other)` / `self \| other` | `(self, other)` | union, class of `self` |
| `intersection(other)` / `self & other` | `(self, other)` | intersection, class of `self` |
| `difference(other)` / `self - other` | `(self, other)` | `self & ~other`, class of `self` |
| `complement()` / `~self` | `(self)` | complement w.r.t. `(-inf,+inf)`, class of `self` |
| `contains(item)` / `item in self` | `(self, item)` | bool; `item` may be an `Interval` or any value |
| `overlaps(other)` | `(self, other)` | `not (self & other).empty` |
| `adjacent(other)` | `(self, other)` | `(self & other).empty and (self \| other).atomic` |

The named methods are thin aliases of the operators (same results, same errors).
Non-`Interval` operands: `__or__`, `__and__`, `__sub__` return `NotImplemented`, so
`P.closed(0,1) | 1` → `TypeError: unsupported operand type(s) for |: 'Interval' and 'int'`
(likewise `&`, `-`, and `1 | P.closed(0,1)` → `... for |: 'int' and 'Interval'`);
`union(1)`/`intersection(1)`/`difference(1)` give the operator messages;
`adjacent(1)` → `TypeError: unsupported operand type(s) for &: 'Interval' and 'int'`;
`overlaps(1)` → `TypeError: Unsupported type <class 'int'> for 1` (format:
`Unsupported type {type(other)!r} for {other!r}`); `complement(x)` →
`TypeError: Interval.complement() takes 1 positional argument but 2 were given`.
There are **no** reflected (`__ror__`, `__rand__`, `__rsub__`) or in-place dunders:
`a |= b` rebinds `a` to a new object; with a subclass on the right only, the **left**
operand's class wins (`P.closed(2,3) | sub` is an `Interval`). `^`, `+` are unsupported.

## Transformations

`replace(self, left=None, lower=None, upper=None, right=None, *, ignore_inf=True)` →
new interval of `type(self)`. Each argument may be `None` (keep the enclosure's value), a
value, or a callable receiving the enclosure's current value. With `ignore_inf=True` a
callable is **not** called when the current value is `inf`/`-inf` (the value is kept);
with `ignore_inf=False` it is. Algorithm and the non-atomic case: 02-semantics.md §6.
Six positional args → `TypeError: Interval.replace() takes from 1 to 5 positional
arguments but 6 were given`; unknown keywords → `... got an unexpected keyword argument 'foo'`.

`apply(self, func)` → `type(self)(*results)` where `func` is called on each atomic (as an
instance of `type(self)`) in order. Each result must be an `Interval` (any class, possibly
empty or non-atomic) or a `tuple`, which is unpacked into `type(self).from_atomic(*t)`.
Anything else → `TypeError: Unsupported return type {type(r)!r} for {r!r}` (e.g.
`Unsupported return type <class 'list'> for [CLOSED, 1, 2, CLOSED]`). A tuple of the wrong
length surfaces `from_atomic`'s signature error, e.g. `TypeError: Interval.from_atomic()
missing 2 required positional arguments: 'upper' and 'right'`. On an empty interval `func`
is never called and the result is empty.

## Sequence-like dunders

| Dunder | Behaviour |
|---|---|
| `__len__` | number of atomics (`len(P.empty()) == 0`) |
| `__iter__` | a **generator** yielding each atomic as `type(self).from_atomic(...)`, ascending |
| `__getitem__(int)` | the atomic at that index as `type(self).from_atomic(...)`; negative indices work; `True` acts as `1`; out of range → `IndexError: list index out of range`; non-integer → `TypeError: list indices must be integers or slices, not str` (`float` etc.) |
| `__getitem__(slice)` | `type(self)(*selected atomics)` — an interval, never a list; `x[::-1]` equals `x` (re-sorted); `x[0:0]` is empty |
| `__reversed__` | not defined; `reversed(x)` works through `__len__`/`__getitem__` |
| `__contains__` | see `contains` |
| `__bool__` | not defined; truthiness is `len(x) > 0` (empty is falsy) |

## Comparison, equality, hashing (details in 02b)

- `==`: equal iff same number of atomics and each atomic's `(left, lower, upper, right)`
  compare equal with `==`. Non-`Interval` other → `__eq__` returns `NotImplemented`
  (so `P.closed(0,1) == 1` is `False`, `!= 1` is `True`). Bound types are not ordered here:
  `P.closed(0,1) == P.closed('a','b')` is `False`, no error.
- `<`, `<=`, `>`, `>=` between intervals: the "entirely left/right of" family; with a
  non-interval value they still work but emit `DeprecationWarning('Comparing an interval
  and a value is deprecated. Convert value to singleton first.')` (once per comparison).
- `__hash__` = `hash((self.lower, self.upper))`: `hash(P.closed(0,1)) == hash((0, 1)) ==
  hash(P.open(0,1))`; `hash(P.empty()) == hash((P.inf, -P.inf))`; unhashable bounds →
  `TypeError: unhashable type: 'list'`.

## Text

`__repr__` (also `str()`, and `format(x, '')`): atomics joined by `' | '`; each atomic is
`[`/`(` + `repr(lower)` + `,` + `repr(upper)` + `]`/`)` with no spaces; a singleton is
`[` + `repr(v)` + `]`; infinities print `-inf` / `+inf`; the empty interval prints `()`.
Examples: `[0,1] | (2,3)`, `['a','b']`, `[datetime.date(2020, 1, 1),datetime.date(2020, 2, 1)]`,
`(-inf,0] | [1,+inf)`, `[1] | [3,4]`. Float infinities are ordinary values:
`P.closed(float('-inf'), float('inf'))` is `[-inf,inf]`. Any non-empty format spec →
`TypeError: unsupported format string passed to Interval.__format__`.

## Attribute access, copying, pickling

- A missing attribute raises `AttributeError` with an **empty message** (`str(e) == ''`)
  for every name, dunders included (portion defines `__getattr__`; changelog 2.1.5 ties
  this to pandas pretty-printing). `getattr(x, 'foo', d)` returns `d`.
- Setting an attribute: `AttributeError: 'Interval' object has no attribute 'foo' and no
  __dict__ for setting new attributes`. `weakref.ref(x)` → `TypeError: cannot create weak
  reference to 'Interval' object`.
- `copy.copy`/`copy.deepcopy` return a new, equal object; `pickle` round-trips (the
  default slot-state protocol; the pickle references `portion.interval.Interval` and
  `portion.interval.Atomic`). Cross-library pickle compatibility is not required.
- Mutation: calling `x.__init__(other)` again replaces `x`'s contents (portion does not
  guard against it). No public mutator exists.
