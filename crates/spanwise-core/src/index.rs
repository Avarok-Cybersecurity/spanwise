//! The interval-to-slot index behind `IntervalDict`: the atomics of every entry's key, sorted
//! and pairwise disjoint (keys of different entries never overlap), each tagged with the id of
//! the entry that owns it. Point lookup and overlap search are binary searches.

use crate::atomic::{Atomic, Order};
use crate::query::locate;
use crate::sort::{key_lt, partition_point, stable_sort};
use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;

#[derive(Clone, Debug)]
pub struct SlotIndex<B, S> {
    atoms: Vec<Atomic<B, S>>,
    ids: Vec<u32>,
}

impl<B, S> Default for SlotIndex<B, S> {
    fn default() -> Self {
        SlotIndex {
            atoms: Vec::new(),
            ids: Vec::new(),
        }
    }
}

impl<B: Clone, S: Clone> SlotIndex<B, S> {
    /// Builds the index from tagged atomics in any order.
    pub fn build<O: Order<B, S>>(
        o: &O,
        tagged: Vec<(Atomic<B, S>, u32)>,
    ) -> Result<Self, O::Error> {
        let sorted = stable_sort(tagged, |a, b| key_lt(o, &a.0, &b.0))?;
        let (atoms, ids) = sorted.into_iter().unzip();
        Ok(SlotIndex { atoms, ids })
    }

    pub fn len(&self) -> usize {
        self.atoms.len()
    }

    pub fn is_empty(&self) -> bool {
        self.atoms.is_empty()
    }

    pub fn atoms(&self) -> &[Atomic<B, S>] {
        &self.atoms
    }

    pub fn ids(&self) -> &[u32] {
        &self.ids
    }

    /// The entry whose key contains `v`.
    pub fn point<O: Order<B, S>>(&self, o: &O, v: &B) -> Result<Option<u32>, O::Error> {
        Ok(locate(o, &self.atoms, v)?.map(|i| self.ids[i]))
    }

    /// Positions `[a, b)` of the atomics that overlap or touch `[lower, upper]`
    /// (`atom.upper >= lower` and `atom.lower <= upper`).
    pub fn window<O: Order<B, S>>(
        &self,
        o: &O,
        lower: &B,
        upper: &B,
    ) -> Result<(usize, usize), O::Error> {
        let a = partition_point(&self.atoms, |p| o.lt(&p.upper, lower))?;
        let b = a + partition_point(&self.atoms[a..], |p| Ok(!o.lt(upper, &p.lower)?))?;
        Ok((a, b))
    }

    /// Position of the first atomic whose sort key is not before `atom`'s.
    pub fn position<O: Order<B, S>>(&self, o: &O, atom: &Atomic<B, S>) -> Result<usize, O::Error> {
        partition_point(&self.atoms, |p| key_lt(o, p, atom))
    }

    /// Replaces positions `[a, b)` with `tagged`, which must keep the index sorted.
    pub fn splice(&mut self, a: usize, b: usize, tagged: Vec<(Atomic<B, S>, u32)>) {
        let (atoms, ids): (Vec<_>, Vec<_>) = tagged.into_iter().unzip();
        self.atoms.splice(a..b, atoms);
        self.ids.splice(a..b, ids);
    }

    /// Entry ids in order of their first atomic (the entry order).
    pub fn entry_order(&self, max_id: usize) -> Vec<u32> {
        let mut seen = vec![false; max_id];
        let mut out = Vec::new();
        for &id in &self.ids {
            let slot = &mut seen[id as usize];
            if !*slot {
                *slot = true;
                out.push(id);
            }
        }
        out
    }

    /// Entry ids owning atomics in positions `[a, b)`, in order of first appearance.
    pub fn ids_in(&self, a: usize, b: usize) -> Vec<u32> {
        let mut seen = BTreeSet::new();
        let mut out: Vec<u32> = Vec::new();
        for &id in &self.ids[a..b] {
            if seen.insert(id) {
                out.push(id);
            }
        }
        out
    }
}
