"""Interval behaviour from 01-api-interval.md, 01b and 02b beyond the golden corpus."""

import copy
import datetime
import pickle
import sys
import warnings
from decimal import Decimal
from fractions import Fraction

import pytest

import spanwise as P
from spanwise.interval import Atomic

C, O = P.CLOSED, P.OPEN


def test_identity_and_layout():
    assert P.Interval.__mro__ == (P.Interval, object)
    assert P.Interval.__module__ == "spanwise.interval"
    assert P.Interval.__match_args__ == ("left", "lower", "upper", "right")
    assert P.empty() is not P.empty()


def test_constructor_errors():
    with pytest.raises(TypeError, match="Parameters must be Interval instances"):
        P.Interval(P.closed(0, 1), 5)
    with pytest.raises(TypeError, match=r"Interval.__init__\(\) got an unexpected keyword argument 'a'"):
        P.Interval(a=1)


def test_from_atomic_keeps_non_bound_sides():
    x = P.Interval.from_atomic(True, 0, 1, "y")
    assert x.left is True and x.right == "y" and repr(x) == "(0,1)"
    with pytest.raises(AttributeError, match="'bool' object has no attribute 'value'"):
        P.to_data(x)


def test_equal_objects_kept_as_passed():
    assert repr(P.closed(1, 1.0)) == "[1]" and repr(P.closed(1.0, 1)) == "[1.0]"
    assert repr(P.closed(0, 5) - P.closed(0.0, 1.0)) == "(1.0,5]"


def test_nan_and_float_infinities():
    assert P.closed(float("nan"), 1).empty
    assert repr(P.closed(float("-inf"), float("inf"))) == "[-inf,inf]"
    assert repr(P.closed(0, float("inf")) | P.closed(5, P.inf)) == "[0,+inf)"


def test_exact_int_float_comparison_beyond_2_53():
    big = 2**53 + 1
    assert repr(P.closed(big, float(2**53))) == "()"
    assert P.closed(big, big + 1).contains(big)
    assert not P.singleton(float(2**53)).contains(big)
    assert P.closed(2**70, 2**71).contains(2**70 + 1)


def test_mixed_and_user_types():
    assert repr(P.closed(Decimal("0.1"), 1) | P.open(Decimal("0.5"), 2.5)) == "[Decimal('0.1'),2.5)"
    assert Fraction(1, 3) in P.closed(0, 0.5)
    assert datetime.date(2020, 1, 2) in P.closed(datetime.date(2020, 1, 1), P.inf)
    with pytest.raises(TypeError):
        P.closed(1, "a")


class OnlyLtEq:
    def __init__(self, v):
        self.v = v

    def __lt__(self, o):
        return self.v < o.v if isinstance(o, OnlyLtEq) else NotImplemented

    def __eq__(self, o):
        return isinstance(o, OnlyLtEq) and self.v == o.v

    __hash__ = None

    def __repr__(self):
        return "B{}".format(self.v)


def test_bounds_defining_only_lt_and_eq():
    b = [OnlyLtEq(i) for i in range(5)]
    x = P.closed(b[0], b[2]) | P.closed(b[1], b[3])
    assert repr(x) == "[B0,B3]"
    assert repr(x - P.open(b[1], b[2])) == "[B0,B1] | [B2,B3]"
    assert x.overlaps(P.closed(b[3], b[4]))
    assert b[2] in x and P.closed(b[1], b[2]) in x
    assert repr(~x) == "(-inf,B0) | (B3,+inf)"


def test_properties_are_read_only():
    x = P.closed(0, 1)
    with pytest.raises(AttributeError, match="property 'lower' of 'Interval' object has no setter"):
        x.lower = 3
    with pytest.raises(AttributeError, match="'Interval' object has no attribute 'foo'"):
        x.foo = 1


def test_missing_attribute_has_empty_message():
    with pytest.raises(AttributeError) as info:
        P.closed(0, 1).__foo__
    assert str(info.value) == ""
    assert getattr(P.closed(0, 1), "nope", 7) == 7


def test_private_intervals_and_match():
    x = P.closed(0, 1) | P.open(2, 3)
    assert x._intervals == [Atomic(C, 0, 1, C), Atomic(O, 2, 3, O)]



@pytest.mark.skipif(sys.version_info < (3, 10), reason="match statements need Python 3.10")
def test_structural_pattern_matching():
    code = (
        "match P.closed(0, 1):\n"
        "    case P.Interval(P.CLOSED, lo, hi, P.CLOSED):\n"
        "        found = (lo, hi)\n"
    )
    ns = {"P": P}
    exec(code, ns)
    assert ns["found"] == (0, 1)


def test_iteration_is_a_generator_and_indexing():
    x = P.closed(0, 1) | P.closed(2, 3)
    it = iter(x)
    assert next(it) == P.closed(0, 1) and list(it) == [P.closed(2, 3)]
    assert x[True] == P.closed(2, 3) and list(reversed(x)) == [P.closed(2, 3), P.closed(0, 1)]
    assert x[0:0].empty and x[::-1] == x
    with pytest.raises(TypeError, match="list indices must be integers or slices, not str"):
        x["a"]


def test_format_and_hash():
    assert format(P.closed(0, 1)) == "[0,1]"
    with pytest.raises(TypeError, match="unsupported format string passed to Interval.__format__"):
        format(P.closed(0, 1), ">9")
    assert hash(P.open(-P.inf, P.inf)) == hash((float("-inf"), float("inf")))
    assert len({P.closed(0, 1): 1, P.closed(0, 1) | P.singleton(1): 2}) == 1


def test_value_comparisons_warn_once_each():
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        assert P.closed(0, 1) < 2 and 2 > P.closed(0, 1)
        assert P.inf > P.closed(0, 1)
    assert [str(w.message) for w in caught] == [
        "Comparing an interval and a value is deprecated. Convert value to singleton first."
    ] * 2


def test_reflected_operators_and_unsupported():
    with pytest.raises(TypeError, match=r"for \|: 'int' and 'Interval'"):
        1 | P.closed(0, 1)
    with pytest.raises(TypeError, match=r"for \^: 'Interval' and 'Interval'"):
        P.closed(0, 1) ^ P.closed(0, 2)
    with pytest.raises(TypeError, match=r"takes 1 positional argument but 2 were given"):
        P.closed(0, 1).complement(1)
    a = b = P.closed(0, 1)
    a |= P.closed(2, 3)
    assert b == P.closed(0, 1) and a is not b


@pytest.mark.parametrize("x", [P.empty(), P.closed(0, 1) | P.open(2, P.inf), P.singleton("a")])
def test_copy_and_pickle(x):
    for y in (copy.copy(x), copy.deepcopy(x), pickle.loads(pickle.dumps(x))):
        assert y == x and y is not x and type(y) is type(x)


class Tagged(P.Interval):
    pass


def test_pickle_subclass_without_hooks():
    x = Tagged(P.closed(0, 1))
    y = pickle.loads(pickle.dumps(x))
    assert type(y) is Tagged and y == x


def test_replace_and_apply_signatures():
    with pytest.raises(TypeError, match=r"replace\(\) takes from 1 to 5 positional"):
        P.closed(0, 1).replace(1, 2, 3, 4, 5)
    with pytest.raises(TypeError, match="Unsupported return type <class 'int'> for 5"):
        P.closed(0, 1).apply(lambda x: 5)
    assert repr(P.closed(0, 1).replace(right=lambda r: ~r)) == "[0,1)"
