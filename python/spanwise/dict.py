"""IntervalDict: a mutable mapping from intervals to values."""

from collections.abc import MutableMapping

from ._spanwise import SlotStore
from ._views import SortedItemsView, SortedKeysView, SortedValuesView
from .const import Bound
from .interval import Interval

__all__ = ["IntervalDict"]

_MISSING = object()


def _rebuild(cls, items):
    """Rebuild a pickled IntervalDict from its (key, value) entries."""
    new = cls.__new__(cls)
    new._storage = SlotStore.from_entries(items)
    return new


class IntervalDict(MutableMapping):
    """
    An IntervalDict is a dict-like data structure that maps from intervals to data, where
    keys can be single values or Interval instances.

    When keys are Interval instances, its behaviour merely corresponds to range queries and
    it returns IntervalDict instances corresponding to the subset of values covered by the
    given interval. If no matching value is found, an empty IntervalDict is returned. When
    keys are "single values", its behaviour corresponds to the one of Python's built-in
    dict. When no matching value is found, a KeyError is raised.

    Its performance mainly depends on the number of distinct values that are stored.
    """

    __slots__ = ("_storage",)
    __reversed__ = None
    __hash__ = None

    _klass = Interval

    def __init__(self, mapping_or_iterable=None):
        """
        Return a new IntervalDict.

        :param mapping_or_iterable: optional mapping or iterable of (key, value) pairs.
        """
        self._storage = SlotStore()
        if mapping_or_iterable is not None:
            self.update(mapping_or_iterable)

    def _as_interval(self, key):
        if isinstance(key, Interval):
            return key
        return self._klass.from_atomic(Bound.CLOSED, key, key, Bound.CLOSED)

    def _new(self, storage):
        new = self.__class__()
        new._storage = storage
        return new

    def clear(self):
        """Remove all items from the IntervalDict."""
        self._storage.clear()

    def copy(self):
        """Return a shallow copy."""
        return self._new(self._storage.copy())

    def get(self, key, default=None):
        """
        Return the values associated to given key.

        For a single value, return its value or default. For an interval, return an
        IntervalDict restricted to it, with uncovered parts mapped to default.
        """
        if isinstance(key, Interval):
            result = self[key]
            missing = self._storage.uncovered(key, self._klass)
            if not missing.empty:
                result[missing] = default
            return result
        return self._storage.lookup(key, default)

    def find(self, value):
        """Return an interval where every value equals the given one (empty if none)."""
        return self._klass(*self._storage.find(value))

    def items(self):
        """Return a sorted view of the (key, value) pairs."""
        return SortedItemsView(self)

    def keys(self):
        """Return a sorted view of the keys."""
        return SortedKeysView(self)

    def values(self):
        """Return a view of the values, in key order."""
        return SortedValuesView(self)

    def domain(self):
        """Return an Interval corresponding to the domain of this IntervalDict."""
        return self._storage.domain(self._klass)

    def pop(self, key, default=...):
        """
        Remove key and return the corresponding value (an IntervalDict for an interval).
        Without default, a missing single value raises KeyError.
        """
        if default is ...:
            value = self[key]
            del self[key]
            return value
        value = self.get(key, default)
        if isinstance(key, Interval) or self._storage.covers(key):
            del self[key]
        return value

    def popitem(self):
        """Remove and return the last (key, value) pair in key order."""
        pair = self._storage.popitem()
        if pair is None:
            raise KeyError("popitem(): dictionary is empty")
        return pair

    def setdefault(self, key, default=None):
        """
        For a single value, return its value or set it to default. For an interval, return
        the restriction (gaps filled with default) and assign default to the gaps.
        """
        if isinstance(key, Interval):
            result = self.get(key, default)
            missing = self._storage.uncovered(key, self._klass)
            if not missing.empty:
                self._storage.assign(missing, default)
            return result
        value = self._storage.lookup(key, _MISSING)
        if value is _MISSING:
            self[key] = default
            return default
        return value

    def update(self, mapping_or_iterable):
        """Update with a mapping or an iterable of (key, value) pairs; later pairs win."""
        if hasattr(mapping_or_iterable, "items"):
            pairs = mapping_or_iterable.items()
        else:
            pairs = mapping_or_iterable
        run_keys, run_value = [], _MISSING
        for key, value in pairs:
            key = self._as_interval(key)
            if run_keys and run_value == value:
                run_keys.append(key)
                run_value = value
                continue
            if run_keys:
                self._assign_run(run_keys, run_value)
            run_keys, run_value = [key], value
        if run_keys:
            self._assign_run(run_keys, run_value)

    def _assign_run(self, keys, value):
        key = keys[0] if len(keys) == 1 else type(keys[0])(*keys)
        self._storage.assign(key, value)

    def combine(self, other, how, *, missing=..., pass_interval=False):
        """
        Return a new IntervalDict combining the values of both dicts (outer join): `how` is
        called with both values (and the interval if pass_interval) where keys intersect.
        """
        def call(x, y, i):
            return how(x, y, i) if pass_interval else how(x, y)

        dom1, dom2 = self.domain(), other.domain()
        new = self.__class__()
        for key, value in self[~dom2].items():
            new[key] = value if missing is ... else call(value, missing, key)
        for key, value in other[~dom1].items():
            new[key] = value if missing is ... else call(missing, value, key)
        rest = other[dom1]
        for k1, v1 in list(self[dom2].items()):
            for k2, v2 in rest._storage.window_items(k1):
                i = k1 & k2
                if not i.empty:
                    new[i] = call(v1, v2, i)
        return new

    def as_dict(self, atomic=False):
        """Return the content as a plain dict (one entry per atomic interval if atomic)."""
        if atomic:
            return {atom: value for key, value in self._storage.items() for atom in key}
        return dict(self._storage.items())

    def __getitem__(self, key):
        if isinstance(key, Interval):
            return self._new(SlotStore.from_entries(self._storage.restrict(key)))
        value = self._storage.lookup(key, _MISSING)
        if value is _MISSING:
            raise KeyError(key)
        return value

    def __setitem__(self, key, value):
        self._storage.assign(self._as_interval(key), value)

    def __delitem__(self, key):
        if isinstance(key, Interval):
            self._storage.remove(key)
            return
        if not self._storage.covers(key):
            raise KeyError(key)
        self._storage.remove(self._as_interval(key))

    def __or__(self, other):
        new = self.copy()
        new.update(other)
        return new

    def __ior__(self, other):
        self.update(other)
        return self

    def __iter__(self):
        return iter([key for key, _ in self._storage.items()])

    def __len__(self):
        return len(self._storage)

    def __contains__(self, key):
        if isinstance(key, Interval):
            return self._storage.covers_interval(key, self._klass)
        return self._storage.covers(key)

    def __repr__(self):
        return "{{{}}}".format(
            ", ".join("{!r}: {!r}".format(k, v) for k, v in self._storage.items())
        )

    def __eq__(self, other):
        if isinstance(other, IntervalDict):
            return self.as_dict() == other.as_dict()
        return NotImplemented

    def __reduce__(self):
        return (_rebuild, (type(self), list(self._storage.items())))
