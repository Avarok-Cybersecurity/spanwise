//! Atomic intervals, boundary sides, and the two traits through which the algorithms reach
//! bound comparison ([`Order`]) and atomic creation/merging ([`Hooks`]).

use alloc::vec::Vec;

/// A boundary: closed, open, or any other object stored as given (the specification keeps
/// non-`Bound` boundaries; rules test `== CLOSED` and `== OPEN` separately).
#[derive(Clone, Debug, PartialEq)]
pub enum Side<S> {
    Closed,
    Open,
    Other(S),
}

impl<S> Side<S> {
    pub fn is_closed(&self) -> bool {
        matches!(self, Side::Closed)
    }

    pub fn is_open(&self) -> bool {
        matches!(self, Side::Open)
    }
}

/// One contiguous interval `(left, lower, upper, right)`.
#[derive(Clone, Debug, PartialEq)]
pub struct Atomic<B, S> {
    pub left: Side<S>,
    pub lower: B,
    pub upper: B,
    pub right: Side<S>,
}

impl<B, S> Atomic<B, S> {
    pub fn new(left: Side<S>, lower: B, upper: B, right: Side<S>) -> Self {
        Atomic {
            left,
            lower,
            upper,
            right,
        }
    }
}

/// What a `from_atomic` hook produced: usually zero or one atomic, possibly several when a
/// subclass hook returns a non-atomic interval.
#[derive(Clone, Debug, PartialEq)]
pub enum Pieces<B, S> {
    Empty,
    One(Atomic<B, S>),
    Many(Vec<Atomic<B, S>>),
}

impl<B, S> Pieces<B, S> {
    pub fn push_into(self, out: &mut Vec<Atomic<B, S>>) {
        match self {
            Pieces::Empty => {}
            Pieces::One(a) => out.push(a),
            Pieces::Many(v) => out.extend(v),
        }
    }

    pub fn into_vec(self) -> Vec<Atomic<B, S>> {
        let mut v = Vec::new();
        self.push_into(&mut v);
        v
    }
}

/// Comparison of bounds and boundary objects. Every method may fail (a Python comparison can
/// raise). The algorithms only ask `<` and `==`.
pub trait Order<B, S> {
    type Error;
    /// `a < b`.
    fn lt(&self, a: &B, b: &B) -> Result<bool, Self::Error>;
    /// `a == b`.
    fn eq(&self, a: &B, b: &B) -> Result<bool, Self::Error>;
    /// `b == +inf`.
    fn is_pinf(&self, b: &B) -> Result<bool, Self::Error>;
    /// `b == -inf`.
    fn is_ninf(&self, b: &B) -> Result<bool, Self::Error>;
    fn pinf(&self) -> B;
    fn ninf(&self) -> B;
    /// `~s` for a non-`Bound` boundary object.
    fn invert_other(&self, s: &S) -> Result<Side<S>, Self::Error>;
    /// `a == b` for boundaries when at least one is `Side::Other`.
    fn other_side_eq(&self, a: &Side<S>, b: &Side<S>) -> Result<bool, Self::Error>;

    /// `~side`.
    fn invert(&self, s: &Side<S>) -> Result<Side<S>, Self::Error> {
        match s {
            Side::Closed => Ok(Side::Open),
            Side::Open => Ok(Side::Closed),
            Side::Other(o) => self.invert_other(o),
        }
    }

    /// `a == b` for boundaries.
    fn side_eq(&self, a: &Side<S>, b: &Side<S>) -> Result<bool, Self::Error> {
        match (a, b) {
            (Side::Closed, Side::Closed) | (Side::Open, Side::Open) => Ok(true),
            (Side::Closed, Side::Open) | (Side::Open, Side::Closed) => Ok(false),
            _ => self.other_side_eq(a, b),
        }
    }
}

/// The two subclass hooks: creating an atomic from loose bounds and deciding mergeability.
pub trait Hooks<B, S, O: Order<B, S>> {
    /// Named after the Python hook it stands for.
    #[allow(clippy::wrong_self_convention)]
    fn from_atomic(&self, o: &O, a: Atomic<B, S>) -> Result<Pieces<B, S>, O::Error>;
    fn mergeable(&self, o: &O, a: &Atomic<B, S>, b: &Atomic<B, S>) -> Result<bool, O::Error>;
}

/// The base rules (02-semantics.md §1-2), with no subclass involved.
#[derive(Clone, Copy, Debug, Default)]
pub struct PlainHooks;

impl<B, S, O: Order<B, S>> Hooks<B, S, O> for PlainHooks {
    fn from_atomic(&self, o: &O, a: Atomic<B, S>) -> Result<Pieces<B, S>, O::Error> {
        Ok(match plain_from_atomic(o, a)? {
            Some(a) => Pieces::One(a),
            None => Pieces::Empty,
        })
    }

    fn mergeable(&self, o: &O, a: &Atomic<B, S>, b: &Atomic<B, S>) -> Result<bool, O::Error> {
        plain_mergeable(o, a, b)
    }
}

/// Opens infinite ends, then keeps the atomic iff it is non-empty.
pub fn plain_from_atomic<B, S, O: Order<B, S>>(
    o: &O,
    mut a: Atomic<B, S>,
) -> Result<Option<Atomic<B, S>>, O::Error> {
    if o.is_ninf(&a.lower)? {
        a.left = Side::Open;
    }
    if o.is_pinf(&a.upper)? {
        a.right = Side::Open;
    }
    let keep = o.lt(&a.lower, &a.upper)?
        || (o.eq(&a.lower, &a.upper)? && a.left.is_closed() && a.right.is_closed());
    Ok(if keep { Some(a) } else { None })
}

/// `first` is the atomic with the smaller lower bound (closed first on ties, `a` on full ties).
pub fn plain_mergeable<B, S, O: Order<B, S>>(
    o: &O,
    a: &Atomic<B, S>,
    b: &Atomic<B, S>,
) -> Result<bool, O::Error> {
    let a_first = if o.lt(&a.lower, &b.lower)? {
        true
    } else if o.eq(&a.lower, &b.lower)? {
        a.left.is_closed() || !b.left.is_closed()
    } else {
        false
    };
    let (f, s) = if a_first { (a, b) } else { (b, a) };
    Ok(o.lt(&s.lower, &f.upper)?
        || (o.eq(&s.lower, &f.upper)? && (f.right.is_closed() || s.left.is_closed())))
}
