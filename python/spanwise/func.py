"""Interval constructors and discrete iteration."""

from .const import Bound, inf
from .interval import Interval

__all__ = ["open", "closed", "openclosed", "closedopen", "singleton", "empty", "iterate"]


def open(lower, upper, *, klass=Interval):
    """
    Create an open interval with given bounds.

    :param lower: value of the lower bound.
    :param upper: value of the upper bound.
    :param klass: class to use for creating intervals (default to Interval).
    :return: an interval.
    """
    return klass.from_atomic(Bound.OPEN, lower, upper, Bound.OPEN)


def closed(lower, upper, *, klass=Interval):
    """
    Create a closed interval with given bounds.

    :param lower: value of the lower bound.
    :param upper: value of the upper bound.
    :param klass: class to use for creating intervals (default to Interval).
    :return: an interval.
    """
    return klass.from_atomic(Bound.CLOSED, lower, upper, Bound.CLOSED)


def openclosed(lower, upper, *, klass=Interval):
    """
    Create a left-open interval with given bounds.

    :param lower: value of the lower bound.
    :param upper: value of the upper bound.
    :param klass: class to use for creating intervals (default to Interval).
    :return: an interval.
    """
    return klass.from_atomic(Bound.OPEN, lower, upper, Bound.CLOSED)


def closedopen(lower, upper, *, klass=Interval):
    """
    Create a right-open interval with given bounds.

    :param lower: value of the lower bound.
    :param upper: value of the upper bound.
    :param klass: class to use for creating intervals (default to Interval).
    :return: an interval.
    """
    return klass.from_atomic(Bound.CLOSED, lower, upper, Bound.OPEN)


def singleton(value, *, klass=Interval):
    """
    Create a singleton interval.

    :param value: value of the lower and upper bounds.
    :param klass: class to use for creating intervals (default to Interval).
    :return: an interval.
    """
    return klass.from_atomic(Bound.CLOSED, value, value, Bound.CLOSED)


def empty(*, klass=Interval):
    """
    Create an empty interval.

    :param klass: class to use for creating intervals (default to Interval).
    :return: an interval.
    """
    return klass()


def iterate(interval, step, *, base=None, reverse=False):
    """
    Iterate on the (discrete) values of given interval.

    :param interval: an interval.
    :param step: step between values, or a callable returning the next value.
    :param base: a function applied to each bound to obtain the first value (identity).
    :param reverse: set to True for descending order.
    :return: a lazy iterator.
    """
    if base is None:
        def base(x):
            return x

    if callable(step):
        advance = step
    else:
        def advance(value):
            return value + step

    if interval.empty:
        return
    if reverse:
        start = base(interval.upper)
        if start == inf:
            raise ValueError("Cannot start iteration with infinity.")
        atoms = list(interval)[::-1]
        starts = [base(i.upper) for i in atoms]
    else:
        start = base(interval.lower)
        if start == -inf:
            raise ValueError("Cannot start iteration with infinity.")
        atoms = list(interval)
        starts = [base(i.lower) for i in atoms]
    for i, value in zip(atoms, starts):
        if reverse:
            while value > i.upper or (value == i.upper and i.right == Bound.OPEN):
                value = advance(value)
            while value > i.lower or (value == i.lower and i.left == Bound.CLOSED):
                yield value
                value = advance(value)
        else:
            while value < i.lower or (value == i.lower and i.left == Bound.OPEN):
                value = advance(value)
            while value < i.upper or (value == i.upper and i.right == Bound.CLOSED):
                yield value
                value = advance(value)
