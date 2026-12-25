"""The benchmark workloads. Each takes the interval module under test (`spanwise` or `portion`,
which share one interface) and returns (prepare, run): `prepare()` builds the inputs outside the
timed region, `run(inputs)` is the timed operation and returns a result whose repr both libraries
must agree on (bench/run.py checks it before timing anything)."""

import datetime
from typing import Any, Callable, Dict, Tuple

N = 10_000  # atomics in the large intervals
STEPS = 2_000  # incremental updates, IntervalDict assignments
LOOKUPS = 10_000  # point lookups

Prepared = Callable[[], Any]
Timed = Callable[[Any], Any]
Workload = Callable[[Any], Tuple[Prepared, Timed]]


def _atoms(P: Any, n: int = N) -> list:
    return [P.closed(3 * i, 3 * i + 1) for i in range(n)]


def _overlapping(P: Any, n: int = N) -> list:
    return [P.open(3 * i + 0.5, 3 * i + 2.5) for i in range(n)]


def incremental_union(P: Any) -> Tuple[Prepared, Timed]:
    def run(atoms: list) -> Any:
        x = P.empty()
        for a in atoms:
            x = x | a
        return x
    return (lambda: _atoms(P, STEPS)), run


def binop(op: str) -> Workload:
    def workload(P: Any) -> Tuple[Prepared, Timed]:
        def prepare() -> Tuple[Any, Any]:
            return P.Interval(*_atoms(P)), P.Interval(*_overlapping(P))
        ops = {"&": lambda a, b: a & b, "|": lambda a, b: a | b, "-": lambda a, b: a - b}
        return prepare, lambda xy: ops[op](*xy)
    return workload


def complement(P: Any) -> Tuple[Prepared, Timed]:
    return (lambda: P.Interval(*_atoms(P))), (lambda x: ~x)


def build(P: Any) -> Tuple[Prepared, Timed]:
    return (lambda: _atoms(P)), (lambda atoms: P.Interval(*atoms))


def contains(P: Any) -> Tuple[Prepared, Timed]:
    def run(x: Any) -> int:
        return sum(1 for v in range(LOOKUPS) if (v * 3 // 2) in x)
    return (lambda: P.Interval(*_atoms(P))), run


def dates_union(P: Any) -> Tuple[Prepared, Timed]:
    day = datetime.timedelta(days=1)
    start = datetime.date(2000, 1, 1)

    def prepare() -> Tuple[Any, Any]:
        a = P.Interval(*[P.closed(start + 3 * i * day, start + (3 * i + 1) * day) for i in range(N)])
        b = P.Interval(*[P.open(start + (3 * i + 1) * day, start + (3 * i + 3) * day) for i in range(N)])
        return a, b
    return prepare, lambda ab: ab[0] | ab[1]


def idict_build(P: Any) -> Tuple[Prepared, Timed]:
    def run(atoms: list) -> Any:
        d = P.IntervalDict()
        for i, a in enumerate(atoms):
            d[a] = i
        return d
    return (lambda: _atoms(P, STEPS)), run


def idict_get(P: Any) -> Tuple[Prepared, Timed]:
    def prepare() -> Any:
        return P.IntervalDict([(P.closed(2 * i, 2 * i + 1), i) for i in range(STEPS)])

    def run(d: Any) -> int:
        return sum(d.get(v * 2 * STEPS // LOOKUPS, -1) for v in range(LOOKUPS))
    return prepare, run


def from_string(P: Any) -> Tuple[Prepared, Timed]:
    return (lambda: P.to_string(P.Interval(*_atoms(P)))), (lambda s: P.from_string(s, int))


def to_string(P: Any) -> Tuple[Prepared, Timed]:
    return (lambda: P.Interval(*_atoms(P))), (lambda x: P.to_string(x))


def small_ops(P: Any) -> Tuple[Prepared, Timed]:
    def run(_: Any) -> int:
        total = 0
        for i in range(LOOKUPS):
            x = P.closed(i, i + 2) | P.closed(i + 1, i + 3)
            total += len(x & P.open(i + 1, i + 5))
        return total
    return (lambda: None), run


WORKLOADS: Dict[str, Workload] = {
    "incremental-union": incremental_union,
    "intersection": binop("&"),
    "union": binop("|"),
    "difference": binop("-"),
    "complement": complement,
    "build": build,
    "contains": contains,
    "dates-union": dates_union,
    "idict-build": idict_build,
    "idict-get": idict_get,
    "from-string": from_string,
    "to-string": to_string,
    "small-ops": small_ops,
}
NAMES = tuple(WORKLOADS)
