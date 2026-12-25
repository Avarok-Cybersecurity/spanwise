//! Lookups and restrictions of the `IntervalDict` storage (03-intervaldict.md §4).

use crate::bound::PyAtomic;
use crate::hooks::PyHooks;
use crate::interval::{atoms_of, make, Interval};
use crate::order::PyOrder;
use crate::store::SlotStore;
use pyo3::prelude::*;
use pyo3::types::{PyList, PyTuple, PyType};
use spanwise_core::{difference, equal, intersection, normalize, sweep, PlainHooks};

type Pairs = Vec<(Py<PyAny>, Py<PyAny>)>;

impl SlotStore {
    /// Entry ids whose keys may meet `i`, in entry order (all entries on the literal path).
    fn candidates(&self, o: &PyOrder<'_>, i: &[PyAtomic]) -> PyResult<Vec<u32>> {
        if self.hooked > 0 {
            return Ok(self.order());
        }
        let (a, b) = self.index.window(o, &i[0].lower, &i[i.len() - 1].upper)?;
        let mut ids = Vec::new();
        for id in self.index.ids_in(a, b) {
            ids.push((self.position_of(o, id)?, id));
        }
        ids.sort_unstable();
        Ok(ids.into_iter().map(|(_, id)| id).collect())
    }

    /// The domain restricted to the neighbourhood of `i` (fast path) or whole (literal path).
    fn domain_near(
        &self,
        o: &PyOrder<'_>,
        hk: &PyHooks<'_>,
        i: &[PyAtomic],
    ) -> PyResult<Vec<PyAtomic>> {
        if self.hooked == 0 && hk.is_plain() {
            let (a, b) = self.index.window(o, &i[0].lower, &i[i.len() - 1].upper)?;
            return sweep(o, &PlainHooks, self.index.atoms()[a..b].to_vec());
        }
        normalize(o, hk, self.index.atoms().to_vec())
    }
}

#[pymethods]
impl SlotStore {
    #[new]
    fn py_new(py: Python<'_>) -> Self {
        SlotStore::empty(py)
    }

    fn __len__(&self) -> usize {
        self.live
    }

    /// The value at point `v`, or `default` when `v` is not covered.
    fn lookup(&self, v: &Bound<'_, PyAny>, default: Py<PyAny>) -> PyResult<Py<PyAny>> {
        let py = v.py();
        let o = PyOrder::new(py)?;
        Ok(match self.index.point(&o, &o.bound(v))? {
            Some(id) => self.entry(id).value.clone_ref(py),
            None => default,
        })
    }

    fn covers(&self, v: &Bound<'_, PyAny>) -> PyResult<bool> {
        let o = PyOrder::new(v.py())?;
        Ok(self.index.point(&o, &o.bound(v))?.is_some())
    }

    /// `(key & i, value)` for every entry whose key meets `i`, in entry order.
    fn restrict(&self, i: &Bound<'_, Interval>) -> PyResult<Pairs> {
        let py = i.py();
        let o = PyOrder::new(py)?;
        let ia = i.borrow().atoms.clone();
        let mut out = Vec::new();
        if ia.is_empty() {
            return Ok(out);
        }
        let i_plain = PyHooks::of_obj(&o, i.as_any())?.is_plain();
        for id in self.candidates(&o, &ia)? {
            let e = self.entry(id);
            let key = e.key.bind(py);
            let he = PyHooks::of_obj(&o, key)?;
            let disjoint = he.is_plain() && i_plain;
            let atoms = intersection(&o, &he, &atoms_of(key)?, &ia, disjoint)?;
            if !atoms.is_empty() {
                out.push((
                    make(py, &key.get_type(), atoms)?.unbind(),
                    e.value.clone_ref(py),
                ));
            }
        }
        Ok(out)
    }

    /// `(key, value)` of the entries whose keys may meet `i`, in entry order.
    fn window_items(&self, i: &Bound<'_, Interval>) -> PyResult<Pairs> {
        let py = i.py();
        let o = PyOrder::new(py)?;
        let ia = i.borrow().atoms.clone();
        if ia.is_empty() {
            return Ok(Vec::new());
        }
        Ok(self
            .candidates(&o, &ia)?
            .into_iter()
            .map(|id| {
                let e = self.entry(id);
                (e.key.clone_ref(py), e.value.clone_ref(py))
            })
            .collect())
    }

