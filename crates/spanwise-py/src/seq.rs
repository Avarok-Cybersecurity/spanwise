//! Sequence-like dunders, hashing, text, attribute access and pickling of `Interval`.

use crate::bound::{Key, PyAtomic, PyBound};
use crate::hooks::{atomic_args, PyHooks};
use crate::interval::{make, Interval};
use crate::order::PyOrder;
use pyo3::exceptions::{PyAttributeError, PyIndexError, PyTypeError};
use pyo3::prelude::*;
use pyo3::types::{PyInt, PyList, PySlice, PyTuple};
use spanwise_core::{normalize, Order, Side};

fn bound_text(py: Python<'_>, b: &PyBound, out: &mut String) -> PyResult<()> {
    match b.key {
        Key::Int(i) if b.bind(py).is_exact_instance_of::<PyInt>() => {
            out.push_str(&i.to_string());
        }
        _ => out.push_str(&b.bind(py).repr()?.to_cow()?),
    }
    Ok(())
}

pub fn repr_atoms(o: &PyOrder<'_>, atoms: &[PyAtomic]) -> PyResult<String> {
    if atoms.is_empty() {
        return Ok("()".to_string());
    }
    let mut out = String::new();
    for (k, a) in atoms.iter().enumerate() {
        if k > 0 {
            out.push_str(" | ");
        }
        out.push(if matches!(a.left, Side::Closed) {
            '['
        } else {
            '('
        });
        bound_text(o.py, &a.lower, &mut out)?;
        if !o.eq(&a.lower, &a.upper)? {
            out.push(',');
            bound_text(o.py, &a.upper, &mut out)?;
        }
        out.push(if matches!(a.right, Side::Closed) {
            ']'
        } else {
            ')'
        });
    }
    Ok(out)
}

/// An index for `__getitem__`, with the messages of list indexing.
fn index_of(item: &Bound<'_, PyAny>, len: usize) -> PyResult<usize> {
    let i: isize = if item.is_instance_of::<PyInt>() {
        item.extract()
            .map_err(|_| PyIndexError::new_err("cannot fit 'int' into an index-sized integer"))?
    } else if item.get_type().hasattr("__index__")? {
        item.call_method0("__index__")?.extract()?
    } else {
        return Err(PyTypeError::new_err(format!(
            "list indices must be integers or slices, not {}",
            item.get_type().name()?
        )));
    };
    let len = len as isize;
    let j = if i < 0 { i + len } else { i };
    if j < 0 || j >= len {
        return Err(PyIndexError::new_err("list index out of range"));
    }
    Ok(j as usize)
}

#[pymethods]
impl Interval {
    fn __len__(&self) -> usize {
        self.atoms.len()
    }

    fn __getitem__<'py>(
        slf: &Bound<'py, Self>,
        item: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let py = slf.py();
        let o = PyOrder::new(py)?;
        let hooks = PyHooks::of_obj(&o, slf.as_any())?;
        let atoms = slf.borrow().atoms.clone();
        if let Ok(s) = item.cast::<PySlice>() {
            let ix = s.indices(atoms.len() as isize)?;
            let mut pieces = Vec::new();
            let mut k = ix.start;
            for _ in 0..ix.slicelength {
                let made = hooks.call_from_atomic(&o, atoms[k as usize].clone())?;
                pieces.extend(crate::interval::atoms_of(&made)?);
                k += ix.step;
            }
            let normal = normalize(&o, &hooks, pieces)?;
            return make(py, &slf.get_type(), normal);
        }
        let j = index_of(item, atoms.len())?;
        hooks.call_from_atomic(&o, atoms[j].clone())
    }

    fn __hash__(&self, py: Python<'_>) -> PyResult<isize> {
        let (lo, hi) = crate::interval::hash_pair(py, self)?;
        PyTuple::new(py, [lo, hi])?.hash()
    }

    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        repr_atoms(&PyOrder::new(py)?, &self.atoms)
    }

    fn __format__(&self, py: Python<'_>, spec: &str) -> PyResult<String> {
        if !spec.is_empty() {
            return Err(PyTypeError::new_err(
                "unsupported format string passed to Interval.__format__",
            ));
        }
        self.__repr__(py)
    }

    fn __getattr__(&self, _name: &Bound<'_, PyAny>) -> PyResult<()> {
        Err(PyAttributeError::new_err(""))
    }

    #[allow(clippy::type_complexity)]
    fn __reduce__<'py>(
        slf: &Bound<'py, Self>,
    ) -> PyResult<(
        Bound<'py, PyAny>,
        (Bound<'py, pyo3::types::PyType>, Bound<'py, PyList>),
    )> {
        let py = slf.py();
        let o = PyOrder::new(py)?;
        let data = slf
            .borrow()
            .atoms
            .iter()
            .map(|a| atomic_args(&o, a))
            .collect::<PyResult<Vec<_>>>()?;
        Ok((
            o.reg.rebuild_interval.bind(py).clone(),
            (slf.get_type(), PyList::new(py, data)?),
        ))
    }
}

/// `_raw_interval(cls, data)`: rebuilds an interval from `(left, lower, upper, right)` tuples
/// exactly as stored, without hooks (the pickle path).
#[pyfunction]
pub fn _raw_interval<'py>(
    cls: &Bound<'py, pyo3::types::PyType>,
    data: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let o = PyOrder::new(cls.py())?;
    let mut atoms = Vec::new();
    for item in data.try_iter()? {
        let (l, lo, hi, r): (Bound<PyAny>, Bound<PyAny>, Bound<PyAny>, Bound<PyAny>) =
            item?.extract()?;
        atoms.push(spanwise_core::Atomic::new(
            o.side(&l),
            o.bound(&lo),
            o.bound(&hi),
            o.side(&r),
        ));
    }
    make(cls.py(), cls, atoms)
}
