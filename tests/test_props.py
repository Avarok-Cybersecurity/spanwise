"""Property tests: spanwise against the reference model in refmodel.py, on random intervals
whose bounds mix equal-but-distinct objects (3 and 3.0) so bound identity is checked too."""

from hypothesis import given, settings
from hypothesis import strategies as st

import refmodel as M
import spanwise as P

SIDES = st.sampled_from([P.CLOSED, P.OPEN])
BOUNDS = st.one_of(
    st.integers(-6, 6),
    st.integers(-6, 6).map(float),
    st.sampled_from([P.inf, -P.inf]),
)
RAW = st.tuples(SIDES, BOUNDS, BOUNDS, SIDES)
RAWS = st.lists(RAW, max_size=5)
VALUES = st.one_of(st.integers(0, 3), st.integers(0, 3).map(float), st.sampled_from("ab"))


def both(raws):
    """The same interval built by spanwise and by the model."""
    real = P.Interval(*[P.Interval.from_atomic(*r) for r in raws])
    model = M.normalize([a for r in raws for a in M.from_atomic(*r)])
    return real, model


@settings(max_examples=600, deadline=None)
@given(RAWS, RAWS)
def test_binary_operations(ra, rb):
    a, ma = both(ra)
    b, mb = both(rb)
    assert repr(a) == M.text(ma)
    assert repr(a | b) == M.text(M.union(ma, mb))
    assert repr(a & b) == M.text(M.intersection(ma, mb))
    assert repr(a - b) == M.text(M.difference(ma, mb))
    assert repr(~a) == M.text(M.complement(ma))
    assert (a == b) == (M.text(ma) == M.text(mb) or ma == mb)
    assert (b in a) == (M.intersection(ma, mb) == mb)
    assert a.overlaps(b) == bool(M.intersection(ma, mb))
    assert a.adjacent(b) == (not M.intersection(ma, mb) and len(M.union(ma, mb)) <= 1)


@settings(max_examples=600, deadline=None)
@given(RAWS, st.lists(BOUNDS, max_size=6))
def test_value_containment(ra, values):
    a, ma = both(ra)
    for v in values:
        assert (v in a) == M.contains(ma, v)


@settings(max_examples=300, deadline=None)
@given(st.lists(st.tuples(st.sampled_from(["set", "del", "batch"]), RAWS, VALUES), max_size=8))
def test_interval_dict_sequences(ops):
    d, model = P.IntervalDict(), M.Dict()
    for op, raws, value in ops:
        key, mkey = both(raws)
        if op == "set":
            d[key] = value
            model.assign(mkey, value)
        elif op == "del":
            del d[key]
            model.remove(mkey)
        else:
            pairs = [(P.Interval.from_atomic(*r), value if i % 2 else 0) for i, r in enumerate(raws)]
            d.update(pairs)
            model.update([(M.from_atomic(*r), v) for (r, (_, v)) in zip(raws, pairs)])
        assert repr(d) == model.text()
        stored = list(d.values())
        assert all(x is y for x, y in zip(stored, [v for _, v in model.entries]))
    for probe in [x / 2 for x in range(-14, 15)]:
        want = next((v for k, v in model.entries if M.contains(k, probe)), None)
        assert d.get(probe, None) is want
        assert (probe in d) == any(M.contains(k, probe) for k, _ in model.entries)
