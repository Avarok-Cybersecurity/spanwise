"""The Interval class (compiled), the Atomic record, and the discrete-interval base."""

import enum
import warnings
from collections import namedtuple

from . import _spanwise
from .const import Bound, inf
from ._spanwise import Interval

__all__ = ["Interval", "AbstractDiscreteInterval", "Atomic", "mergeable"]

# Heap types created by the extension carry a dotted tp_name; renaming sets it to the bare
# name, so Python's own messages read 'Interval' as they would for a class defined here.
Interval.__name__ = "Interval"
_spanwise.SlotStore.__name__ = "SlotStore"

Atomic = namedtuple("Atomic", ["left", "lower", "upper", "right"])
Atomic.__module__ = __name__


def _rebuild(cls, data):
    """Rebuild a pickled interval from its stored atomics (no hooks are called)."""
    return _spanwise._raw_interval(cls, data)


_spanwise._register(Bound.CLOSED, Bound.OPEN, inf, -inf, Atomic, enum.Enum, _rebuild)


def __iter__(self):
    cls = type(self)
    for atom in self._intervals:
        yield cls.from_atomic(*atom)


def _is_infinite(value):
    return value is inf or value is -inf


def replace(self, left=None, lower=None, upper=None, right=None, *, ignore_inf=True):
    """
    Create a new interval based on the current one and the provided values.

    Each value may be None (keep the current one), a value, or a callable receiving the
    current value. With ignore_inf, callables are not applied to infinite bounds.
    """
    cls = type(self)
    enclosure = self.enclosure
    if callable(left):
        left = left(enclosure.left)
    elif left is None:
        left = enclosure.left
    if callable(lower):
        if not (ignore_inf and _is_infinite(enclosure.lower)):
            lower = lower(enclosure.lower)
        else:
            lower = enclosure.lower
    elif lower is None:
        lower = enclosure.lower
    if callable(upper):
        if not (ignore_inf and _is_infinite(enclosure.upper)):
            upper = upper(enclosure.upper)
        else:
            upper = enclosure.upper
    elif upper is None:
        upper = enclosure.upper
    if callable(right):
        right = right(enclosure.right)
    elif right is None:
        right = enclosure.right
    new = cls.from_atomic(left, lower, upper, right)
    if self.atomic or new.empty:
        return new
    restricted = self & new
    if restricted.empty:
        return new
    return (
        restricted
        | cls.from_atomic(new.left, new.lower, restricted.lower, Bound.CLOSED)
        | cls.from_atomic(Bound.CLOSED, restricted.upper, new.upper, new.right)
    )


def apply(self, func):
    """
    Apply a function on each atomic interval and return the union of the results.

    The function may return an Interval or a 4-tuple (left, lower, upper, right).
    """
    cls = type(self)
    results = []
    for atom in self:
        value = func(atom)
        if isinstance(value, Interval):
            results.append(value)
        elif isinstance(value, tuple):
            results.append(cls.from_atomic(*value))
        else:
            raise TypeError("Unsupported return type {!r} for {!r}".format(type(value), value))
    return cls(*results)


for _f in (__iter__, replace, apply):
    _f.__qualname__ = "Interval." + _f.__name__
    _f.__module__ = __name__
    setattr(Interval, _f.__name__, _f)
del _f, __iter__, replace, apply


class AbstractDiscreteInterval(Interval):
    """
    An abstract class for discrete intervals.

    Subclasses define `_step` (or `_incr` and `_decr`). Open finite bounds are converted to
    closed ones, and atomics separated by exactly one step are merged. Experimental.
    """

    _step = None

    @classmethod
    def _incr(cls, value):
        """Increment a value by the step."""
        return value + cls._step

    @classmethod
    def _decr(cls, value):
        """Decrement a value by the step."""
        return value - cls._step

    @classmethod
    def from_atomic(cls, left, lower, upper, right):
        """Create an interval, converting open finite bounds to closed ones."""
        if left == Bound.OPEN and lower not in [inf, -inf]:
            left, lower = Bound.CLOSED, cls._incr(lower)
        if right == Bound.OPEN and upper not in [inf, -inf]:
            right, upper = Bound.CLOSED, cls._decr(upper)
        return super().from_atomic(left, lower, upper, right)

    @classmethod
    def _mergeable(cls, a, b):
        """Test whether two atomic intervals can be merged (including one-step gaps)."""
        if super()._mergeable(a, b):
            return True
        if a.lower < b.lower or (a.lower == b.lower and a.left == Bound.CLOSED):
            first, second = a, b
        else:
            first, second = b, a
        return (
            first.right == Bound.CLOSED
            and second.left == Bound.CLOSED
            and cls._incr(first.upper) == second.lower
        )


def mergeable(a, b):
    """Deprecated: test whether two atomic intervals can be merged."""
    warnings.warn(
        "This function is deprecated, use Interval._mergeable instead.",
        DeprecationWarning,
        stacklevel=2,
    )
    return Interval._mergeable(a, b)
