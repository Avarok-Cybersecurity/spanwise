"""A small reference model of intervals and IntervalDict, written directly from the
specification (02-semantics.md, 03-intervaldict.md). Quadratic and slow on purpose: every
rule is spelled out as written, so the compiled implementation can be compared against it,
including which of several equal bound or value objects survives."""

import functools

import spanwise as P

C, O, INF = P.CLOSED, P.OPEN, P.inf


def from_atomic(left, lower, upper, right):
    if lower == -INF:
        left = O
    if upper == INF:
        right = O
    if lower < upper or (lower == upper and left == C and right == C):
        return [(left, lower, upper, right)]
    return []


def mergeable(a, b):
    if a[1] < b[1] or (a[1] == b[1] and (a[0] == C or b[0] != C)):
        f, s = a, b
    else:
        f, s = b, a
    return s[1] < f[2] or (s[1] == f[2] and (f[3] == C or s[0] == C))


def _key_cmp(a, b):
    if a[1] < b[1] or (a[1] == b[1] and a[0] == C and b[0] != C):
        return -1
    if b[1] < a[1] or (a[1] == b[1] and b[0] == C and a[0] != C):
        return 1
    return 0


def normalize(atoms):
    atoms = sorted(atoms, key=functools.cmp_to_key(_key_cmp))
    out = []
    for n in atoms:
        if out and mergeable(out[-1], n):
            left, lower, upper, right = out[-1]
            if n[2] > upper:
                upper, right = n[2], n[3]
            elif n[2] == upper:
                right = C if (right == C or n[3] == C) else O
            out[-1] = (left, lower, upper, right)
        else:
            out.append(n)
    return out


def union(a, b):
    return normalize(list(a) + list(b))


def intersection(a, b):
    pieces = []
    for x in a:
        for y in b:
            if x[1] < y[1]:
                left, lower = y[0], y[1]
            elif x[1] == y[1]:
                left, lower = (O if O in (x[0], y[0]) else C), x[1]
            else:
                left, lower = x[0], x[1]
            if y[2] < x[2]:
                upper, right = y[2], y[3]
            elif x[2] == y[2]:
                upper, right = x[2], (O if O in (x[3], y[3]) else C)
            else:
                upper, right = x[2], x[3]
            pieces += from_atomic(left, lower, upper, right)
    return normalize(pieces)


def complement(a):
    if not a:
        return from_atomic(O, -INF, INF, O)
    pieces, prev = [], (O, -INF)
    for p in a:
        pieces += from_atomic(prev[0], prev[1], p[1], ~p[0])
        prev = (~p[3], p[2])
    pieces += from_atomic(prev[0], prev[1], INF, O)
    return normalize(pieces)


def difference(a, b):
    return intersection(a, complement(b))


def contains(a, v):
    return any(
        (p[1] < v or (p[1] == v and p[0] == C)) and (v < p[2] or (v == p[2] and p[3] == C))
        for p in a
    )


def text(a):
    if not a:
        return "()"
    parts = []
    for left, lower, upper, right in a:
        body = repr(lower) if lower == upper else "{!r},{!r}".format(lower, upper)
        parts.append(("[" if left == C else "(") + body + ("]" if right == C else ")"))
    return " | ".join(parts)


class Dict:
    """Entries [atoms, value] with pairwise unequal values, kept in key order."""

    def __init__(self):
        self.entries = []

    def _sort(self):
        self.entries.sort(key=functools.cmp_to_key(lambda x, y: _key_cmp(x[0][0], y[0][0])))

    def assign(self, key, value):
        if not key:
            return
        match = next((e for e in self.entries if e[1] == value), None)
        for e in self.entries:
            e[0] = difference(e[0], key)
        if match is not None:
            match[0] = union(match[0], key)
        else:
            self.entries.append([list(key), value])
        self.entries = [e for e in self.entries if e[0]]
        self._sort()

    def remove(self, key):
        for e in self.entries:
            e[0] = difference(e[0], key)
        self.entries = [e for e in self.entries if e[0]]
        self._sort()

    def update(self, pairs):
        run, value = [], None
        for key, v in pairs:
            if run and value == v:
                run.append(key)
                value = v
                continue
            if run:
                self.assign(normalize([a for k in run for a in k]), value)
            run, value = [key], v
        if run:
            self.assign(normalize([a for k in run for a in k]), value)

    def text(self):
        return "{" + ", ".join("{}: {!r}".format(text(k), v) for k, v in self.entries) + "}"
