//! Worked examples from the specification (02-semantics.md, 02b, 05-edge-cases.md).

mod common;

use common::*;
use spanwise_core::*;

const C: Side<u8> = Side::Closed;
const O: Side<u8> = Side::Open;

fn at(l: Side<u8>, lo: i64, hi: i64, r: Side<u8>) -> A {
    Atomic::new(l, bound(lo), bound(hi), r)
}

fn iv(xs: &[A]) -> Vec<A> {
    let pieces: Vec<A> = xs
        .iter()
        .cloned()
        .filter_map(|a| plain_from_atomic(&TO, a).unwrap())
        .collect();
    normalize(&TO, &PlainHooks, pieces).unwrap()
}

#[test]
fn unions() {
    assert_eq!(iv(&[at(C, 0, 1, C), at(C, 1, 2, C)]), iv(&[at(C, 0, 2, C)]));
    assert_eq!(iv(&[at(C, 0, 1, O), at(O, 1, 2, C)]).len(), 2);
    assert_eq!(
        iv(&[at(O, 0, 1, O), at(C, 1, 1, C), at(O, 1, 2, O)]),
        iv(&[at(O, 0, 2, O)])
    );
    assert_eq!(iv(&[at(O, 0, 1, O), at(C, 0, 0, C)]), iv(&[at(C, 0, 1, O)]));
    assert_eq!(iv(&[at(C, 0, 0, C), at(C, 1, 1, C)]).len(), 2);
}

#[test]
fn infinities_open_and_empties() {
    assert_eq!(
        iv(&[at(C, i64::MIN, i64::MAX, C)]),
        vec![at(O, i64::MIN, i64::MAX, O)]
    );
    assert!(iv(&[at(C, i64::MAX, i64::MAX, C)]).is_empty());
    assert!(iv(&[at(C, 2, 1, C)]).is_empty());
    assert!(iv(&[at(C, 1, 1, O)]).is_empty());
    assert!(iv(&[at(Side::Other(5), 1, 1, C)]).is_empty());
}

#[test]
fn intersections_and_differences() {
    let i = |a: &[A], b: &[A]| intersection(&TO, &PlainHooks, &iv(a), &iv(b), true).unwrap();
    assert_eq!(
        i(&[at(C, 0, 2, C)], &[at(C, 2, 3, C)]),
        iv(&[at(C, 2, 2, C)])
    );
    assert!(i(&[at(C, 0, 2, O)], &[at(C, 2, 3, C)]).is_empty());
    assert_eq!(
        i(&[at(C, 0, 4, C)], &[at(O, 2, 3, O)]),
        iv(&[at(O, 2, 3, O)])
    );
    let d = difference(
        &TO,
        &PlainHooks,
        &PlainHooks,
        &iv(&[at(C, 0, 2, C)]),
        &iv(&[at(O, 0, 2, O)]),
        true,
    )
    .unwrap();
    assert_eq!(d, iv(&[at(C, 0, 0, C), at(C, 2, 2, C)]));
    let d = difference(
        &TO,
        &PlainHooks,
        &PlainHooks,
        &iv(&[at(C, 0, 4, C)]),
        &iv(&[at(C, 1, 2, C)]),
        true,
    )
    .unwrap();
    assert_eq!(d, iv(&[at(C, 0, 1, O), at(O, 2, 4, C)]));
}

#[test]
fn complements() {
    let c = |a: &[A]| complement(&TO, &PlainHooks, &iv(a)).unwrap();
    assert_eq!(
        c(&[at(C, 0, 0, C)]),
        iv(&[at(O, i64::MIN, 0, O), at(O, 0, i64::MAX, O)])
    );
    assert_eq!(c(&[]), iv(&[at(O, i64::MIN, i64::MAX, O)]));
    assert!(c(&[at(O, i64::MIN, i64::MAX, O)]).is_empty());
    assert_eq!(c(&[at(C, 0, i64::MAX, C)]), iv(&[at(O, i64::MIN, 0, O)]));
}

#[test]
fn other_sides_are_kept_and_inverted() {
    let x = iv(&[at(Side::Other(4), 0, 3, C)]);
    assert_eq!(x[0].left, Side::Other(4));
    let c = complement(&TO, &PlainHooks, &x).unwrap();
    assert_eq!(c[0].right, Side::Other(!4));
}

#[test]
fn comparisons() {
    let e = |a: &[A]| iv(a);
    let cmp = |op, a: &[A], b: &[A]| {
        let (a, b) = (e(a), e(b));
        compare(&TO, op, Ends::of(&a), Ends::of(&b)).unwrap()
    };
    assert!(!cmp(Cmp::Lt, &[at(C, 0, 1, C)], &[at(C, 1, 2, C)]));
    assert!(cmp(Cmp::Lt, &[at(C, 0, 1, O)], &[at(C, 1, 2, C)]));
    assert!(cmp(Cmp::Le, &[at(C, 0, 2, C)], &[at(C, 1, 3, C)]));
    assert!(!cmp(Cmp::Gt, &[at(C, 0, 4, C)], &[at(C, 1, 2, C)]));
    assert!(cmp(Cmp::Ge, &[at(C, 1, 2, C)], &[at(C, 0, 4, C)]));
    assert!(!cmp(Cmp::Lt, &[], &[at(C, 0, 1, C)]));
    let a = e(&[at(C, 0, 1, C)]);
    assert!(compare_value(&TO, Cmp::Le, Ends::of(&a), &bound(1)).unwrap());
    assert!(!compare_value(&TO, Cmp::Lt, Ends::of(&a), &bound(1)).unwrap());
}

#[test]
fn discrete_examples() {
    let d = |xs: &[A]| {
        let mut p = Vec::new();
        for a in xs {
            Discrete
                .from_atomic(&TO, a.clone())
                .unwrap()
                .push_into(&mut p);
        }
        normalize(&TO, &Discrete, p).unwrap()
    };
    assert!(d(&[at(O, 0, 1, O)]).is_empty());
    assert_eq!(d(&[at(C, 0, 0, C), at(C, 1, 1, C)]), d(&[at(C, 0, 1, C)]));
    let c = complement(&TO, &Discrete, &d(&[at(C, 0, 3, C)])).unwrap();
    assert_eq!(c, vec![at(O, i64::MIN, -1, C), at(C, 4, i64::MAX, O)]);
}