    /// `i - klass(*keys)`, an interval of `type(i)`.
    fn uncovered<'py>(
        &self,
        i: &Bound<'py, Interval>,
        klass: &Bound<'py, PyType>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let py = i.py();
        let o = PyOrder::new(py)?;
        let ia = i.borrow().atoms.clone();
        let hi = PyHooks::of_obj(&o, i.as_any())?;
        if ia.is_empty() {
            return make(py, &i.get_type(), Vec::new());
        }
        let hk = PyHooks::of(&o, klass)?;
        let dom = self.domain_near(&o, &hk, &ia)?;
        let disjoint = hi.is_plain() && hk.is_plain();
        let atoms = difference(&o, &hi, &hk, &ia, &dom, disjoint)?;
        make(py, &i.get_type(), atoms)
    }

    /// `i in klass(*keys)`, i.e. `(domain & i) == i`.
    fn covers_interval(
        &self,
        i: &Bound<'_, Interval>,
        klass: &Bound<'_, PyType>,
    ) -> PyResult<bool> {
        let o = PyOrder::new(i.py())?;
        let ia = i.borrow().atoms.clone();
        if ia.is_empty() {
            return Ok(true);
        }
        let hk = PyHooks::of(&o, klass)?;
        let dom = self.domain_near(&o, &hk, &ia)?;
        let disjoint = hk.is_plain() && PyHooks::of_obj(&o, i.as_any())?.is_plain();
        equal(&o, &intersection(&o, &hk, &dom, &ia, disjoint)?, &ia)
    }

    /// `klass(*keys)`.
    fn domain<'py>(&self, klass: &Bound<'py, PyType>) -> PyResult<Bound<'py, PyAny>> {
        let o = PyOrder::new(klass.py())?;
        let hk = PyHooks::of(&o, klass)?;
        let atoms = normalize(&o, &hk, self.index.atoms().to_vec())?;
        make(klass.py(), klass, atoms)
    }

    /// Keys of the entries whose value `==` the given one, in entry order.
    fn find(&self, value: &Bound<'_, PyAny>) -> PyResult<Vec<Py<PyAny>>> {
        let py = value.py();
        let o = PyOrder::new(py)?;
        Ok(match self.find_match(&o, value)? {
            Some(id) => vec![self.entry(id).key.clone_ref(py)],
            None => Vec::new(),
        })
    }

    /// `(key, value)` tuples in entry order; the same list object until the next change.
    fn items<'py>(&mut self, py: Python<'py>) -> PyResult<Bound<'py, PyList>> {
        if let Some(c) = &self.cache {
            return Ok(c.bind(py).clone());
        }
        let mut pairs = Vec::with_capacity(self.live);
        for id in self.order() {
            let e = self.entry(id);
            pairs.push(PyTuple::new(py, [e.key.bind(py), e.value.bind(py)])?);
        }
        let list = PyList::new(py, pairs)?;
        self.cache = Some(list.clone().unbind());
        Ok(list)
    }

    fn clear(&mut self, py: Python<'_>) {
        *self = SlotStore::empty(py);
    }

    fn copy(&self, py: Python<'_>) -> PyResult<SlotStore> {
        let o = PyOrder::new(py)?;
        let mut new = SlotStore::empty(py);
        for id in self.order() {
            let e = self.entry(id);
            new.insert_entry(&o, e.key.bind(py), e.value.bind(py))?;
        }
        new.rebuild_index(&o)?;
        Ok(new)
    }

    /// A store from `(key, value)` pairs with pairwise distinct values and disjoint keys.
    #[staticmethod]
    fn from_entries(
        py: Python<'_>,
        pairs: Vec<(Bound<'_, PyAny>, Bound<'_, PyAny>)>,
    ) -> PyResult<SlotStore> {
        let o = PyOrder::new(py)?;
        let mut new = SlotStore::empty(py);
        for (k, v) in &pairs {
            new.insert_entry(&o, k, v)?;
        }
        new.rebuild_index(&o)?;
        Ok(new)
    }
}
