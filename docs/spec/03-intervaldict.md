# 03 — Semantics: `IntervalDict`

The models below were verified black-box (lab script `hyp_dict.py`): 3,000 random
sequences of assignments, deletions and batch updates, and 20,000 random `combine` calls
(with and without `missing`/`pass_interval`), comparing reprs, the identity of stored value
objects (values that compare equal but are distinct objects) and the exact sequence and
arguments of `how` calls: 0 mismatches.

## 1. Conceptual state

An `IntervalDict` is a set of entries `(key, value)` where each key is a non-empty
`Interval` (possibly non-atomic), keys are pairwise disjoint, and **no two entries have
equal values** (`==`): all extents mapped to equal values live in one entry. Exception:
values that are not equal to themselves (NaN) never merge, even when they are the same
object (`{P.closed(0,1): nan, P.closed(5,6): nan}` keeps two entries). Values may be
unhashable (lists, dicts, sets…); only `==` is used.

Entries are ordered by their key's sort key `(key.lower, key.left == OPEN)` — the
enclosure's lower bound, `CLOSED` before `OPEN` on ties (disjointness makes the order
total). `keys()`, `values()`, `items()`, iteration, `repr`, `as_dict()` and `popitem()`
follow this order. Examples: `{[0,1] | [10,11]: 'a', [5,6]: 'b'}`;
`{[0] | [1,6]: 'b', (0,1): 'a'}`; `{(-inf,0) | (1,+inf): 'all', [0,1]: 'x'}`.

A single-value key `v` means `_klass.from_atomic(CLOSED, v, v, CLOSED)`; any non-`Interval`
object is a single value (so a tuple is a point, not a pair of bounds).

## 2. Assignment `d[key] = value`

1. Convert `key`; if it is empty, do nothing.
2. Look for an existing entry whose value `== value` (the first in entry order).
3. Remove `key`'s extent from every entry; drop entries that become empty.
4. If step 2 found an entry, add `key` to its interval (union) and **keep that entry's
   value object** (the newly assigned object is discarded, even if the old entry was
   entirely overwritten in step 3). Otherwise create the entry `(key, value)`.

So `d[P.closed(0,1)] = 1; d[P.closed(5,6)] = 1.0` → `{[0,1] | [5,6]: 1}` (an `int`);
assigning `'a'` inside an `'a'` region changes nothing; assigning `'b'` there splits it:
`{[0,10]: 'a'}` then `d[P.closed(3,4)] = 'b'` → `{[0,3) | (4,10]: 'a', [3,4]: 'b'}`.

## 3. Batch insertion: constructor, `update`, `|`, `|=`

The pairs (from `.items()` of a mapping, or the iterable) are processed in order, grouped
into **runs of consecutive pairs with equal values**. A run's value object is that of its
**last** pair; when the run ends (a pair with a non-equal value arrives, or input ends),
the union of the run's keys is assigned with §2. Consequences:

- overlapping keys: the later pair wins, exactly as with sequential assignment;
- `IntervalDict([(P.closed(0,1), 1), (P.closed(1,2), 1.0), (P.closed(2,3), True)])` →
  `{[0,3]: True}` (one run, last object), whereas
  `[(k1, U0), (k2, 'b'), (k3, U2)]` with `U0 == U2` keeps `U0` (two runs; the second run
  merges into the existing entry by §2);
- merging into a pre-existing equal value keeps the pre-existing object
  (`{[0,1]: 1}.update({[5,6]: 1.0})` → `{[0,1] | [5,6]: 1}`).

`d | other` = `d.copy()` then `update(other)`; `d |= other` = `update(other)`.

## 4. Lookup

- `d[v]` (value): the value of the entry whose key contains `v`; else `KeyError(v)`.
  Bound comparisons may raise (`d['x']` on int keys → `TypeError`).
- `d[i]` (interval): new `type(d)` with entries `(key & i, value)` for each non-empty
  intersection, same value objects.
- `d.get(v, default)`: value or `default`.
- `d.get(i, default)`: `d[i]` plus the part `i - d.domain()` (if non-empty) assigned
  `default` with §2 — so a default equal to a stored value merges with it:
  `{[0,1]: 'banana'}.get(P.closed(-1,1), 'banana')` → `{[-1,1]: 'banana'}`, and with
  `default=None` the gaps map to `None`.
