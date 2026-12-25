//! Ordering helpers with fallible comparisons: the atomic sort key, a stable merge sort and a
//! fallible partition point.

use crate::atomic::{Atomic, Order};
use alloc::vec::Vec;

/// Sort key `(lower, CLOSED before anything else)`: is `a` strictly before `b`?
pub fn key_lt<B, S, O: Order<B, S>>(
    o: &O,
    a: &Atomic<B, S>,
    b: &Atomic<B, S>,
) -> Result<bool, O::Error> {
    if o.lt(&a.lower, &b.lower)? {
        return Ok(true);
    }
    Ok(a.left.is_closed() && !b.left.is_closed() && o.eq(&a.lower, &b.lower)?)
}

/// Does the lower end of `p` admit the value `v` (`p.lower < v` or equal and closed)?
pub fn lower_admits<B, S, O: Order<B, S>>(
    o: &O,
    p: &Atomic<B, S>,
    v: &B,
) -> Result<bool, O::Error> {
    Ok(o.lt(&p.lower, v)? || (o.eq(&p.lower, v)? && p.left.is_closed()))
}

/// Does the upper end of `p` admit the value `v` (`v < p.upper` or equal and closed)?
pub fn upper_admits<B, S, O: Order<B, S>>(
    o: &O,
    p: &Atomic<B, S>,
    v: &B,
) -> Result<bool, O::Error> {
    Ok(o.lt(v, &p.upper)? || (o.eq(v, &p.upper)? && p.right.is_closed()))
}

/// First index in `v[lo..hi]` for which `pred` is false, assuming `pred` is true then false.
pub fn partition_point<T, E>(
    v: &[T],
    mut pred: impl FnMut(&T) -> Result<bool, E>,
) -> Result<usize, E> {
    let (mut lo, mut hi) = (0usize, v.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if pred(&v[mid])? {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    Ok(lo)
}

/// Stable sort with a fallible strict-weak `lt`. Already sorted input costs `n - 1` calls.
pub fn stable_sort<T, E>(
    v: Vec<T>,
    mut lt: impl FnMut(&T, &T) -> Result<bool, E>,
) -> Result<Vec<T>, E> {
    let n = v.len();
    let mut sorted = true;
    for i in 1..n {
        if lt(&v[i], &v[i - 1])? {
            sorted = false;
            break;
        }
    }
    if sorted {
        return Ok(v);
    }
    let mut idx: Vec<usize> = (0..n).collect();
    let mut buf: Vec<usize> = idx.clone();
    merge_sort(&v, &mut idx, &mut buf, &mut lt)?;
    let mut slots: Vec<Option<T>> = v.into_iter().map(Some).collect();
    Ok(idx
        .into_iter()
        .map(|i| slots[i].take().expect("each index appears once"))
        .collect())
}

fn merge_sort<T, E>(
    v: &[T],
    idx: &mut [usize],
    buf: &mut [usize],
    lt: &mut impl FnMut(&T, &T) -> Result<bool, E>,
) -> Result<(), E> {
    let n = idx.len();
    if n < 2 {
        return Ok(());
    }
    let mid = n / 2;
    {
        let (il, ir) = idx.split_at_mut(mid);
        let (bl, br) = buf.split_at_mut(mid);
        merge_sort(v, il, bl, lt)?;
        merge_sort(v, ir, br, lt)?;
    }
    buf[..n].copy_from_slice(idx);
    let (left, right) = buf[..n].split_at(mid);
    let (mut i, mut j, mut k) = (0, 0, 0);
    while i < left.len() && j < right.len() {
        // Take from the right run only when strictly smaller: stability.
        if lt(&v[right[j]], &v[left[i]])? {
            idx[k] = right[j];
            j += 1;
        } else {
            idx[k] = left[i];
            i += 1;
        }
        k += 1;
    }
    while i < left.len() {
        idx[k] = left[i];
        i += 1;
        k += 1;
    }
    while j < right.len() {
        idx[k] = right[j];
        j += 1;
        k += 1;
    }
    Ok(())
}
