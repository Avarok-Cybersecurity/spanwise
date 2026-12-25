//! Assignment and removal (03-intervaldict.md §2, §5). The fast path touches only the entries
//! whose atomics overlap or touch the key's enclosure; with a subclass hook anywhere in play,
//! the literal algorithm runs over every entry and the index is rebuilt.

use crate::bound::PyAtomic;
use crate::hooks::PyHooks;
use crate::interval::{make, Interval};
use crate::order::PyOrder;
use crate::store::SlotStore;
use pyo3::prelude::*;
use spanwise_core::sort::{key_lt, partition_point, stable_sort};
use spanwise_core::{difference, union, Order, PlainHooks};
use std::collections::BTreeSet;

impl SlotStore {
    pub fn is_literal(&self, o: &PyOrder<'_>, key: &Bound<'_, Interval>) -> PyResult<bool> {
        Ok(self.hooked > 0 || !PyHooks::of_obj(o, key.as_any())?.is_plain())
    }

    /// `d[key] = value` (key non-empty) or `del d[key]` (value `None`).
    pub fn put(
        &mut self,
        o: &PyOrder<'_>,
        key: &Bound<'_, Interval>,
        value: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<()> {
        if key.borrow().atoms.is_empty() {
            return Ok(());
        }
        let m = match value {
            Some(v) => self.find_match(o, v)?,
            None => None,
        };
        if self.is_literal(o, key)? {
            self.put_literal(o, key, value, m)
        } else {
            self.put_fast(o, key, value, m)
        }
    }

    fn put_fast(
        &mut self,
        o: &PyOrder<'_>,
        key: &Bound<'_, Interval>,
        value: Option<&Bound<'_, PyAny>>,
        m: Option<u32>,
    ) -> PyResult<()> {
        let py = o.py;
        let k = key.borrow().atoms.clone();
        let lo = k[0].lower.clone();
        let hi = k[k.len() - 1].upper.clone();
        let (a, b) = self.index.window(o, &lo, &hi)?;
        let mut ids = self.index.ids_in(a, b);
        let in_window: BTreeSet<u32> = ids.iter().copied().collect();
        if let Some(m) = m {
            if !in_window.contains(&m) {
                ids.push(m);
            }
        }
        let mut middles: Vec<(PyAtomic, u32)> = Vec::new();
        let mut updates: Vec<(u32, Vec<PyAtomic>)> = Vec::with_capacity(ids.len());
        for id in ids {
            let old = self.key_atoms(py, id)?;
            let mut new = if in_window.contains(&id) {
                difference(o, &PlainHooks, &PlainHooks, &old, &k, true)?
            } else {
                old.clone()
            };
            if Some(id) == m {
                new = union(o, &PlainHooks, &new, &k)?;
            }
            let l = partition_point(&old, |x| o.lt(&x.upper, &lo))?;
            let r = old.len() - partition_point(&old, |x| o.lt(&hi, &x.lower).map(|v| !v))?;
            middles.extend(new[l..new.len() - r].iter().map(|x| (x.clone(), id)));
            updates.push((id, new));
        }
        if let (None, Some(v)) = (m, value) {
            let id = self.insert_entry(o, key.as_any(), v)?;
            middles.extend(k.iter().map(|x| (x.clone(), id)));
        }
        let middles = stable_sort(middles, |x, y| key_lt(o, &x.0, &y.0))?;
        self.index.splice(a, b, middles);
        self.apply_updates(o, updates)
    }

    fn apply_updates(
        &mut self,
        o: &PyOrder<'_>,
        updates: Vec<(u32, Vec<PyAtomic>)>,
    ) -> PyResult<()> {
        for (id, new) in updates {
            if new.is_empty() {
                self.drop_entry(o.py, id)?;
            } else {
                let cls = self.entry(id).key.bind(o.py).get_type();
                let key = make(o.py, &cls, new)?.unbind();
                self.set_key(id, key);
            }
        }
        self.cache = None;
        Ok(())
    }

    fn put_literal(
        &mut self,
        o: &PyOrder<'_>,
        key: &Bound<'_, Interval>,
        value: Option<&Bound<'_, PyAny>>,
        m: Option<u32>,
    ) -> PyResult<()> {
        let py = o.py;
        let k = key.borrow().atoms.clone();
        let hk = PyHooks::of_obj(o, key.as_any())?;
        let mut updates = Vec::new();
        for id in self.order() {
            let entry_key = self.entry(id).key.bind(py).clone();
            let he = PyHooks::of_obj(o, &entry_key)?;
            let old = self.key_atoms(py, id)?;
            let disjoint = he.is_plain() && hk.is_plain();
            let mut new = difference(o, &he, &hk, &old, &k, disjoint)?;
            if Some(id) == m {
                new = union(o, &he, &new, &k)?;
            }
            updates.push((id, new));
        }
        self.apply_updates(o, updates)?;
        if let (None, Some(v)) = (m, value) {
            self.insert_entry(o, key.as_any(), v)?;
        }
        self.rebuild_index(o)
    }
}

#[pymethods]
impl SlotStore {
    /// `d[key] = value` for an interval key.
    fn assign(&mut self, key: &Bound<'_, Interval>, value: &Bound<'_, PyAny>) -> PyResult<()> {
        let o = PyOrder::new(key.py())?;
        self.put(&o, key, Some(value))
    }

    /// Cuts `key` out of every entry.
    fn remove(&mut self, key: &Bound<'_, Interval>) -> PyResult<()> {
        let o = PyOrder::new(key.py())?;
        self.put(&o, key, None)
    }

    /// Removes and returns the entry with the greatest sort key, or `None` when empty.
    fn popitem<'py>(&mut self, py: Python<'py>) -> PyResult<Option<(Py<PyAny>, Py<PyAny>)>> {
        let o = PyOrder::new(py)?;
        let id = match self.order().last() {
            Some(&id) => id,
            None => return Ok(None),
        };
        let e = self.entry(id);
        let pair = (e.key.clone_ref(py), e.value.clone_ref(py));
        self.remove_entry(&o, id)?;
        Ok(Some(pair))
    }
}