- `v in d`: covered. `i in d`: `i` entirely inside `d.domain()` (empty → `True`).
- `find(value)`: the key of the entry whose value `== value`, else an empty `_klass`
  interval. `find(nan)` is empty.
- `domain()`: `_klass(*keys)` (empty dict → empty interval).

## 5. Removal

- `del d[v]`: if `v` is not covered → `KeyError(v)`; else the point is cut out
  (`{[0,2): 'banana', [2,4]: 'orange'}` then `del d[2.5]` →
  `{[0,2): 'banana', [2,2.5) | (2.5,4]: 'orange'}`).
- `del d[i]`: cut `i` out of every entry; no error if nothing was covered.
- `pop(key)`: `d[key]` then `del d[key]`; with a default: `d.get(key, default)` then
  `del` (interval key: the returned dict contains the `default` for the gaps, and the
  `del` is silent). `pop(v)` without default on an uncovered value → `KeyError(v)`.
- `popitem()`: removes the entry with the **greatest** sort key and returns
  `(key, value)`.
- `setdefault(v, default)`: `d[v]` if covered, else assigns `default` to `v` and returns it.
  `setdefault(i, default)`: `result = d.get(i, default)`; then `default` is assigned to
  `i - d.domain()` (if non-empty); returns `result`.
- `clear()`: removes everything.

## 6. `combine(other, how, *, missing=..., pass_interval=False)`

Let `dom1 = self.domain()`, `dom2 = other.domain()`, `res = type(self)()`; `call(x, y, i)`
is `how(x, y, i)` if `pass_interval` else `how(x, y)`. With `missing` given (anything but
`Ellipsis`):

1. for `(k, v)` in `self[~dom2].items()`: `res[k] = v` if `missing` is unset, else
   `call(v, missing, k)`;
2. for `(k, v)` in `other[~dom1].items()`: `res[k] = v`, or `call(missing, v, k)`;
3. `rest = list(other[dom1].items())`; for `(k1, v1)` in `self[dom2].items()`: for
   `(k2, v2)` in `rest`: `i = k1 & k2`; if non-empty, `res[i] = call(v1, v2, i)`.

All assignments use §2 (equal results merge; an earlier stored equal object is kept).
`how` is therefore called once per distinct pair of values whose keys intersect, with the
whole (possibly non-atomic) intersection; parts 1 and 2 call it once per value. Order of
calls: part 1, part 2, part 3 (outer loop over `self`'s restricted entries, inner over
`other`'s restricted entries in their order). Example from the README:
`d1 = {[0,2]: 'banana'}`, `d2 = {[1,3]: 'orange'}`, `how = lambda x, y: x + '/' + y` →
`{[0,1): 'banana', [1,2]: 'banana/orange', (2,3]: 'orange'}`; with `missing='kiwi'` →
`{[0,1): 'banana/kiwi', [1,2]: 'banana/orange', (2,3]: 'kiwi/orange'}`. Joins:
`d[d1.domain()]` (left), `d[d2.domain()]` (right), `d[d1.domain() & d2.domain()]` (inner).
Issue #115's reproducer (a key whose gap is filled by another key) is handled correctly
by 2.6.4: `.get(4)` → `('middle', 'right')`.

## 7. Equality, copying, pickling

`d1 == d2` iff both are `IntervalDict` and `d1.as_dict() == d2.as_dict()` (keys compared
as intervals, values with `==`, order irrelevant; `{[0,1]: 1} == {[0,1]: 1.0}` → `True`).
`copy()` and `copy.copy()` are shallow (the same value objects); `copy.deepcopy` and
`pickle` work (slot state). A copy is a fresh structure: mutating it does not affect the
original.

## 8. Subclasses

New dicts (from `copy`, `d[i]`, `get(i)`, `pop(i)`, `|`, `combine`) are `type(self)`
instances (changelog 2.4.0). Intervals created from single values, `domain()` and
`find()` use `type(self)._klass`. A key passed in as an interval starts a new entry with
its own class; merging into an existing entry computes `existing_key | new_key`, so the
existing key's class (and its `_mergeable`) wins: in a plain `IntervalDict`, assigning
`'a'` to an `IntInterval` `[0,3]` then to an `IntInterval` `[4,5]` gives `{[0,5]: 'a'}`
(class `IntInterval`), but if the first key was a plain `Interval` the result is
`{[0,3] | [4,5]: 'a'}`. `create_api` generates a subclass with `_klass` set (01d).
