//! Property tests: the algorithms against the naive point-set model, the laws of the algebra,
//! and the disjoint fast path against the general one.

mod common;

use common::*;
use proptest::prelude::*;
use spanwise_core::*;

fn raw_bound() -> impl Strategy<Value = i64> {
    prop_oneof![
        1 => Just(i64::MIN),
        1 => Just(i64::MAX),
        12 => -2 * LIM..=2 * LIM,
    ]
}

/// Atomics whose sides may include `Side::Other` (codes 2 and 5).
fn raw_atomic_any() -> impl Strategy<Value = A> {
    (0u8..6, raw_bound(), raw_bound(), 0u8..6)
        .prop_map(|(l, lo, hi, r)| Atomic::new(side(l), bound(lo), bound(hi), side(r)))
}

/// Atomics with `Bound` sides only: the set laws hold only for these, since a non-`Bound`
/// boundary is "not closed" yet inverts to another non-`Bound` object.
fn raw_atomic() -> impl Strategy<Value = A> {
    (0u8..2, raw_bound(), raw_bound(), 0u8..2)
        .prop_map(|(l, lo, hi, r)| Atomic::new(side(l), bound(lo), bound(hi), side(r)))
}

/// An interval built as `Interval(*from_atomic pieces)` with the given hooks.
fn build<H: Hooks<TB, u8, TO>>(h: &H, raw: Vec<A>) -> Vec<A> {
    let mut pieces = Vec::new();
    for a in raw {
        h.from_atomic(&TO, a).unwrap().push_into(&mut pieces);
    }
    normalize(&TO, h, pieces).unwrap()
}

fn interval() -> impl Strategy<Value = Vec<A>> {
    proptest::collection::vec(raw_atomic(), 0..6).prop_map(|raw| build(&PlainHooks, raw))
}

fn interval_any() -> impl Strategy<Value = Vec<A>> {
    proptest::collection::vec(raw_atomic_any(), 0..6).prop_map(|raw| build(&PlainHooks, raw))
}

fn same_set(a: &[A], b: &[A]) -> bool {
    probes().into_iter().all(|p| member(a, p) == member(b, p))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    #[test]
    fn normalize_keeps_points_and_normal_form(raw in proptest::collection::vec(raw_atomic_any(), 0..8)) {
        let pieces: Vec<A> = raw.iter().cloned()
            .filter_map(|a| plain_from_atomic(&TO, a).unwrap()).collect();
        let n = normalize(&TO, &PlainHooks, pieces.clone()).unwrap();
        prop_assert!(normal_form(&n));
        for p in probes() {
            prop_assert_eq!(member(&n, p), member(&pieces, p));
        }
    }

    #[test]
    fn union_is_or_and_commutes(a in interval(), b in interval()) {
        let u = union(&TO, &PlainHooks, &a, &b).unwrap();
        prop_assert!(normal_form(&u));
        for p in probes() {
            prop_assert_eq!(member(&u, p), member(&a, p) || member(&b, p));
        }
        prop_assert!(same_set(&u, &union(&TO, &PlainHooks, &b, &a).unwrap()));
        let all: Vec<A> = a.iter().chain(b.iter()).cloned().collect();
        prop_assert_eq!(u, normalize(&TO, &PlainHooks, all).unwrap());
    }

    #[test]
    fn intersection_is_and(a in interval(), b in interval()) {
        let i = intersection(&TO, &PlainHooks, &a, &b, false).unwrap();
        prop_assert!(normal_form(&i));
        for p in probes() {
            prop_assert_eq!(member(&i, p), member(&a, p) && member(&b, p));
        }
        prop_assert_eq!(&i, &intersection(&TO, &PlainHooks, &a, &b, true).unwrap());
        let ia = intersection(&TO, &PlainHooks, &i, &a, true).unwrap();
        prop_assert!(equal(&TO, &ia, &i).unwrap());
    }

    #[test]
    fn complement_is_not_and_involutive(a in interval()) {
        let c = complement(&TO, &PlainHooks, &a).unwrap();
        prop_assert!(normal_form(&c));
        for p in probes() {
            let finite = !matches!(p, TB::NInf | TB::PInf);
            prop_assert_eq!(member(&c, p), finite && !member(&a, p));
        }
        let cc = complement(&TO, &PlainHooks, &c).unwrap();
        prop_assert!(same_set(&cc, &a));
    }

    #[test]
    fn difference_is_and_not(a in interval(), b in interval()) {
        let d = difference(&TO, &PlainHooks, &PlainHooks, &a, &b, true).unwrap();
        let nb = complement(&TO, &PlainHooks, &b).unwrap();
        prop_assert_eq!(&d, &intersection(&TO, &PlainHooks, &a, &nb, false).unwrap());
        for p in probes() {
            prop_assert_eq!(member(&d, p), member(&a, p) && !member(&b, p));
        }
    }

    #[test]
    fn fast_paths_agree_with_general_ones(a in interval_any(), b in interval_any()) {
        let i = intersection(&TO, &PlainHooks, &a, &b, false).unwrap();
        prop_assert!(normal_form(&i));
        prop_assert_eq!(i, intersection(&TO, &PlainHooks, &a, &b, true).unwrap());
        let u = union(&TO, &PlainHooks, &a, &b).unwrap();
        prop_assert!(normal_form(&u));
        let all: Vec<A> = a.iter().chain(b.iter()).cloned().collect();
        prop_assert_eq!(u, normalize(&TO, &PlainHooks, all).unwrap());
        prop_assert!(normal_form(&complement(&TO, &PlainHooks, &a).unwrap()));
    }

    #[test]
    fn containment_agrees_with_scan(a in interval_any()) {
        for p in probes() {
            prop_assert_eq!(contains_value(&TO, &a, &p).unwrap(), member(&a, p));
        }
    }

    #[test]
    fn index_point_lookup_agrees(a in interval_any(), b in interval()) {
        let b = difference(&TO, &PlainHooks, &PlainHooks, &b, &a, true).unwrap();
        let tagged: Vec<(A, u32)> = a.iter().map(|x| (x.clone(), 0))
            .chain(b.iter().map(|x| (x.clone(), 1))).collect();
        let idx = SlotIndex::build(&TO, tagged).unwrap();
        for p in probes() {
            let want = if member(&a, p) { Some(0) } else if member(&b, p) { Some(1) } else { None };
            prop_assert_eq!(idx.point(&TO, &p).unwrap(), want);
        }
    }

    #[test]
    fn discrete_hooks_merge_neighbours(raw in proptest::collection::vec(raw_atomic(), 0..6)) {
        let d = build(&Discrete, raw);
        for w in d.windows(2) {
            prop_assert!(!Discrete.mergeable(&TO, &w[0], &w[1]).unwrap());
        }
        let c = complement(&TO, &Discrete, &d).unwrap();
        let back = complement(&TO, &Discrete, &c).unwrap();
        prop_assert!(same_set(&back, &d));
    }
}
