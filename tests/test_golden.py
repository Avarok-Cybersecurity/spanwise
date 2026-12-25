"""Replays every case of docs/spec/golden.jsonl (recorded from portion 2.6.4 on CPython 3.13.3)
with the harness of docs/spec/golden-format.md. No case is skipped."""

import datetime
import itertools
import json
import pathlib
import sys
import warnings

import pytest

import spanwise as P

GOLDEN = pathlib.Path(__file__).resolve().parent.parent / "docs" / "spec" / "golden.jsonl"
CASES = [json.loads(line) for line in GOLDEN.read_text(encoding="utf-8").splitlines() if line]

# The only allowed deviations: case id -> (spanwise's expected repr, reason).
OVERRIDES = {
    "const-03665": ("'0.1.0'", "spanwise reports its own version"),
}

# Cases whose recorded message is written by the interpreter itself and changed after 3.9 (the
# corpus was recorded on 3.13): off 3.13 only the exception type is compared; nothing is skipped.
# Verified: 3.10, 3.11, 3.12 and 3.14 match these messages exactly; 3.9 differs as noted.
INTERPRETER_DEPENDENT = {
    # Python 3.9 names a function without its class in argument errors ("replace() got ...").
    "replace-02556", "replace-02561", "replace-02590", "replace-02596", "replace-02602",
    "replace-02604", "replace-02614", "replace-02627", "replace-02643", "replace-02672",
    "replace-02677", "replace-02704", "replace-02705",
    "idict-04090", "idict-04108", "idict-04110",
    # Python 3.9 says "a string or a number" where 3.10+ says "a string or a real number".
    "const-03641",
}
STRICT = sys.version_info[:2] == (3, 13)


def run(case):
    ns = {"P": P, "datetime": datetime, "islice": itertools.islice}
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        try:
            for stmt in case.get("setup", []):
                exec(stmt, ns)
            value = eval(case["expr"], ns)
            got = {"repr": repr(value), "type": type(value).__name__}
        except Exception as exc:  # noqa: BLE001 - the corpus records every exception
            got = {"raises": {"type": type(exc).__name__, "message": str(exc)}}
    warned = [[w.category.__name__, str(w.message)] for w in caught]
    return got, warned


def test_corpus_size():
    assert len(CASES) == 4297
    assert len({c["id"] for c in CASES}) == len(CASES)
    assert set(OVERRIDES) <= {c["id"] for c in CASES}
    assert INTERPRETER_DEPENDENT <= {c["id"] for c in CASES}


@pytest.mark.parametrize("case", CASES, ids=[c["id"] for c in CASES])
def test_golden(case):
    got, warned = run(case)
    if "raises" in case:
        want = case["raises"]
        assert "raises" in got, got
        assert got["raises"]["type"] == want["type"], got
        exact = want["msg_exact"] and (STRICT or case["id"] not in INTERPRETER_DEPENDENT)
        if exact:
            assert got["raises"]["message"] == want["message"]
    else:
        expected = OVERRIDES.get(case["id"], (case["repr"],))[0]
        assert got.get("repr") == expected, got
        assert got.get("type") == case["type"], got
    assert warned == case.get("warnings", [])
