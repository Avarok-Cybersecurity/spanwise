# 02 — Semantics: normalisation and set operations

Every model below was checked black-box against portion 2.6.4 on thousands of random
cases (lab scripts `hyp_merge.py`, `hyp_replace.py`, `hyp_pred.py`: 5,000–20,000 cases
each, 0 mismatches), including **which of several equal-but-distinct bound objects
survives** (checked with bound objects that compare equal but carry a tag in their repr).
An implementation that follows these rules reproduces portion's reprs exactly.

Notation: an atomic is `(left, lower, upper, right)`; `C`/`O` = `CLOSED`/`OPEN`;
comparisons are Python's on the bound objects (and portion's infinities).

## 1. Atomic intervals and emptiness

An atomic built by `from_atomic` first opens infinite ends (`lower == -inf` → `left = O`,
`upper == inf` → `right = O`), then is non-empty iff `lower < upper` or
(`lower == upper` and `left == C` and `right == C`). Empty atomics are never stored; the
empty interval holds zero atomics, and its `left/lower/upper/right` are
`O, +inf, -inf, O` by convention. All empty intervals are equal to each other and hash
equal (`hash((P.inf, -P.inf))`).

## 2. Mergeability (`Interval._mergeable(a, b)`)

Order the two atomics: `f` is the one with the smaller lower bound, ties broken by
`f.left == C` (if `a.lower == b.lower` and both lefts are equal, `f = a`). Then

> mergeable ⇔ `s.lower < f.upper`, or (`s.lower == f.upper` and (`f.right == C` or
> `s.left == C`)).

So `[1,2]` and `[2,3]` merge, `[1,2)` and `[2,3]` merge (adjacent), `[1,2]` and `(2,3]`
merge, but `[1,2)` and `(2,3]` do not (the point 2 is missing). The relation is symmetric.
`AbstractDiscreteInterval` extends it (01d).

## 3. Normalisation (`Interval(*intervals)`, hence `|`)

1. Collect the atomics of all arguments in argument order (each argument's atomics in
   its own sorted order); drop empty ones.
2. **Stable** sort by `(lower, left)` where for equal lowers `C` sorts before `O`.
   Equal keys keep collection order.
3. Sweep: keep a current atomic `cur` (initially the first). For each next atomic `n`: if
   `type(self)._mergeable(cur, n)`: extend `cur` — if `n.upper > cur.upper`, take
   `n.upper` and `n.right`; if `n.upper == cur.upper`, keep `cur.upper` (the object) and
   set `right = C` if either right is `C`, else `O`; otherwise keep `cur`'s upper. `cur`'s
   `left`/`lower` never change. If not mergeable: emit `cur`, `cur = n`.
4. The result is the emitted list (sorted, pairwise non-mergeable).

`a | b` is `type(a)(a, b)`: atomics of `a` are collected before those of `b`, so on ties
`a`'s bound objects win: `P.closed(0,1) | P.closed(0.0,1.0)` → `[0,1]`,
`P.closed(0.0,1.0) | P.closed(0,1)` → `[0.0,1.0]`. Examples: `P.closed(1,2) | P.closed(3,4)
| P.closed(2,3)` → `[1,4]`; `P.closedopen(0,1) | P.openclosed(1,2)` → `[0,1) | (1,2]`;
`P.open(0,1) | P.singleton(1) | P.open(1,2)` → `(0,2)`; `P.open(0,1) | P.singleton(0)` →
`[0,1)`; `P.closed(0,1) | P.closed(2,3)` stays two atomics (no discrete merging).

## 4. Intersection (`a & b`)

For every pair (atomic `x` of `a`, atomic `y` of `b`) build a piece:

- lower: the greater of `x.lower`, `y.lower`; if equal, `x.lower` (the object from `a`)
  with `left = O` if either left is `O`, else `C`; otherwise the bound and boundary of
  the atomic owning the greater lower;
- upper: the lesser of `x.upper`, `y.upper`; if equal, `x.upper` with `right = O` if either
  right is `O`; otherwise the bound and boundary of the atomic owning it;
- piece = `type(a).from_atomic(left, lower, upper, right)` (empty pieces vanish).

The result is the normalised union of all pieces, class `type(a)`. (portion skips pairs
that cannot meet — a performance detail; the hook `from_atomic` is called only for pieces
of overlapping pairs.) `P.closed(0, 2) & P.closed(2, 3)` → `[2]`, `P.closed(0, 4) &
P.open(2, 3)` → `(2,3)`, `P.closedopen(0,1) & P.singleton(1)` → `()`.

## 5. Complement (`~a`)

