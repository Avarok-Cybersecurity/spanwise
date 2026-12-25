"""Strings and data (04-strings-data.md), iterate (01b) and create_api (01d)."""

import datetime
import inspect
import re
import types

import pytest

import spanwise as P


@pytest.mark.parametrize("text, expected", [
    ("[0,1]", "[0,1]"), ("[0, 1]", "[0,1]"), ("[0,  1]", "[0,1]"), ("[0 ,1]", "[0,1]"),
    ("[1]", "[1]"), ("(1)", "()"), ("[]", "()"), ("[0,1] | [2,3]", "[0,1] | [2,3]"),
    ("[0,1]|[2,3]", "[0,1] | [2,3]"), ("[2,3] | [0,1]", "[0,1] | [2,3]"),
    ("[0,2] | [1,3]", "[0,3]"), ("[0,1] | ()", "[0,1]"), ("(-inf,+inf)", "(-inf,+inf)"),
    ("[1,+inf]", "[1,+inf)"), ("(+inf,-inf)", "()"),
])
def test_from_string_with_int(text, expected):
    assert repr(P.from_string(text, int)) == expected


@pytest.mark.parametrize("text, expected", [
    ("[0,1,2]", "['0','1,2']"), ("[a|b]", "['a|b']"), ("[,]", "[',']"), ("[a,]", "['a,']"),
    ("[a, ]", "()"), ("[ a , b ]", "[' a ','b ']"), ("[0.0] | (4.0,7.5)", "['0.0'] | ('4.0','7.5')"),
])
def test_from_string_grammar_with_str(text, expected):
    assert repr(P.from_string(text, str)) == expected


@pytest.mark.parametrize("text", [
    "", " [0,1]", "[0,1] ", "[0,1]\n", "[0,1]|", "|[0,1]", "[0,1][2,3]", "[0,1", "0,1",
    "[0,1]  |  [2,3]", "[a,b]] | [c,d]",
])
def test_from_string_failures(text):
    with pytest.raises(ValueError, match=re.escape('"{}" cannot be parsed'.format(text))):
        P.from_string(text, str)


def test_from_string_custom_patterns():
    assert repr(P.from_string("<1 - 2>", int, sep=" - ", left_closed="<", right_closed=">")) == "[1,2]"
    assert repr(P.from_string("[(0, 1), (2, 3)]", eval, bound=r"\(.+?\)")) == "[(0, 1),(2, 3)]"
    assert repr(P.from_string("[a,b][c,d]", str, disj="")) == "['a','b'] | ['c','d']"
    assert repr(P.from_string("[a,b]", str, left_open="")) == "('[a','b']"
    assert repr(P.from_string("[0,1]", int, pinf="1", ninf="1")) == "[0,+inf)"
    assert repr(P.from_string("[a,b]", str, bound="(a)|(b)")) == "['a','b']"
    assert repr(P.from_string("[a,b]", str, left_closed=r"(?P<left>\[)")) == "['a','b']"
    assert repr(P.from_string("[0,1]", int, disj="(")) == "[0,1]"
    with pytest.raises(re.error):
        P.from_string("[0,1] | [2,3]", int, disj="(")
    with pytest.raises(ValueError):
        P.from_string("[a,b]", str, right_open="")
    with pytest.raises(ValueError):
        P.from_string("[a,b] | [c,d]", str, bound=".*?", left_open="", right_open="", disj="")


def test_to_string():
    assert P.to_string(P.closedopen(0, 1)) == "[0,1)"
    assert P.to_string(P.closed("a", "b"), str) == "[a,b]"
    assert P.to_string(P.empty(), left_open="<", right_open=">", disj=None) == "<>"
    assert P.to_string(P.closed(-P.inf, P.inf), pinf="oo", ninf="-oo") == "(-oo,oo)"
    x = P.openclosed(0, 1) | P.closed(2, P.inf)
    s = P.to_string(x, disj=" or ", sep=" - ", left_closed="<", right_closed=">", left_open="..",
                    right_open="..", pinf="+oo", ninf="-oo", conv=lambda v: '"{}"'.format(v))
    assert s == '.."0" - "1"> or <"2" - +oo..'
    calls = []
    P.to_string(P.singleton(3), conv=lambda v: calls.append(v) or "3")
    assert calls == [3, 3]
    with pytest.raises(TypeError, match="can only concatenate str"):
        P.to_string(P.closed(0, 1), conv=lambda v: v)


