//! A test bound type on i64 with the two infinities, a test `Order`, a discrete test hook, and a
//! naive point-set model written from the specification.
#![allow(dead_code)]

use spanwise_core::{plain_from_atomic, plain_mergeable, Atomic, Hooks, Order, Pieces, Side};
use std::convert::Infallible;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TB {
    NInf,
    V(i64),
    PInf,
}

pub type A = Atomic<TB, u8>;

pub struct TO;

impl Order<TB, u8> for TO {
    type Error = Infallible;
    fn lt(&self, a: &TB, b: &TB) -> Result<bool, Infallible> {
        Ok(a < b)
    }
    fn eq(&self, a: &TB, b: &TB) -> Result<bool, Infallible> {
        Ok(a == b)
    }
    fn is_pinf(&self, b: &TB) -> Result<bool, Infallible> {
        Ok(*b == TB::PInf)
    }
    fn is_ninf(&self, b: &TB) -> Result<bool, Infallible> {
        Ok(*b == TB::NInf)
    }
    fn pinf(&self) -> TB {
        TB::PInf
    }
    fn ninf(&self) -> TB {
        TB::NInf
    }
    fn invert_other(&self, s: &u8) -> Result<Side<u8>, Infallible> {
        Ok(Side::Other(!*s))
    }
    fn other_side_eq(&self, a: &Side<u8>, b: &Side<u8>) -> Result<bool, Infallible> {
        Ok(a == b)
    }
}

/// `AbstractDiscreteInterval` with `_step = 1`, as described in 01d.
pub struct Discrete;

impl Hooks<TB, u8, TO> for Discrete {
    fn from_atomic(&self, o: &TO, mut a: A) -> Result<Pieces<TB, u8>, Infallible> {
        if let (Side::Open, TB::V(v)) = (&a.left, a.lower) {
            a.left = Side::Closed;
            a.lower = TB::V(v + 1);
        }
        if let (Side::Open, TB::V(v)) = (&a.right, a.upper) {
            a.right = Side::Closed;
            a.upper = TB::V(v - 1);
        }
        Ok(match plain_from_atomic(o, a)? {
            Some(a) => Pieces::One(a),
            None => Pieces::Empty,
        })
    }
    fn mergeable(&self, o: &TO, a: &A, b: &A) -> Result<bool, Infallible> {
        if plain_mergeable(o, a, b)? {
            return Ok(true);
        }
        let (f, s) = if a.lower <= b.lower { (a, b) } else { (b, a) };
        Ok(match (f.upper, s.lower) {
            (TB::V(u), TB::V(l)) => f.right.is_closed() && s.left.is_closed() && u + 1 == l,
            _ => false,
        })
    }
}

pub fn side(code: u8) -> Side<u8> {
    match code % 3 {
        0 => Side::Closed,
        1 => Side::Open,
        _ => Side::Other(code),
    }
}

pub fn bound(v: i64) -> TB {
    match v {
        i64::MIN => TB::NInf,
        i64::MAX => TB::PInf,
        v => TB::V(v),
    }
}

/// Probe points: every half-integer in `[-LIM, LIM]` (doubled coordinates) and both infinities.
pub const LIM: i64 = 12;

pub fn probes() -> Vec<TB> {
    let mut v = vec![TB::NInf, TB::PInf];
    v.extend((-2 * LIM..=2 * LIM).map(TB::V));
    v
}

/// Naive membership straight from the specification (bounds are doubled coordinates).
pub fn member(atoms: &[A], p: TB) -> bool {
    atoms.iter().any(|a| {
        (a.lower < p || (a.lower == p && a.left.is_closed()))
            && (p < a.upper || (p == a.upper && a.right.is_closed()))
    })
}

/// The normal-form invariants of a stored interval under the plain rules.
pub fn normal_form(atoms: &[A]) -> bool {
    let o = TO;
    let nonempty = atoms.iter().all(|a| {
        a.lower < a.upper || (a.lower == a.upper && a.left.is_closed() && a.right.is_closed())
    });
    let sorted = atoms.windows(2).all(|w| w[0].lower <= w[1].lower);
    let apart = atoms
        .windows(2)
        .all(|w| !plain_mergeable(&o, &w[0], &w[1]).unwrap());
    let inf_open = atoms.iter().all(|a| {
        (a.lower != TB::NInf || a.left.is_open()) && (a.upper != TB::PInf || a.right.is_open())
    });
    nonempty && sorted && apart && inf_open
}
