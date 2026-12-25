"""Differential tests: spanwise against portion 2.6.4 installed as a black-box oracle, on seeded
random intervals and operations. Skipped when portion is not installed; the CI differential job
installs it and fails if anything here is skipped."""

import datetime
import random
from typing import Any, Callable, List

import pytest

import spanwise

portion = pytest.importorskip("portion")

SEEDS = range(40)
CASES = 250


def _value(rng: random.Random, kind: str) -> Any:
    if kind == "int":
        return rng.randint(-6, 6)
    if kind == "float":
        return rng.choice([rng.randint(-12, 12) / 2, rng.randint(-6, 6)])
    if kind == "date":
        return datetime.date(2020, 1, 1) + datetime.timedelta(days=rng.randint(0, 12))
    return rng.choice("abcdefgh")


def _interval(P: Any, rng: random.Random, kind: str, script: List[Any]) -> Any:
    out = P.empty()
    for left, lo, hi, right in script:
        out = out | P.Interval.from_atomic(P.CLOSED if left else P.OPEN, lo, hi, P.CLOSED if right else P.OPEN)
    return out


def _script(rng: random.Random, kind: str) -> List[Any]:
    atoms = []
    for _ in range(rng.randint(0, 4)):
        lo, hi = sorted((_value(rng, kind), _value(rng, kind)))
        if kind in ("int", "float") and rng.random() < 0.15:
            lo = "-inf"
        if kind in ("int", "float") and rng.random() < 0.15:
            hi = "+inf"
        atoms.append((rng.random() < 0.5, lo, hi, rng.random() < 0.5))
    return atoms


def _resolve(P: Any, script: List[Any]) -> List[Any]:
    def bound(v: Any) -> Any:
        return -P.inf if v == "-inf" else P.inf if v == "+inf" else v
    return [(left, bound(lo), bound(hi), right) for left, lo, hi, right in script]


BINARY: List[Callable[[Any, Any], Any]] = [
    lambda a, b: a | b, lambda a, b: a & b, lambda a, b: a - b, lambda a, b: a == b,
    lambda a, b: a < b, lambda a, b: a <= b, lambda a, b: a > b, lambda a, b: a >= b,
    lambda a, b: a in b, lambda a, b: a.overlaps(b), lambda a, b: a.adjacent(b),
]
UNARY: List[Callable[[Any], Any]] = [
    lambda a: ~a, lambda a: a.enclosure, lambda a: a.atomic, lambda a: a.empty, lambda a: len(a),
    lambda a: list(a), lambda a: hash(a), lambda a: (a.left, a.lower, a.upper, a.right),
]


def _both(fn: Callable[[Any], Any]) -> None:
    def run(P: Any) -> str:
        try:
            return repr(fn(P))
        except Exception as exc:  # the exception type is part of the compared result
            return f"raises {type(exc).__name__}"
    assert run(spanwise) == run(portion)


@pytest.mark.parametrize("seed", SEEDS)
def test_interval_operations(seed: int) -> None:
    rng = random.Random(seed)
    for _ in range(CASES):
        kind = rng.choice(["int", "float", "date", "str"])
        sa, sb = _script(rng, kind), _script(rng, kind)
        if kind in ("date", "str"):
            sa = [a for a in sa if a[1] != "-inf" and a[2] != "+inf"]
        op = rng.choice(BINARY + UNARY)
        v = _value(rng, kind)

        def case(P: Any) -> Any:
            a = _interval(P, rng, kind, _resolve(P, sa))
            b = _interval(P, rng, kind, _resolve(P, sb))
            if op in UNARY:
                return op(a)
            return (op(a, b), v in a)
        _both(case)


@pytest.mark.parametrize("seed", SEEDS)
def test_intervaldict_sequences(seed: int) -> None:
    rng = random.Random(1000 + seed)
    steps = []
    for _ in range(rng.randint(1, 25)):
        script = _script(rng, "int")
        steps.append((rng.choice(["set", "del", "update"]), script, rng.choice("abcd")))
    probes = [_value(rng, "int") for _ in range(8)]

    def case(P: Any) -> Any:
        d = P.IntervalDict()
        for action, script, value in steps:
            key = _interval(P, rng, "int", _resolve(P, script))
            if action == "set":
                d[key] = value
            elif action == "del":
                del d[key]
            else:
                d.update([(key, value), (P.singleton(0), value)])
        return (d, [d.get(p, None) for p in probes], d.domain(), d.find("a"), len(d))
    _both(case)
