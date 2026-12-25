"""Subclass hooks (01d): which class's hooks run, when from_atomic and _mergeable are called,
and the result classes."""

import pytest

import spanwise as P
from spanwise.interval import Atomic

C, O = P.CLOSED, P.OPEN


def recorder():
    calls = []

    class Rec(P.Interval):
        @classmethod
        def from_atomic(cls, left, lower, upper, right):
            calls.append(("from_atomic", left, lower, upper, right))
            return super().from_atomic(left, lower, upper, right)

        @classmethod
        def _mergeable(cls, a, b):
            calls.append(("mergeable", a, b))
            return super()._mergeable(a, b)

    return Rec, calls


def test_plain_subclass_keeps_class_and_native_rules():
    class Plain(P.Interval):
        pass

    x = P.closed(0, 1, klass=Plain) | P.closed(1, 2, klass=Plain)
    assert type(x) is Plain and repr(x) == "[0,2]"
    assert type(~x) is Plain and type(x & x) is Plain and type(x - x) is Plain
    assert type(x[0]) is Plain and type(x.enclosure) is Plain
    assert type(P.closed(5, 6) | x) is P.Interval


def test_mixin_after_interval_is_not_a_hook():
    class Mixin:
        @classmethod
        def from_atomic(cls, *args):
            raise AssertionError("not consulted: Interval comes first in the MRO")

    class Sub(P.Interval, Mixin):
        pass

    assert repr(Sub(P.closed(0, 1), P.closed(1, 2))) == "[0,2]"


def test_union_and_init_never_call_from_atomic():
    Rec, calls = recorder()
    a, b = Rec.from_atomic(C, 0, 1, C), Rec.from_atomic(C, 1, 2, C)
    calls.clear()
    u = a | b
    assert repr(u) == "[0,2]"
    assert [c[0] for c in calls] == ["mergeable"]
    assert calls[0][1] == Atomic(C, 0, 1, C) and type(calls[0][1]) is Atomic
    calls.clear()
    Rec(a, b)
    assert all(c[0] == "mergeable" for c in calls)


def test_intersection_calls_from_atomic_per_piece():
    Rec, calls = recorder()
    a = Rec(Rec.from_atomic(C, 0, 2, C), Rec.from_atomic(C, 5, 7, C))
    calls.clear()
    r = a & P.closed(1, 6)
    assert repr(r) == "[1,2] | [5,6]" and type(r) is Rec
    assert [c[1:] for c in calls if c[0] == "from_atomic"] == [(C, 1, 2, C), (C, 5, 6, C)]


def test_complement_calls_from_atomic_per_gap():
    Rec, calls = recorder()
    a = Rec.from_atomic(C, 0, 1, C)
    calls.clear()
    ~a
    gaps = [c[1:] for c in calls if c[0] == "from_atomic"]
    assert gaps == [(O, -P.inf, 0, O), (O, 1, P.inf, O)]


def test_iteration_indexing_enclosure_call_from_atomic():
    Rec, calls = recorder()
    a = Rec(Rec.from_atomic(C, 0, 1, C), Rec.from_atomic(C, 3, 4, C))
    for action, count in [(lambda: list(a), 2), (lambda: a[1], 1), (lambda: a.enclosure, 1)]:
        calls.clear()
        action()
        assert sum(c[0] == "from_atomic" for c in calls) == count


def test_adjacent_uses_mergeable():
    Rec, calls = recorder()
    a = Rec.from_atomic(C, 0, 1, C)
    calls.clear()
    assert a.adjacent(Rec.from_atomic(O, 1, 2, C))
    assert any(c[0] == "mergeable" for c in calls)


def test_only_overridden_hook_is_called():
    calls = []

    class OnlyMerge(P.Interval):
        @classmethod
        def _mergeable(cls, a, b):
            calls.append((a, b))
            return False

    x = OnlyMerge(P.closed(0, 1), P.closed(1, 2))
    assert repr(x) == "[0,1] | [1,2]" and len(calls) == 1
    assert type(OnlyMerge.from_atomic(C, 0, 1, C)) is OnlyMerge


class IntInterval(P.AbstractDiscreteInterval):
    _step = 1


def test_hooks_of_the_class_performing_the_operation():
    D = P.create_api(IntInterval)
    assert repr(IntInterval(P.closed(0, 1), P.closed(2, 3))) == "[0,3]"
    assert repr(P.Interval(D.closed(0, 1), D.closed(2, 3))) == "[0,1] | [2,3]"
    assert repr(D.closed(0, 1) | P.closed(2, 3)) == "[0,3]"
    assert repr(P.closed(2, 3) | D.closed(0, 1)) == "[0,1] | [2,3]"
    assert repr(~D.closed(0, 3)) == "(-inf,-1] | [4,+inf)"
    assert repr(D.closed(0, 10) - D.closed(3, 4)) == "[0,2] | [5,10]"


def test_mergeable_accepts_intervals_and_atomics():
    assert P.Interval._mergeable(P.closed(0, 1), P.open(1, 2))
    assert not P.Interval._mergeable(Atomic(C, 0, 1, O), Atomic(O, 1, 2, C))
    with pytest.warns(DeprecationWarning, match="use Interval._mergeable instead"):
        from spanwise.interval import mergeable

        assert mergeable(P.closed(0, 1), P.closed(1, 2))


def test_from_atomic_result_must_be_an_interval():
    class Bad(P.Interval):
        @classmethod
        def from_atomic(cls, left, lower, upper, right):
            return 5

    with pytest.raises(TypeError):
        ~Bad()


def test_unregistered_extension_fails_clearly():
    import subprocess
    import sys

    import spanwise._spanwise as ext

    # Load the extension on its own, without the package that registers the constants.
    code = (
        "import importlib.util as u, sys; p = sys.argv[1]; "
        "s = u.spec_from_file_location('_spanwise', p); m = u.module_from_spec(s); "
        "s.loader.exec_module(m); m.Interval.from_atomic(1, 2, 3, 4)"
    )
    out = subprocess.run(
        [sys.executable, "-I", "-c", code, ext.__file__], capture_output=True, text=True
    )
    assert out.returncode != 0 and "not initialised" in out.stderr
