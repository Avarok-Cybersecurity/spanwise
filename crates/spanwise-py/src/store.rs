//! The storage behind `IntervalDict`: one entry per distinct value (its key a non-empty,
//! possibly non-atomic interval), the slot index over every key's atomics, and a hash index
//! from value to entry for values whose equality is that of built-in types.

use crate::bound::{PyAtomic, PyBound};
use crate::hooks::PyHooks;
use crate::interval::{atoms_of, Interval};
use crate::order::PyOrder;
use pyo3::intern;
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyBytes, PyDict, PyFloat, PyInt, PyList, PyString};
use spanwise_core::SlotIndex;
use std::collections::BTreeSet;

pub struct Entry {
    pub key: Py<PyAny>,
    pub value: Py<PyAny>,
    pub indexed: bool,
    pub hooked: bool,
}

#[pyclass(module = "spanwise._spanwise", name = "SlotStore")]
pub struct SlotStore {
    pub entries: Vec<Option<Entry>>,
    pub free: Vec<u32>,
    pub index: SlotIndex<PyBound, Py<PyAny>>,
    pub values: Py<PyDict>,
    pub unindexed: BTreeSet<u32>,
    pub hooked: usize,
    pub live: usize,
    pub cache: Option<Py<PyList>>,
}

/// Values whose `==`/`hash` are those of built-in types (or `Enum`'s own): a dict lookup finds
/// exactly the entries `==` would.
pub fn is_indexed(o: &PyOrder<'_>, v: &Bound<'_, PyAny>) -> PyResult<bool> {
    if v.is_none()
        || v.is_exact_instance_of::<PyInt>()
        || v.is_exact_instance_of::<PyBool>()
        || v.is_exact_instance_of::<PyString>()
        || v.is_exact_instance_of::<PyBytes>()
    {
        return Ok(true);
    }
    if v.is_exact_instance_of::<PyFloat>() {
        return Ok(!v.extract::<f64>()?.is_nan());
    }
    let t = v.get_type();
    let py = o.py;
    Ok(t.getattr(intern!(py, "__hash__"))?.is(&o.reg.enum_hash)
        && t.getattr(intern!(py, "__eq__"))?.is(&o.reg.enum_eq))
}

impl SlotStore {
    pub fn empty(py: Python<'_>) -> Self {
        SlotStore {
            entries: Vec::new(),
            free: Vec::new(),
            index: SlotIndex::default(),
            values: PyDict::new(py).unbind(),
            unindexed: BTreeSet::new(),
            hooked: 0,
            live: 0,
            cache: None,
        }
    }

    pub fn entry(&self, id: u32) -> &Entry {
        self.entries[id as usize].as_ref().expect("live entry")
    }

    pub fn key_atoms(&self, py: Python<'_>, id: u32) -> PyResult<Vec<PyAtomic>> {
        atoms_of(self.entry(id).key.bind(py))
    }

    /// Adds an entry (key and value objects kept as given); the index is not touched.
    pub fn insert_entry(
        &mut self,
        o: &PyOrder<'_>,
        key: &Bound<'_, PyAny>,
        value: &Bound<'_, PyAny>,
    ) -> PyResult<u32> {
        let indexed = is_indexed(o, value)?;
        let hooked = !PyHooks::of_obj(o, key)?.is_plain();
        let entry = Entry {
            key: key.clone().unbind(),
            value: value.clone().unbind(),
            indexed,
            hooked,
        };
        let id = match self.free.pop() {
            Some(id) => {
                self.entries[id as usize] = Some(entry);
                id
            }
            None => {
                self.entries.push(Some(entry));
                (self.entries.len() - 1) as u32
            }
        };
        if indexed {
            self.values.bind(o.py).set_item(value, id)?;
        } else {
            self.unindexed.insert(id);
        }
        self.hooked += usize::from(hooked);
        self.live += 1;
        self.cache = None;
        Ok(id)
    }

    /// Removes an entry's bookkeeping; its atomics must already be out of the index.
    pub fn drop_entry(&mut self, py: Python<'_>, id: u32) -> PyResult<()> {
        let entry = self.entries[id as usize].take().expect("live entry");
        if entry.indexed {
            self.values.bind(py).del_item(entry.value.bind(py))?;
        } else {
            self.unindexed.remove(&id);
        }
        self.hooked -= usize::from(entry.hooked);
        self.live -= 1;
        self.free.push(id);
        self.cache = None;
        Ok(())
    }

    pub fn set_key(&mut self, id: u32, key: Py<PyAny>) {
        self.entries[id as usize].as_mut().expect("live entry").key = key;
        self.cache = None;
    }

    /// Entry ids in entry order (by their key's sort key).
    pub fn order(&self) -> Vec<u32> {
        self.index.entry_order(self.entries.len())
    }

    /// Index position of the first atomic of an entry's key.
    pub fn position_of(&self, o: &PyOrder<'_>, id: u32) -> PyResult<usize> {
        let key = self.entry(id).key.bind(o.py).cast::<Interval>()?.borrow();
        self.index.position(o, &key.atoms[0])
    }

    /// The first entry, in entry order, whose value `==` the given one.
    pub fn find_match(&self, o: &PyOrder<'_>, value: &Bound<'_, PyAny>) -> PyResult<Option<u32>> {
        let py = o.py;
        if !is_indexed(o, value)? {
            for id in self.order() {
                if self.entry(id).value.bind(py).eq(value)? {
                    return Ok(Some(id));
                }
            }
            return Ok(None);
        }
        let candidate = match self.values.bind(py).get_item(value)? {
            Some(id) => Some(id.extract::<u32>()?),
            None => None,
        };
        if self.unindexed.is_empty() {
            return Ok(candidate);
        }
        let limit = match candidate {
            Some(c) => self.position_of(o, c)?,
            None => usize::MAX,
        };
        let mut others = Vec::with_capacity(self.unindexed.len());
        for &id in &self.unindexed {
            others.push((self.position_of(o, id)?, id));
        }
        others.sort_unstable();
        for (pos, id) in others {
            if pos > limit {
                break;
            }
            if self.entry(id).value.bind(py).eq(value)? {
                return Ok(Some(id));
            }
        }
        Ok(candidate)
    }

    /// Rebuilds the slot index from every entry's key.
    pub fn rebuild_index(&mut self, o: &PyOrder<'_>) -> PyResult<()> {
        let mut tagged = Vec::new();
        for (id, entry) in self.entries.iter().enumerate() {
            if let Some(e) = entry {
                for a in atoms_of(e.key.bind(o.py))? {
                    tagged.push((a, id as u32));
                }
            }
        }
        self.index = SlotIndex::build(o, tagged)?;
        self.cache = None;
        Ok(())
    }

    /// Takes an entry's atomics out of the index, then drops the entry.
    pub fn remove_entry(&mut self, o: &PyOrder<'_>, id: u32) -> PyResult<()> {
        let atoms = self.key_atoms(o.py, id)?;
        for a in atoms.iter().rev() {
            let p = self.index.position(o, a)?;
            self.index.splice(p, p + 1, Vec::new());
        }
        self.drop_entry(o.py, id)
    }
}