If `a` is empty: `type(a).from_atomic(O, -inf, inf, O)`, i.e. `(-inf,+inf)`. Otherwise walk
the atomics with `prev = (O, -inf)`; for each atomic `p` emit
`type(a).from_atomic(prev_boundary, prev_value, p.lower, ~p.left)` and set
`prev = (~p.right, p.upper)`; finally emit `from_atomic(prev_boundary, prev_value, inf, O)`.
Normalise the pieces (empty ones vanish). `~P.closed(0, 1)` → `(-inf,0) | (1,+inf)`;
`~P.singleton(0)` → `(-inf,0) | (0,+inf)`; `~P.open(-P.inf, P.inf)` → `()`;
`~P.closed(0, P.inf)` → `(-inf,0)`; `~~x == x` for every `x`.

## 6. Difference (`a - b`)

Exactly `a & ~b` (including bound-object choice and hook calls). `P.closed(0, 4) -
P.closed(1, 2)` → `[0,1) | (2,4]`; `P.closed(0,2) - P.open(0,2)` → `[0] | [2]`.

## 7. `replace(left, lower, upper, right, *, ignore_inf=True)`

Let `e = self.enclosure` (for the empty interval: `O, +inf, -inf, O`). For each of the
four parameters: `None` → `e`'s value; a callable → `f(e_value)`, except that with
`ignore_inf=True` the callable is skipped (value kept) when `e_value` is `inf` or `-inf`;
anything else → itself. Callables are evaluated in the order left, lower, upper, right;
`ignore_inf` only concerns `lower`/`upper` (boundary callables are always called, e.g.
with `OPEN` for an infinite end). Values are not validated (`replace(left=True)` stores
`True`). Let `E = type(self).from_atomic(nl, nlo, nu, nr)`.

- If `self` is atomic (empty included) or `E` is empty: return `E`.
- Else let `R = self & E`. If `R` is empty, return `E`.
- Else return `R | from_atomic(E.left, E.lower, R.lower, C) | from_atomic(C, R.upper,
  E.upper, E.right)` — i.e. the parts of `self` inside the new enclosure, stretched so
  the enclosure is exactly `E`.

Examples: `(P.openclosed(0, 1) | P.closed(5, 10)).replace(P.CLOSED, -1, 8, P.OPEN)` →
`[-1,1] | [5,8)`; `.replace(lower=4)` → `(4,10]`; `(P.closed(0,1) | P.closed(5,10))
.replace(lower=3, upper=4)` → `[3,4]`; `.replace(lower=20)` → `()`;
`P.closedopen(0, P.inf).replace(upper=lambda x: 10)` → `[0,+inf)` and with
`ignore_inf=False` → `[0,10)`; `P.empty().replace(lower=1, upper=2)` → `(1,2)` (the
empty interval's boundaries are `OPEN`); `P.closed(0,1).replace(lower=-P.inf,
left=P.CLOSED)` → `(-inf,1]`.

## 8. `apply(func)` and `iterate`

`apply` = `type(self)(*[convert(func(atom)) for atom in self])` (01-api-interval.md).
Because the union re-normalises, `apply` can merge or reorder atomics:
`(P.openclosed(-P.inf, 0) | P.closed(3, 4) | P.closedopen(8, P.inf)).apply(lambda x:
x.replace(lower=lambda v: v * 2))` → `(-inf,0] | [16,+inf)`.

`iterate` (algorithm in 01b) edge cases: `base` returning `+inf` forward (or `-inf` in
reverse) yields nothing; a later atomic whose `base` result is `-inf` fails with
`TypeError` from `-inf + step`; with `base=lambda x: 0` on a union every atomic restarts
from `0` (`[0,2] | [4,6]`, step 3 → `[0, 6]`), which can be very slow for distant atomics.

## 9. Containment, overlap, adjacency

- `v in x` (value): `True` iff some atomic `p` has (`p.lower < v` or (`p.lower == v` and
  `p.left == C`)) and (`v < p.upper` or (`v == p.upper` and `p.right == C`)). Hence
  `P.inf in P.closed(0, P.inf)` is `False` (infinite ends are open) and nothing is in the
  empty interval. Incomparable values raise `TypeError`.
- `i in x` (interval): `(x & i) == i`. The empty interval is contained in every interval,
  including the empty one; no non-empty interval is in the empty interval.
- `x.overlaps(y)`: `not (x & y).empty` (`P.closed(1,2).overlaps(P.closed(2,3))` is
  `True`, with `P.open(2,3)` `False`; anything with the empty interval is `False`).
- `x.adjacent(y)`: `(x & y).empty and (x | y).atomic`. So the empty interval is adjacent to
  every atomic interval (and to itself); `P.closed(0,1).adjacent(~P.closed(0,1))` is
  `True`; for unions every gap of one must be exactly filled by the other
  (`(P.closed(0, 1) | P.closed(2, 3)).adjacent(P.open(1, 2) | P.open(3, 4))` → `True`).
