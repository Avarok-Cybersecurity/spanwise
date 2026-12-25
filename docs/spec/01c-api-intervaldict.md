# 01c — API: `IntervalDict`

`class IntervalDict(mapping_or_iterable=None)` — `portion.dict.IntervalDict`, a subclass of
`collections.abc.MutableMapping` (MRO: `IntervalDict, MutableMapping, Mapping, Collection,
Sized, Iterable, Container, object`). `__slots__ == ('_storage',)`; `__hash__ is None`
(`hash(d)` → `TypeError: unhashable type: 'IntervalDict'`). Class attribute `_klass`
(default `Interval`) is the interval class used to build keys from single values and to
build `domain()`/`find()` results (documented extension point, changelog 2.4.0).
Semantics of every operation: 03-intervaldict.md. Below, "key" is a single value or an
`Interval`; a single value `v` stands for `_klass.from_atomic(CLOSED, v, v, CLOSED)`.

Docstring summary (paraphrased): a dict-like structure mapping intervals to data; interval
keys behave as range queries returning a new `IntervalDict`; single-value keys behave like
a built-in dict and raise `KeyError` when absent; performance depends mainly on the number
of distinct *values*.

## Construction

| Call | Result |
|---|---|
| `IntervalDict()` / `IntervalDict(None)` | empty |
| `IntervalDict(mapping)` | any object with `.items()` (an `IntervalDict`, a `dict`); keys may be values or intervals |
| `IntervalDict(iterable)` | iterable of `(key, value)` pairs, applied in order: later pairs win over overlapping earlier ones |
| `IntervalDict(5)` | `TypeError: 'int' object is not iterable` |
| `IntervalDict([1, 2])` | `TypeError: cannot unpack non-iterable int object` |
| `IntervalDict([(k,)])` | `ValueError: not enough values to unpack (expected 2, got 1)` |
| `IntervalDict(a=1)` | `TypeError: IntervalDict.__init__() got an unexpected keyword argument 'a'` |

## Mapping protocol

| Member | Signature | Behaviour |
|---|---|---|
| `__getitem__` | `(key)` | value key → the value, else `KeyError(key)` (e.g. `KeyError: 5`); interval key → new `IntervalDict` restricted to the key (possibly empty, never raises for coverage) |
| `__setitem__` | `(key, value)` | assigns over the key's whole extent, overwriting overlaps; an empty interval key does nothing |
| `__delitem__` | `(key)` | value key not covered → `KeyError(key)`; interval key → removes the covered parts, silently does nothing if nothing is covered (empty key included) |
| `__contains__` | `(key)` | value: covered? interval: entirely covered by the domain (empty interval → `True`) |
| `__iter__` | `()` | iterator over the keys in sorted order (an `itertools.chain` object in portion; only iteration is contractual) |
| `__len__` | `()` | number of stored **distinct values** (= number of keys, one non-atomic key per value) |
| `__eq__` | `(other)` | `IntervalDict` other: equal iff `as_dict()` results are equal; anything else → `NotImplemented` (so `d == {...}` and `d == d.as_dict()` are `False`) |
| `__repr__` / `str` | `()` | `{` + `', '.join(f'{k!r}: {v!r}')` in key order + `}`; empty → `{}`; e.g. `{[0,2): 'banana', [2,4]: 'orange'}`, `{[0,1] \| [3,4]: 'x', [1.5,2]: 'y'}` |
| `__or__` | `(other)` | `d.copy()` then `.update(other)` → new dict of `type(d)`; `other` may be any mapping or pair iterable (`d \| 5` → `TypeError: 'int' object is not iterable`) |
| `__ior__` | `(other)` | `update(other)`, returns self |
| `__ror__` | — | not defined: `{...} \| d` → `TypeError: unsupported operand type(s) for \|: 'dict' and 'IntervalDict'` |
| `__reversed__` | — | set to `None`: `reversed(d)` → `TypeError: 'IntervalDict' object is not reversible` |

## Methods

| Method | Signature | Returns |
|---|---|---|
| `get` | `(key, default=None)` | value key → value or `default`; interval key → new `IntervalDict` restricted to the key **with uncovered parts of the key filled with `default`** (`d.get(P.closed(-2, 1), 'peach')` → `{[-2,0): 'peach', [0,1]: 'banana'}`; with default `None` the gaps map to `None`) |
| `find` | `(value)` | `Interval` (of `_klass`) where the stored value `== value`; empty interval if none |
| `domain` | `()` | `Interval` (of `_klass`): union of all keys; empty for an empty dict |
| `keys` | `()` | sorted keys view (see below) |
| `values` | `()` | values view, in key order |
| `items` | `()` | `(key, value)` view, in key order |
| `pop` | `(key, default=...)` | `self[key]` (or `self.get(key, default)` when `default` given — `None` allowed), then `del self[key]`; value key absent and no default → `KeyError(key)`; interval key absent → returns `{}` (or `{key: default}`) |
| `popitem` | `()` | removes and returns the **last** `(key, value)` in key order; empty → `KeyError: 'popitem(): dictionary is empty'` |
| `setdefault` | `(key, default=None)` | value key: existing value, or sets `default` and returns it; interval key: returns `self.get(key, default)` and assigns `default` to every uncovered part of the key |
| `update` | `(mapping_or_iterable)` | `None`; mapping (`.items()`) or pair iterable; overlapping pairs: last wins; argument required (`TypeError: IntervalDict.update() missing 1 required positional argument: 'mapping_or_iterable'`), no keywords |
| `clear` | `()` | `None`, empties the dict |
| `copy` | `()` | shallow copy of `type(self)` (values shared) |
| `as_dict` | `(atomic=False)` | plain `dict`; keys are the (possibly non-atomic) keys, or one entry per atomic piece when `atomic=True`; insertion order = key order |
| `combine` | `(other, how, *, missing=..., pass_interval=False)` | new `IntervalDict` (`type(self)`), outer join (03-intervaldict.md §6); `how` required; `other` must be an `IntervalDict` (a dict → `AttributeError: 'dict' object has no attribute 'domain'`) |

`pop`'s and `combine`'s defaults are the `Ellipsis` object (`inspect.signature` shows
`default=Ellipsis`, `missing=Ellipsis`): passing `...` explicitly is the same as omitting
it. `combine(other)` → `TypeError: IntervalDict.combine() missing 1 required positional
argument: 'how'`.

Inherited MutableMapping mixins not overridden by portion behave per the ABC on top of the
methods above (`__ne__`, `!=`).

## Views

`keys()`, `values()`, `items()` return **sortedcontainers** views — class names
`SortedKeysView`, `SortedValuesView`, `SortedItemsView` — over an internal `SortedDict`
whose sort key orders intervals by `(lower, OPEN after CLOSED)`. They are live (reflect
later mutations), support `len`, `in`, iteration, **indexing and slicing**
(`d.keys()[0]`, `d.values()[-1]`, `d.keys()[0:1]` → a list), and set operations on keys
(`d.keys() & {...}` → a `sortedcontainers.SortedSet`). `d.keys() == [...]` is `False`
(views are not lists). Their repr exposes internals (it embeds a function address) and
is not contractual. A drop-in should either return the same sortedcontainers views
(sortedcontainers is Apache-2.0) or equivalent views supporting at least iteration, `len`,
`in`, integer indexing and slicing.
