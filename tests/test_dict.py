"""IntervalDict behaviour from 01c-api-intervaldict.md and 03-intervaldict.md."""

import copy
import enum
import pickle
from decimal import Decimal

import pytest

import spanwise as P


class Color(enum.Enum):
    RED = 1
    BLUE = 2


def test_construction_and_errors():
    assert repr(P.IntervalDict()) == "{}" and len(P.IntervalDict(None)) == 0
    for arg, exc, msg in [
        (5, TypeError, "'int' object is not iterable"),
        ([1, 2], TypeError, "cannot unpack non-iterable int object"),
        ([(P.closed(0, 1),)], ValueError, r"not enough values to unpack \(expected 2, got 1\)"),
    ]:
        with pytest.raises(exc, match=msg):
            P.IntervalDict(arg)
    with pytest.raises(TypeError, match="unhashable type: 'IntervalDict'"):
        hash(P.IntervalDict())


def test_assignment_splits_and_merges():
    d = P.IntervalDict({P.closed(0, 10): "a"})
    d[P.closed(3, 4)] = "b"
    assert repr(d) == "{[0,3) | (4,10]: 'a', [3,4]: 'b'}"
    d[P.closed(3, 4)] = "a"
    assert repr(d) == "{[0,10]: 'a'}" and len(d) == 1


def test_value_identity_rules():
    d = P.IntervalDict()
    d[P.closed(0, 1)] = 1
    d[P.closed(5, 6)] = 1.0
    assert repr(d) == "{[0,1] | [5,6]: 1}"
    run = P.IntervalDict([(P.closed(0, 1), 1), (P.closed(1, 2), 1.0), (P.closed(2, 3), True)])
    assert repr(run) == "{[0,3]: True}"
    u0, u2 = [0], [0]
    two_runs = P.IntervalDict([(P.closed(0, 1), u0), (P.closed(5, 6), "b"), (P.closed(8, 9), u2)])
    assert two_runs[0] is u0 and two_runs[8] is u0


def test_nan_values_never_merge_and_cross_type_equality_is_found():
    nan = float("nan")
    d = P.IntervalDict({P.closed(0, 1): nan, P.closed(5, 6): nan})
    assert len(d) == 2 and d.find(nan).empty
    d = P.IntervalDict({P.closed(0, 1): Decimal(1)})
    d[P.closed(5, 6)] = 1
    assert repr(d) == "{[0,1] | [5,6]: Decimal('1')}"
    d[P.closed(8, 9)] = Color.RED
    d[P.closed(10, 11)] = Color.RED
    assert repr(d.find(Color.RED)) == "[8,9] | [10,11]"


def test_unhashable_values():
    d = P.IntervalDict({P.closed(0, 1): [1], P.closed(2, 3): [1], P.closed(4, 5): {"a": 1}})
    assert repr(d) == "{[0,1] | [2,3]: [1], [4,5]: {'a': 1}}"


def test_lookup_get_and_restriction():
    d = P.IntervalDict({P.closedopen(0, 2): "banana", P.closed(2, 4): "orange"})
    assert d[1] == "banana" and d.get(9) is None and d.get(9, "x") == "x"
    with pytest.raises(KeyError):
        d[5]
    assert repr(d[P.closed(1, 3)]) == "{[1,2): 'banana', [2,3]: 'orange'}"
    assert repr(d.get(P.closed(-2, 1), "peach")) == "{[-2,0): 'peach', [0,1]: 'banana'}"
    assert repr(d.get(P.closed(-1, 1), "banana")) == "{[-1,1]: 'banana'}"
    assert 1 in d and 5 not in d and P.closed(0, 4) in d and P.closed(0, 5) not in d
    assert P.empty() in d and P.empty() in P.IntervalDict()


def test_deletion_pop_popitem_setdefault():
    d = P.IntervalDict({P.closedopen(0, 2): "banana", P.closed(2, 4): "orange"})
    del d[2.5]
    assert repr(d) == "{[0,2): 'banana', [2,2.5) | (2.5,4]: 'orange'}"
    with pytest.raises(KeyError):
        del d[2.5]
    del d[P.closed(10, 11)]
    assert d.pop(1) == "banana" and d.pop(1, "z") == "z"
    assert repr(d.pop(P.closed(10, 11), "q")) == "{[10,11]: 'q'}"
    assert d.popitem()[1] == "orange"
    with pytest.raises(KeyError, match="popitem"):
        d.popitem() if not d else (d.popitem(), d.popitem())
    d = P.IntervalDict({P.closed(0, 1): "a"})
    assert d.setdefault(5, "b") == "b" and d[5] == "b"
    r = d.setdefault(P.closed(0, 3), "c")
    assert repr(r) == "{[0,1]: 'a', (1,3]: 'c'}" and d[2] == "c"


