//! The `Interval` class: storage, construction, `from_atomic`, `_mergeable` and the read-only
//! properties. Set operations live in `ops.rs`, sequence and text dunders in `seq.rs`.

use crate::bound::PyAtomic;
use crate::hooks::{atomic_namedtuple, PyHooks};
use crate::order::PyOrder;
use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyTuple, PyType};
use spanwise_core::{normalize, plain_from_atomic, plain_mergeable, Atomic, Order};

// `sequence`: `__len__` fills the sequence length slot, so `reversed()` works through
// `__len__`/`__getitem__` as for a class written in Python.
#[pyclass(subclass, sequence, module = "spanwise.interval", name = "Interval")]
pub struct Interval {
    pub atoms: Vec<PyAtomic>,
}

/// A new instance of `cls` holding `atoms` (already normalised). The base class is built
/// directly; a subclass through `cls()` and then filled.
pub fn make<'py>(
    py: Python<'py>,
    cls: &Bound<'py, PyType>,
    atoms: Vec<PyAtomic>,
) -> PyResult<Bound<'py, PyAny>> {
    if cls.is(py.get_type::<Interval>()) {
        return Ok(Bound::new(py, Interval { atoms })?.into_any());
    }
    let obj = cls.call0()?;
    obj.cast::<Interval>()?.borrow_mut().atoms = atoms;
    Ok(obj)
}

/// The atomics of an `Interval` instance (any subclass), cloned.
pub fn atoms_of(obj: &Bound<'_, PyAny>) -> PyResult<Vec<PyAtomic>> {
    Ok(obj.cast::<Interval>()?.borrow().atoms.clone())
}

/// Reads `left, lower, upper, right` from any object (an `Atomic` or an `Interval`).
pub fn atomic_from_attrs(o: &PyOrder<'_>, obj: &Bound<'_, PyAny>) -> PyResult<PyAtomic> {
    Ok(Atomic::new(
        o.side(&obj.getattr("left")?),
        o.bound(&obj.getattr("lower")?),
        o.bound(&obj.getattr("upper")?),
        o.side(&obj.getattr("right")?),
    ))
}

impl Interval {
    fn first(&self) -> Option<&PyAtomic> {
        self.atoms.first()
    }

    fn last(&self) -> Option<&PyAtomic> {
        self.atoms.last()
    }
}

#[pymethods]
impl Interval {
    #[new]
    #[classmethod]
    #[pyo3(signature = (*intervals, **kwargs))]
    fn py_new(
        cls: &Bound<'_, PyType>,
        intervals: &Bound<'_, PyTuple>,
        kwargs: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<Self> {
        if let Some((k, _)) = kwargs.and_then(|k| k.iter().next()) {
            return Err(PyTypeError::new_err(format!(
                "Interval.__init__() got an unexpected keyword argument {}",
                k.repr()?
            )));
        }
        let py = cls.py();
        if intervals.is_empty() {
            return Ok(Interval { atoms: Vec::new() });
        }
        let o = PyOrder::new(py)?;
        let mut all = Vec::new();
        for item in intervals.iter() {
            let item = item
                .cast::<Interval>()
                .map_err(|_| PyTypeError::new_err("Parameters must be Interval instances"))?;
            all.extend(item.borrow().atoms.iter().cloned());
        }
        let hooks = PyHooks::of(&o, cls)?;
        Ok(Interval {
            atoms: normalize(&o, &hooks, all)?,
        })
    }

    #[classmethod]
    fn from_atomic<'py>(
        cls: &Bound<'py, PyType>,
        left: &Bound<'py, PyAny>,
        lower: &Bound<'py, PyAny>,
        upper: &Bound<'py, PyAny>,
        right: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let o = PyOrder::new(cls.py())?;
        let a = Atomic::new(o.side(left), o.bound(lower), o.bound(upper), o.side(right));
        let atoms = plain_from_atomic(&o, a)?.into_iter().collect();
        make(cls.py(), cls, atoms)
    }

    #[classmethod]
    fn _mergeable(
        cls: &Bound<'_, PyType>,
        a: &Bound<'_, PyAny>,
        b: &Bound<'_, PyAny>,
    ) -> PyResult<bool> {
        let o = PyOrder::new(cls.py())?;
        plain_mergeable(&o, &atomic_from_attrs(&o, a)?, &atomic_from_attrs(&o, b)?)
    }

    #[classattr]
    fn __match_args__() -> (&'static str, &'static str, &'static str, &'static str) {
        ("left", "lower", "upper", "right")
    }

    #[classattr]
    fn __slots__() -> (&'static str,) {
        ("_intervals",)
    }

    #[getter]
    fn left<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let o = PyOrder::new(py)?;
        Ok(match self.first() {
            Some(a) => o.side_obj(&a.left),
            None => o.reg.open.bind(py).clone(),
        })
    }

    #[getter]
    fn lower<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let o = PyOrder::new(py)?;
        Ok(match self.first() {
            Some(a) => a.lower.bind(py).clone(),
            None => o.reg.pinf.bind(py).clone(),
        })
    }

    #[getter]
    fn upper<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let o = PyOrder::new(py)?;
        Ok(match self.last() {
            Some(a) => a.upper.bind(py).clone(),
            None => o.reg.ninf.bind(py).clone(),
        })
    }

    #[getter]
    fn right<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let o = PyOrder::new(py)?;
        Ok(match self.last() {
            Some(a) => o.side_obj(&a.right),
            None => o.reg.open.bind(py).clone(),
        })
    }

    #[getter]
    fn empty(&self) -> bool {
        self.atoms.is_empty()
    }

    #[getter]
    fn atomic(&self) -> bool {
        self.atoms.len() <= 1
    }

    #[getter]
    fn enclosure<'py>(slf: &Bound<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let py = slf.py();
        let o = PyOrder::new(py)?;
        let me = slf.borrow();
        let enc = match (me.first(), me.last()) {
            (Some(f), Some(l)) => Atomic::new(
                f.left.clone(),
                f.lower.clone(),
                l.upper.clone(),
                l.right.clone(),
            ),
            _ => Atomic::new(
                spanwise_core::Side::Open,
                o.pinf(),
                o.ninf(),
                spanwise_core::Side::Open,
            ),
        };
        drop(me);
        PyHooks::of(&o, &slf.get_type())?.call_from_atomic(&o, enc)
    }

    #[getter]
    fn _intervals<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyList>> {
        let o = PyOrder::new(py)?;
        let items = self
            .atoms
            .iter()
            .map(|a| atomic_namedtuple(&o, a))
            .collect::<PyResult<Vec<_>>>()?;
        PyList::new(py, items)
    }
}

/// Bounds of an interval for hashing: `(lower, upper)` of the enclosure.
pub fn hash_pair<'py>(
    py: Python<'py>,
    me: &Interval,
) -> PyResult<(Bound<'py, PyAny>, Bound<'py, PyAny>)> {
    let o = PyOrder::new(py)?;
    Ok(match (me.first(), me.last()) {
        (Some(f), Some(l)) => (f.lower.bind(py).clone(), l.upper.bind(py).clone()),
        _ => (o.reg.pinf.bind(py).clone(), o.reg.ninf.bind(py).clone()),
    })
}
