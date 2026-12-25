# 01d — API: converters, `create_api`, `AbstractDiscreteInterval`, subclass hooks

## Converters (`portion.io`) — signatures

Behaviour, grammar and errors: 04-strings-data.md.

```
to_string(interval, conv=repr, *, disj=' | ', sep=',', left_open='(', left_closed='[',
          right_open=')', right_closed=']', pinf='+inf', ninf='-inf')            -> str
from_string(string, conv, *, bound='.+?', disj=' ?\| ?', sep=', ?', left_open='\(',
            left_closed='\[', right_open='\)', right_closed='\]', pinf='\+inf',
            ninf='-inf', klass=Interval)                                        -> klass
to_data(interval, conv=None, *, pinf=float('inf'), ninf=float('-inf'))          -> list
from_data(data, conv=None, *, pinf=float('inf'), ninf=float('-inf'), klass=Interval) -> klass
```

(The `from_string` defaults are regex sources; written as Python literals they are
`' ?\\| ?'`, `', ?'`, `'\\('`, `'\\['`, `'\\)'`, `'\\]'`, `'\\+inf'`, `'-inf'`, `'.+?'`.)
`to_string` accepts at most 2 positional arguments (`TypeError: to_string() takes from 1 to
2 positional arguments but 3 were given`); `from_string` requires `conv`
(`TypeError: from_string() missing 1 required positional argument: 'conv'`). `to_data`
and `to_string` have no `klass` parameter.

## `create_api(interval, *, interval_dict=None, name=None)` (`portion.api`)

Experimental (docs warn it may change in minor/patch releases). Returns a **new module
object** (`types.ModuleType`, `type(...) is module`) each call:

| Attribute | Value |
|---|---|
| `__name__` | `name` if given (must be a `str`: `name=5` → `TypeError: module() argument 'name' must be str, not int`; `''` allowed), else `'portion_' + interval.__name__` (e.g. `portion_IntInterval`) |
| `__doc__` | `None`; no `__file__`, no `__all__`; `__spec__` is `ModuleSpec(name=<name>, loader=None)`, `__loader__` `None`, `__package__` `''`; **not** inserted in `sys.modules` |
| `Interval` | the given class (identity) |
| `IntervalDict` | `interval_dict` if given (used as is, even if unrelated; its `_klass` is **not** changed), else a new subclass of `portion.IntervalDict` named `interval.__name__ + 'IntervalDict'` whose `_klass` is `interval`; a fresh class on every call; its `__module__` is `'abc'` and its `__qualname__` equals its name |
| `closed`, `open`, `openclosed`, `closedopen`, `singleton`, `empty`, `from_string`, `from_data` | `functools.partial(<portion function>, klass=interval)` (`.func is P.closed` etc.) |
| `iterate`, `to_string`, `to_data` | the portion functions themselves (identity) |
| `inf`, `CLOSED`, `OPEN` | the portion objects themselves |

Nothing else (`Bound`, `create_api`, `AbstractDiscreteInterval` are absent).
`dir()` minus dunders, sorted: `CLOSED, Interval, IntervalDict, OPEN, closed, closedopen,
empty, from_data, from_string, inf, iterate, open, openclosed, singleton, to_data,
to_string`. No validation of `interval`: `create_api(int)` returns a module named
`portion_int`; `create_api(5)` → `AttributeError: 'int' object has no attribute '__name__'`.
Positional `interval_dict` → `TypeError: create_api() takes 1 positional argument but 2
were given`.

## Subclassing `Interval` — the extension points

Documented: results are created through the class of `self` and most methods are meant to
be extensible. Observable rules a reimplementation must follow:

1. **Result class.** Every operation returns an instance of `type(self)` (the left operand
   for binary operators): `|`, `&`, `-`, `~`, `enclosure`, `replace`, `apply`, iteration,
   indexing, slicing. Constructors/`from_string`/`from_data` use `klass`. `IntervalDict`
   uses `self.__class__` for new dicts and `_klass` for intervals it creates.