def test_views_are_live_and_indexable():
    d = P.IntervalDict({P.closed(0, 1): "a", P.closed(2, 3): "b"})
    keys, values, items = d.keys(), d.values(), d.items()
    assert type(keys).__name__ == "SortedKeysView"
    assert keys[0] == P.closed(0, 1) and values[-1] == "b" and keys[0:1] == [P.closed(0, 1)]
    assert items[1] == (P.closed(2, 3), "b") and (P.closed(2, 3), "b") in items
    assert P.closed(0, 1) in keys and P.closed(0, 0.5) not in keys and "a" in values
    assert keys != [P.closed(0, 1), P.closed(2, 3)]
    d[P.closed(5, 6)] = "c"
    assert len(keys) == 3 and list(values) == ["a", "b", "c"]
    with pytest.raises(TypeError, match="not reversible"):
        reversed(d)


def test_combine_matches_readme():
    d1 = P.IntervalDict({P.closed(0, 2): "banana"})
    d2 = P.IntervalDict({P.closed(1, 3): "orange"})
    how = lambda x, y: x + "/" + y  # noqa: E731
    assert repr(d1.combine(d2, how)) == "{[0,1): 'banana', [1,2]: 'banana/orange', (2,3]: 'orange'}"
    assert repr(d1.combine(d2, how, missing="kiwi")) == (
        "{[0,1): 'banana/kiwi', [1,2]: 'banana/orange', (2,3]: 'kiwi/orange'}"
    )
    calls = []
    d1.combine(d2, lambda x, y, i: calls.append(i) or x, pass_interval=True)
    assert calls == [P.closed(1, 2)]


def test_issue_115_reproducer():
    a = P.IntervalDict({P.closed(0, 3) | P.closed(6, 9): "left"})
    b = P.IntervalDict({P.closed(3, 6): "right"})
    a[P.open(3, 6)] = "middle"
    c = a.combine(b, lambda x, y: (x, y))
    assert c.get(4) == ("middle", "right")


def test_or_eq_copy_pickle():
    d = P.IntervalDict({P.closed(0, 1): "a"})
    e = d | {P.closed(1, 2): "b"}
    assert repr(e) == "{[0,1): 'a', [1,2]: 'b'}" and repr(d) == "{[0,1]: 'a'}"
    d |= [(P.closed(5, 6), "a")]
    assert repr(d) == "{[0,1] | [5,6]: 'a'}"
    assert P.IntervalDict({P.closed(0, 1): 1}) == P.IntervalDict({P.closed(0, 1): 1.0})
    assert d != d.as_dict()
    value = ["shared"]
    f = P.IntervalDict({P.closed(0, 1): value})
    for g in (f.copy(), copy.copy(f)):
        assert g == f and g[0] is value
        g[P.closed(0, 1)] = "x"
        assert f[0] is value
    for g in (copy.deepcopy(f), pickle.loads(pickle.dumps(f))):
        assert g == f and g[0] is not value


def test_as_dict_and_domain():
    d = P.IntervalDict({P.closed(0, 1) | P.closed(3, 4): "x", P.closed(1.5, 2): "y"})
    assert repr(d) == "{[0,1] | [3,4]: 'x', [1.5,2]: 'y'}"
    assert list(d.as_dict(atomic=True).values()) == ["x", "x", "y"]
    assert repr(d.domain()) == "[0,1] | [1.5,2] | [3,4]"
    assert P.IntervalDict().domain().empty


class IntInterval(P.AbstractDiscreteInterval):
    _step = 1


def test_subclasses_and_klass():
    D = P.create_api(IntInterval)
    d = D.IntervalDict({D.closed(0, 1): "a", D.closed(2, 3): "a"})
    assert repr(d) == "{[0,3]: 'a'}" and type(d.domain()) is IntInterval
    plain = P.IntervalDict()
    plain[IntInterval.from_atomic(P.CLOSED, 0, 3, P.CLOSED)] = "a"
    plain[IntInterval.from_atomic(P.CLOSED, 4, 5, P.CLOSED)] = "a"
    assert repr(plain) == "{[0,5]: 'a'}"
    other = P.IntervalDict({P.closed(0, 3): "a"})
    other[IntInterval.from_atomic(P.CLOSED, 4, 5, P.CLOSED)] = "a"
    assert repr(other) == "{[0,3] | [4,5]: 'a'}"
    assert type(d[D.closed(0, 1)]) is D.IntervalDict and type(d.copy()) is D.IntervalDict


def test_many_entries_only_touch_overlaps():
    d = P.IntervalDict((P.closed(2 * i, 2 * i + 1), i) for i in range(500))
    assert len(d) == 500 and d[401] == 200
    d[P.closed(3, 8)] = "z"
    assert repr(d[P.closed(0, 10)]) == "{[0,1]: 0, [2,3): 1, [3,8]: 'z', (8,9]: 4, [10]: 5}"
    for i in range(0, 1000, 7):
        d[P.closed(i, i + 0.5)] = i % 3
    model = {}
    for k, v in d.items():
        model.setdefault(repr(v), 0)
        model[repr(v)] += 1
    assert all(n == 1 for n in model.values())
