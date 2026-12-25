//! Normalisation and the set operations (02-semantics.md §3-6).

use crate::atomic::{Atomic, Hooks, Order, Side};
use crate::sort::{key_lt, partition_point, stable_sort};
use alloc::vec::Vec;

/// Atomics as stored in an interval: sorted, non-empty, pairwise non-mergeable.
pub type Atoms<B, S> = Vec<Atomic<B, S>>;

/// Stable sort by `(lower, CLOSED first)`, then the merging sweep.
pub fn normalize<B: Clone, S: Clone, O: Order<B, S>, H: Hooks<B, S, O>>(
    o: &O,
    h: &H,
    atoms: Atoms<B, S>,
) -> Result<Atoms<B, S>, O::Error> {
    let sorted = stable_sort(atoms, |a, b| key_lt(o, a, b))?;
    sweep(o, h, sorted)
}

/// One pass over key-sorted atomics, merging each into the current one when mergeable.
pub fn sweep<B: Clone, S: Clone, O: Order<B, S>, H: Hooks<B, S, O>>(
    o: &O,
    h: &H,
    sorted: Atoms<B, S>,
) -> Result<Atoms<B, S>, O::Error> {
    let mut out: Atoms<B, S> = Vec::with_capacity(sorted.len());
    let mut it = sorted.into_iter();
    let mut cur = match it.next() {
        Some(a) => a,
        None => return Ok(out),
    };
    for n in it {
        if h.mergeable(o, &cur, &n)? {
            if o.lt(&cur.upper, &n.upper)? {
                cur.upper = n.upper;
                cur.right = n.right;
            } else if o.eq(&n.upper, &cur.upper)? {
                cur.right = if cur.right.is_closed() || n.right.is_closed() {
                    Side::Closed
                } else {
                    Side::Open
                };
            }
        } else {
            out.push(core::mem::replace(&mut cur, n));
        }
    }
    out.push(cur);
    Ok(out)
}

/// `a | b`: merge of two key-sorted runs (`a` first on ties), then the sweep.
pub fn union<B: Clone, S: Clone, O: Order<B, S>, H: Hooks<B, S, O>>(
    o: &O,
    h: &H,
    a: &[Atomic<B, S>],
    b: &[Atomic<B, S>],
) -> Result<Atoms<B, S>, O::Error> {
    let mut merged = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if key_lt(o, &b[j], &a[i])? {
            merged.push(b[j].clone());
            j += 1;
        } else {
            merged.push(a[i].clone());
            i += 1;
        }
    }
    merged.extend_from_slice(&a[i..]);
    merged.extend_from_slice(&b[j..]);
    sweep(o, h, merged)
}

fn either_open<S>(a: &Side<S>, b: &Side<S>) -> Side<S> {
    if a.is_open() || b.is_open() {
        Side::Open
    } else {
        Side::Closed
    }
}

/// The intersection piece of two atomics that can meet; the left operand wins ties.
fn piece<B: Clone, S: Clone, O: Order<B, S>>(
    o: &O,
    x: &Atomic<B, S>,
    y: &Atomic<B, S>,
) -> Result<Atomic<B, S>, O::Error> {
    let (left, lower) = if o.lt(&x.lower, &y.lower)? {
        (y.left.clone(), y.lower.clone())
    } else if o.eq(&x.lower, &y.lower)? {
        (either_open(&x.left, &y.left), x.lower.clone())
    } else {
        (x.left.clone(), x.lower.clone())
    };
    let (upper, right) = if o.lt(&y.upper, &x.upper)? {
        (y.upper.clone(), y.right.clone())
    } else if o.eq(&x.upper, &y.upper)? {
        (x.upper.clone(), either_open(&x.right, &y.right))
    } else {
        (x.upper.clone(), x.right.clone())
    };
    Ok(Atomic::new(left, lower, upper, right))
}

/// `a & b` with the hooks of `a`'s class. `disjoint` promises both operands are pairwise
/// disjoint (uppers ascending), which lets the sweep skip by binary search.
pub fn intersection<B: Clone, S: Clone, O: Order<B, S>, H: Hooks<B, S, O>>(
    o: &O,
    h: &H,
    a: &[Atomic<B, S>],
    b: &[Atomic<B, S>],
    disjoint: bool,
) -> Result<Atoms<B, S>, O::Error> {
    let mut pieces = Vec::new();
    if a.is_empty() || b.is_empty() {
        return Ok(pieces);
    }
    let mut start = 0;
    let mut end = a.len();
    if disjoint {
        let first = &b[0];
        let last = &b[b.len() - 1];
        start = partition_point(a, |x| o.lt(&x.upper, &first.lower))?;
        end = partition_point(a, |x| Ok(!o.lt(&last.upper, &x.lower)?))?;
    }
    let mut j0 = 0;
    for x in &a[start..end.max(start)] {
        if disjoint {
            j0 += partition_point(&b[j0..], |y| o.lt(&y.upper, &x.lower))?;
        } else {
            while j0 < b.len() && o.lt(&b[j0].upper, &x.lower)? {
                j0 += 1;
            }
        }
        for y in &b[j0..] {
            if o.lt(&x.upper, &y.lower)? {
                break;
            }
            if o.lt(&y.upper, &x.lower)? {
                continue;
            }
            h.from_atomic(o, piece(o, x, y)?)?.push_into(&mut pieces);
        }
    }
    normalize(o, h, pieces)
}

/// `~a` with the hooks of `a`'s class.
pub fn complement<B: Clone, S: Clone, O: Order<B, S>, H: Hooks<B, S, O>>(
    o: &O,
    h: &H,
    a: &[Atomic<B, S>],
) -> Result<Atoms<B, S>, O::Error> {
    let mut pieces = Vec::with_capacity(a.len() + 1);
    let (mut prev_side, mut prev_value) = (Side::Open, o.ninf());
    for p in a {
        let gap = Atomic::new(prev_side, prev_value, p.lower.clone(), o.invert(&p.left)?);
        h.from_atomic(o, gap)?.push_into(&mut pieces);
        prev_side = o.invert(&p.right)?;
        prev_value = p.upper.clone();
    }
    let last = Atomic::new(prev_side, prev_value, o.pinf(), Side::Open);
    h.from_atomic(o, last)?.push_into(&mut pieces);
    normalize(o, h, pieces)
}

/// `a - b`, exactly `a & ~b`: the complement runs with `b`'s hooks, the intersection with
/// `a`'s.
pub fn difference<B: Clone, S: Clone, O: Order<B, S>, HA: Hooks<B, S, O>, HB: Hooks<B, S, O>>(
    o: &O,
    ha: &HA,
    hb: &HB,
    a: &[Atomic<B, S>],
    b: &[Atomic<B, S>],
    disjoint: bool,
) -> Result<Atoms<B, S>, O::Error> {
    let nb = complement(o, hb, b)?;
    intersection(o, ha, a, &nb, disjoint)
}
