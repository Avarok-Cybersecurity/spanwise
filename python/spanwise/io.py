"""Conversion of intervals to and from strings and lists of 4-tuples."""

import re

from .const import Bound, inf
from .interval import Interval

__all__ = ["to_string", "from_string", "to_data", "from_data"]


def from_string(string, conv, *, bound=r".+?", disj=r" ?\| ?", sep=r", ?",
                left_open=r"\(", left_closed=r"\[", right_open=r"\)", right_closed=r"\]",
                pinf=r"\+inf", ninf="-inf", klass=Interval):
    """
    Parse given string and create an Interval instance.

    The keyword parameters (except klass) are regular expressions.

    :param string: string to parse.
    :param conv: function that converts a bound text to a value.
    :param klass: class to use for creating intervals (default to Interval).
    :return: an interval.
    """
    re_left = "((?P<sw_lo>{})|(?P<sw_lc>{}))".format(left_open, left_closed)
    re_right = "((?P<sw_ro>{})|(?P<sw_rc>{}))".format(right_open, right_closed)
    re_bounds = "((?P<sw_lower>({b}))(({s})(?P<sw_upper>({b})))?)??".format(b=bound, s=sep)
    re_atomic = re.compile(re_left + re_bounds + re_right)
    re_disj = None

    def convert(text):
        if re.fullmatch(pinf, text):
            return inf
        if re.fullmatch(ninf, text):
            return -inf
        return conv(text)

    def parse_error():
        return ValueError('"{}" cannot be parsed to an interval.'.format(string))

    intervals = []
    position = 0
    while True:
        step_start = position
        if intervals:
            if position == len(string):
                break
            if re_disj is None:
                re_disj = re.compile(disj)
            match = re_disj.match(string, position)
            if match is None:
                raise parse_error()
            position = match.end()
        match = re_atomic.match(string, position)
        if match is None or (intervals and match.end() == step_start):
            raise parse_error()
        position = match.end()
        group = match.groupdict()
        left = Bound.OPEN if group["sw_lo"] is not None else Bound.CLOSED
        right = Bound.OPEN if group["sw_ro"] is not None else Bound.CLOSED
        if group["sw_upper"] is not None:
            lower = convert(group["sw_lower"])
            upper = convert(group["sw_upper"])
        elif group["sw_lower"] is not None:
            lower = upper = convert(group["sw_lower"])
        else:
            lower, upper = inf, -inf
        intervals.append(klass.from_atomic(left, lower, upper, right))
    return klass(*intervals)


def to_string(interval, conv=repr, *, disj=" | ", sep=",", left_open="(", left_closed="[",
              right_open=")", right_closed="]", pinf="+inf", ninf="-inf"):
    """
    Export given interval to string.

    :param interval: an interval.
    :param conv: function used to convert bounds to strings (default to repr).
    :return: a string representation of the interval.
    """
    if interval.empty:
        return left_open + right_open

    def text(value):
        if value == -inf:
            return ninf
        if value == inf:
            return pinf
        return conv(value)

    parts = []
    for item in interval:
        left = left_closed if item.left == Bound.CLOSED else left_open
        right = right_closed if item.right == Bound.CLOSED else right_open
        lower = text(item.lower)
        upper = text(item.upper)
        if item.lower == item.upper:
            parts.append(left + lower + right)
        else:
            parts.append(left + lower + sep + upper + right)
    return disj.join(parts)


def to_data(interval, conv=None, *, pinf=float("inf"), ninf=float("-inf")):
    """
    Export given interval to a list of 4-uples (left, lower, upper, right).

    :param interval: an interval.
    :param conv: function that converts finite bounds (identity by default).
    :param pinf: value used to represent positive infinity.
    :param ninf: value used to represent negative infinity.
    :return: a list of 4-uples.
    """
    conv = (lambda v: v) if conv is None else conv
    data = []
    for item in interval:
        lower = ninf if item.lower == -inf else conv(item.lower)
        upper = pinf if item.upper == inf else conv(item.upper)
        data.append((item.left.value, lower, upper, item.right.value))
    return data


def from_data(data, conv=None, *, pinf=float("inf"), ninf=float("-inf"), klass=Interval):
    """
    Import an interval from a list of 4-uples (left, lower, upper, right).

    :param data: a list of 4-uples.
    :param conv: function that converts finite bounds (identity by default).
    :param pinf: value used to represent positive infinity.
    :param ninf: value used to represent negative infinity.
    :param klass: class to use for creating intervals (default to Interval).
    :return: an interval.
    """
    conv = (lambda v: v) if conv is None else conv

    def convert(value):
        if value == pinf:
            return inf
        if value == ninf:
            return -inf
        return conv(value)

    intervals = []
    for item in data:
        left, lower, upper, right = item
        intervals.append(
            klass.from_atomic(Bound(left), convert(lower), convert(upper), Bound(right))
        )
    return klass(*intervals)