2. **`from_atomic(cls, left, lower, upper, right)` classmethod** is the single hook through
   which atomics are *created* from loose bounds. It is called (positionally) by: the six
   constructors; `from_string`/`from_data` (once per parsed atomic); `enclosure`;
   iteration and indexing (once per atomic yielded); intersection (once per non-empty
   piece); complement (once per gap, before merging); difference (it is computed as
   `self & ~other`, so both hooks run accordingly); `replace` (several times); `apply`
   (for tuple results); `overlaps` (it iterates both operands); `to_string`/`to_data`/
   `iterate` (they iterate). Union and `__init__` do **not** call it: merged atomics are
   combined directly.
3. **`_mergeable(cls, a, b)` classmethod** decides whether two atomics merge. It is
   called while normalising (in `__init__`, hence by `|`, `~`, `apply`, `from_*`,
   slicing) between the accumulated last atomic and the next one in sort order, and by
   `adjacent`. Arguments are `portion.interval.Atomic` namedtuples
   (`Atomic(left=CLOSED, lower=0, upper=1, right=CLOSED)`, a `tuple` subclass with
   `_fields == ('left', 'lower', 'upper', 'right')`); it also works on `Interval`
   arguments (it only reads the four attributes). Default rule: 02-semantics.md §2.
   Docstring: tests whether two atomic intervals can be merged (overlap or adjacency).
4. Hooks are looked up on the class actually performing the operation, e.g.
   `IntInterval(P.closed(0,1), P.closed(2,3))` is `[0,3]` but
   `P.Interval(int_atomics...)` does not merge them.

## `AbstractDiscreteInterval` (`portion.interval`)

`class AbstractDiscreteInterval(Interval)`, experimental, meant to be subclassed. Class
attribute `_step = None`; classmethods `_incr(cls, value)` → `value + cls._step` and
`_decr(cls, value)` → `value - cls._step` (subclasses may instead define `_incr`/`_decr`
directly; the README's example assigns plain lambdas taking one argument, e.g.
`_incr = lambda v: chr(ord(v) + 1)`, and that works because they are called through the
class). Using it without `_step` → `TypeError: unsupported operand type(s) for +: 'int' and
'NoneType'` as soon as a conversion is needed (`from_atomic(C, 0, 1, C)` still works).
It overrides:

- `from_atomic(cls, left, lower, upper, right)`: an `OPEN` finite lower bound becomes
  `CLOSED` at `_incr(lower)`; an `OPEN` finite upper bound becomes `CLOSED` at
  `_decr(upper)`; infinite bounds are left open; then the base rule applies. Examples with
  `_step = 1`: `(O,0,1,O)` → `()`, `(C,0,1,O)` → `[0]`, `(O,0,2,O)` → `[1]`,
  `(O,-inf,2,O)` → `(-inf,1]`, `(O,0.5,2.5,O)` → `[1.5]`; `CharInterval` `(O,'a','z',O)`
  → `['b','y']`; `_step = timedelta(days=1)` works on dates.
- `_mergeable(cls, a, b)`: the base rule, **or** the earlier atomic `f` and the later `s`
  satisfy `f.right == CLOSED`, `s.left == CLOSED` and `_incr(f.upper) == s.lower`
  (so `[0] | [1]` → `[0,1]`, `[0,1] | [2,3]` → `[0,3]`, `[0,1] | [2.5,3]` unchanged;
  with `_step = 2`, `[0] | [2]` → `[0,2]`).

Consequences (from the README, re-observed): with `D = P.create_api(IntInterval)`,
`D.singleton(0) | D.singleton(1)` → `[0,1]`, `D.open(0, 1)` → `()`, `D.closedopen(0, 1)` →
`[0]`, `~D.closed(0,3)` → `(-inf,-1] | [4,+inf)`, `D.to_string(D.open(0,3))` → `'[1,2]'`.
A `NaturalInterval(IntInterval)` that clamps in `from_atomic` gives `N.closed(-10, 2)` →
`[0,2]`, `N.open(-10, 2)` → `[0,1]`, `~N.empty()` → `[0,+inf)`, `~N.singleton(0.5)` →
`[1.5,+inf)`. Equality ignores the class: `P.closed(0,1) == D.closed(0,1)` and
`D.closedopen(0,2) == P.closed(0,1)` are `True`; `hash` likewise.