def test_data_round_trips():
    assert P.to_data(P.openclosed(0, 2)) == [(False, 0, 2, True)]
    assert P.to_data(P.closed(-P.inf, 1), ninf=None) == [(False, None, 1, True)]
    data = [(True, (2011, 3, 15), (2013, 10, 10), False)]
    x = P.from_data(data, conv=lambda v: datetime.date(*v))
    assert repr(x) == "[datetime.date(2011, 3, 15),datetime.date(2013, 10, 10))"
    assert repr(P.from_data([(True, 0, 2, True), (True, 1, 3, False)])) == "[0,3)"
    with pytest.raises(ValueError, match="'x' is not a valid Bound"):
        P.from_data([("x", 0, 1, True)])
    d = [(True, 0, 1, False), (False, 2, float("inf"), False)]
    assert P.to_data(P.from_data(d)) == d


def test_iterate():
    assert list(P.iterate(P.closed(0, 3), step=2)) == [0, 2]
    assert list(P.iterate(P.closed(0, 2) | P.closed(4, 6), step=3, base=lambda x: 0)) == [0, 6]
    assert list(P.iterate(P.closed(0, 3), step=-1, reverse=True)) == [3, 2, 1, 0]
    assert list(P.iterate(P.closed("a", "c"), step=lambda c: chr(ord(c) + 1))) == ["a", "b", "c"]
    seen = []
    list(P.iterate(P.closed(0, 1) | P.closed(3, 4), step=1, base=lambda x: seen.append(x) or x))
    assert seen == [0, 0, 3]
    gen = P.iterate(P.openclosed(-P.inf, 3), step=1)
    assert isinstance(gen, types.GeneratorType) and gen.__name__ == "iterate"
    with pytest.raises(ValueError, match="Cannot start iteration with infinity."):
        next(gen)


class IntInterval(P.AbstractDiscreteInterval):
    _step = 1


def test_create_api_module():
    D = P.create_api(IntInterval)
    assert type(D) is types.ModuleType and D.__name__ == "portion_IntInterval"
    assert D.Interval is IntInterval and D.IntervalDict._klass is IntInterval
    assert D.IntervalDict.__name__ == "IntIntervalDict" and D.IntervalDict.__module__ == "abc"
    assert D.closed.func is P.closed and D.iterate is P.iterate and D.inf is P.inf
    names = sorted(n for n in dir(D) if not n.startswith("__"))
    assert names == ["CLOSED", "Interval", "IntervalDict", "OPEN", "closed", "closedopen", "empty",
                     "from_data", "from_string", "inf", "iterate", "open", "openclosed",
                     "singleton", "to_data", "to_string"]
    assert repr(D.open(0, 3)) == "[1,2]" and D.to_string(D.open(0, 3)) == "[1,2]"
    assert P.create_api(IntInterval, name="x").__name__ == "x"
    assert P.create_api(IntInterval, interval_dict=dict).IntervalDict is dict


def test_public_surface():
    assert P.__all__ == ["CLOSED", "OPEN", "AbstractDiscreteInterval", "Interval", "IntervalDict",
                         "closed", "closedopen", "create_api", "empty", "from_data",
                         "from_string", "inf", "iterate", "open", "openclosed", "singleton",
                         "to_data", "to_string"]
    assert P.__version__ == "0.1.0" and P.Bound is P.const.Bound
    assert str(inspect.signature(P.closed)) == "(lower, upper, *, klass=<class 'spanwise.interval.Interval'>)"
    from spanwise.const import _NInf, _PInf

    assert _PInf() is P.inf and _NInf() is -P.inf and -(-P.inf) is P.inf
    with pytest.raises(ValueError, match="The truth value of a bound is ambiguous."):
        bool(P.CLOSED)


def test_open_patterns_that_extend_the_closed_ones():
    # left_open is tried before left_closed (and right_open before right_closed), so a
    # left_open that begins with left_closed still wins; '<!!>' is the empty interval.
    lit = dict(left_open="<!", left_closed="<", right_open="!>", right_closed=">")
    pat = {k: re.escape(v) for k, v in lit.items()}
    assert repr(P.from_string("<!1-2!>", int, sep="-", **pat)) == "(1,2)"
    assert repr(P.from_string("<!1-2>", int, sep="-", **pat)) == "(1,2]"
    assert repr(P.from_string("<1-2!>", int, sep="-", **pat)) == "[1,2)"
    assert repr(P.from_string("<!!>", int, **pat)) == "()"
    cases = [P.closed(0, 1), P.open(0, 1), P.closedopen(0, P.inf), P.singleton(3), P.empty(),
             P.closed(0, 1) | P.open(2, 3), P.open(-P.inf, P.inf)]
    for x in cases:
        s = P.to_string(x, sep=" - ", disj=" or ", pinf="+oo", ninf="-oo", **lit)
        back = P.from_string(s, int, sep=" - ", disj=" or ", pinf=r"\+oo", ninf="-oo", **pat)
        assert back == x, s
