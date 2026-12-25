"""Live, indexable views over an IntervalDict's keys, values and items (key order)."""

from collections.abc import ItemsView, KeysView, ValuesView

__all__ = ["SortedKeysView", "SortedValuesView", "SortedItemsView"]


class SortedKeysView(KeysView):
    """Keys in sorted order; supports len, in (exact key), iteration, indexing, slicing."""

    __slots__ = ()

    def __iter__(self):
        return (k for k, _ in self._mapping._storage.items())

    def __reversed__(self):
        return (k for k, _ in reversed(self._mapping._storage.items()))

    def __contains__(self, key):
        return key in self._mapping.as_dict()

    def __getitem__(self, index):
        pairs = self._mapping._storage.items()
        if isinstance(index, slice):
            return [k for k, _ in pairs[index]]
        return pairs[index][0]


class SortedValuesView(ValuesView):
    """Values in key order; supports len, in, iteration, indexing, slicing."""

    __slots__ = ()

    def __iter__(self):
        return (v for _, v in self._mapping._storage.items())

    def __reversed__(self):
        return (v for _, v in reversed(self._mapping._storage.items()))

    def __contains__(self, value):
        return any(v is value or v == value for v in self)

    def __getitem__(self, index):
        pairs = self._mapping._storage.items()
        if isinstance(index, slice):
            return [v for _, v in pairs[index]]
        return pairs[index][1]


class SortedItemsView(ItemsView):
    """(key, value) pairs in key order; supports len, in, iteration, indexing, slicing."""

    __slots__ = ()

    def __iter__(self):
        return iter(list(self._mapping._storage.items()))

    def __reversed__(self):
        return reversed(list(self._mapping._storage.items()))

    def __contains__(self, item):
        key, value = item
        stored = self._mapping.as_dict()
        if key not in stored:
            return False
        return stored[key] is value or stored[key] == value

    def __getitem__(self, index):
        return self._mapping._storage.items()[index]
