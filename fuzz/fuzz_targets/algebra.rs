//! Decodes bytes into small intervals with i64 bounds (both infinities and non-`Bound` sides
//! included) and checks the laws of the core: normal form, union commutes, intersection is a
//! subset, double complement, `a - b == a & ~b`, and value containment against a linear scan.
#![no_main]

use libfuzzer_sys::fuzz_target;
use spanwise_core::*;
use std::convert::Infallible;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum B {
    NInf,
    V(i64),
    PInf,
}

type A = Atomic<B, u8>;

struct O;

impl Order<B, u8> for O {
    type Error = Infallible;
    fn lt(&self, a: &B, b: &B) -> Result<bool, Infallible> {
        Ok(a < b)
    }
    fn eq(&self, a: &B, b: &B) -> Result<bool, Infallible> {
        Ok(a == b)
    }
    fn is_pinf(&self, b: &B) -> Result<bool, Infallible> {
        Ok(*b == B::PInf)
    }
    fn is_ninf(&self, b: &B) -> Result<bool, Infallible> {
        Ok(*b == B::NInf)
    }
    fn pinf(&self) -> B {
        B::PInf
    }
    fn ninf(&self) -> B {
        B::NInf
    }
    fn invert_other(&self, s: &u8) -> Result<Side<u8>, Infallible> {
        Ok(Side::Other(!*s))
    }
    fn other_side_eq(&self, a: &Side<u8>, b: &Side<u8>) -> Result<bool, Infallible> {
        Ok(a == b)
    }
}

fn bound(byte: u8) -> B {
    match byte % 19 {
        0 => B::NInf,
        18 => B::PInf,
        v => B::V(i64::from(v) - 9),
    }
}

/// Returns the interval and whether every side is a `Bound` (the set laws need that).
fn decode(bytes: &mut impl Iterator<Item = u8>, others: bool) -> (Vec<A>, bool) {
    let n = bytes.next().unwrap_or(0) % 5;
    let mut pieces = Vec::new();
    let mut bounds_only = true;
    for _ in 0..n {
        let flags = bytes.next().unwrap_or(0);
        let side = |bit: u8| match (flags >> bit) & 3 {
            3 if others => Side::Other(flags),
            x if x % 2 == 0 => Side::Closed,
            _ => Side::Open,
        };
        let (l, r) = (side(0), side(2));
        bounds_only &= !matches!(l, Side::Other(_)) && !matches!(r, Side::Other(_));
        let lo = bound(bytes.next().unwrap_or(0));
        let hi = bound(bytes.next().unwrap_or(0));
        if let Some(a) = plain_from_atomic(&O, Atomic::new(l, lo, hi, r)).unwrap() {
            pieces.push(a);
        }
    }
    (normalize(&O, &PlainHooks, pieces).unwrap(), bounds_only)
}

fn member(atoms: &[A], p: B) -> bool {
    atoms.iter().any(|a| {
        (a.lower < p || (a.lower == p && a.left.is_closed()))
            && (p < a.upper || (p == a.upper && a.right.is_closed()))
    })
}

fn probes() -> impl Iterator<Item = B> {
    [B::NInf, B::PInf].into_iter().chain((-10..=10).map(B::V))
}

fn normal(atoms: &[A]) -> bool {
    atoms
        .windows(2)
        .all(|w| w[0].lower <= w[1].lower && !plain_mergeable(&O, &w[0], &w[1]).unwrap())
        && atoms.iter().all(|a| {
            a.lower < a.upper || (a.lower == a.upper && a.left.is_closed() && a.right.is_closed())
        })
}

fuzz_target!(|data: &[u8]| {
    let others = data.first().is_some_and(|b| b & 1 == 1);
    let mut it = data.iter().copied().skip(1);
    let (a, a_plain) = decode(&mut it, others);
    let (b, b_plain) = decode(&mut it, others);
    let u = union(&O, &PlainHooks, &a, &b).unwrap();
    let i = intersection(&O, &PlainHooks, &a, &b, true).unwrap();
    let c = complement(&O, &PlainHooks, &a).unwrap();
    let d = difference(&O, &PlainHooks, &PlainHooks, &a, &b, true).unwrap();
    for x in [&a, &b, &u, &i, &c, &d] {
        assert!(normal(x));
    }
    assert_eq!(i, intersection(&O, &PlainHooks, &a, &b, false).unwrap());
    let nb = complement(&O, &PlainHooks, &b).unwrap();
    assert_eq!(d, intersection(&O, &PlainHooks, &a, &nb, false).unwrap());
    let ba = union(&O, &PlainHooks, &b, &a).unwrap();
    for p in probes() {
        assert_eq!(contains_value(&O, &a, &p).unwrap(), member(&a, p));
        assert_eq!(member(&u, p), member(&ba, p));
        if a_plain && b_plain {
            // With a non-`Bound` side the specified tie rule ("closed unless either is
            // OPEN") can close an end that was neither, so the set laws need Bound sides.
            assert!(!member(&i, p) || member(&a, p));
            let cc = complement(&O, &PlainHooks, &c).unwrap();
            assert_eq!(member(&cc, p), member(&a, p));
            assert_eq!(member(&u, p), member(&a, p) || member(&b, p));
            assert_eq!(member(&i, p), member(&a, p) && member(&b, p));
        }
    }
});
