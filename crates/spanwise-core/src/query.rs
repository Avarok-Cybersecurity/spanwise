//! Containment of values, equality, and the "entirely left/right of" comparisons
//! (02-semantics.md §9, 02b-semantics-compare.md).

use crate::atomic::{Atomic, Order, Side};
use crate::sort::{lower_admits, partition_point, upper_admits};

/// Index of the atomic containing `v`, found by binary search on the lower ends.
pub fn locate<B, S, O: Order<B, S>>(
    o: &O,
    atoms: &[Atomic<B, S>],
    v: &B,
) -> Result<Option<usize>, O::Error> {
    let n = partition_point(atoms, |p| lower_admits(o, p, v))?;
    if n == 0 {
        return Ok(None);
    }
    Ok(if upper_admits(o, &atoms[n - 1], v)? {
        Some(n - 1)
    } else {
        None
    })
}

/// `v in atoms`.
pub fn contains_value<B, S, O: Order<B, S>>(
    o: &O,
    atoms: &[Atomic<B, S>],
    v: &B,
) -> Result<bool, O::Error> {
    Ok(locate(o, atoms, v)?.is_some())
}

/// `a == b`: same length and every field equal.
pub fn equal<B, S, O: Order<B, S>>(
    o: &O,
    a: &[Atomic<B, S>],
    b: &[Atomic<B, S>],
) -> Result<bool, O::Error> {
    if a.len() != b.len() {
        return Ok(false);
    }
    for (x, y) in a.iter().zip(b) {
        if !(o.side_eq(&x.left, &y.left)?
            && o.eq(&x.lower, &y.lower)?
            && o.eq(&x.upper, &y.upper)?
            && o.side_eq(&x.right, &y.right)?)
        {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The four comparison operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmp {
    Lt,
    Le,
    Gt,
    Ge,
}

/// The enclosure ends of a non-empty interval, as seen by the comparisons.
pub struct Ends<'a, B, S> {
    pub left: &'a Side<S>,
    pub lower: &'a B,
    pub upper: &'a B,
    pub right: &'a Side<S>,
}

impl<'a, B, S> Ends<'a, B, S> {
    /// `None` for the empty interval.
    pub fn of(atoms: &'a [Atomic<B, S>]) -> Option<Self> {
        let (first, last) = (atoms.first()?, atoms.last()?);
        Some(Ends {
            left: &first.left,
            lower: &first.lower,
            upper: &last.upper,
            right: &last.right,
        })
    }
}

/// Interval vs interval; `false` whenever either side is empty.
pub fn compare<B, S, O: Order<B, S>>(
    o: &O,
    op: Cmp,
    a: Option<Ends<'_, B, S>>,
    b: Option<Ends<'_, B, S>>,
) -> Result<bool, O::Error> {
    let (a, b) = match (a, b) {
        (Some(a), Some(b)) => (a, b),
        _ => return Ok(false),
    };
    Ok(match op {
        Cmp::Lt => {
            o.lt(a.upper, b.lower)?
                || (o.eq(a.upper, b.lower)? && (a.right.is_open() || b.left.is_open()))
        }
        Cmp::Le => {
            o.lt(a.upper, b.upper)?
                || (o.eq(a.upper, b.upper)? && (a.right.is_open() || b.right.is_closed()))
        }
        Cmp::Gt => {
            o.lt(b.upper, a.lower)?
                || (o.eq(a.lower, b.upper)? && (a.left.is_open() || b.right.is_open()))
        }
        Cmp::Ge => {
            o.lt(b.lower, a.lower)?
                || (o.eq(a.lower, b.lower)? && (a.left.is_open() || b.left.is_closed()))
        }
    })
}

/// Interval vs value (the deprecated form); `false` for the empty interval.
pub fn compare_value<B, S, O: Order<B, S>>(
    o: &O,
    op: Cmp,
    a: Option<Ends<'_, B, S>>,
    v: &B,
) -> Result<bool, O::Error> {
    let a = match a {
        Some(a) => a,
        None => return Ok(false),
    };
    Ok(match op {
        Cmp::Lt => o.lt(a.upper, v)? || (o.eq(a.upper, v)? && a.right.is_open()),
        Cmp::Le => o.lt(a.upper, v)? || o.eq(a.upper, v)?,
        Cmp::Gt => o.lt(v, a.lower)? || (o.eq(a.lower, v)? && a.left.is_open()),
        Cmp::Ge => o.lt(v, a.lower)? || o.eq(a.lower, v)?,
    })
}
