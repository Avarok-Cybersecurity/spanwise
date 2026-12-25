//! Subclass hook dispatch: the class performing an operation uses the native rules unless a
//! class in its MRO before `Interval` defines `from_atomic` or `_mergeable` in its `__dict__`;
//! then the override is called through Python, and only for that hook.

use crate::bound::PyAtomic;
use crate::interval::{atoms_of, make};
use crate::order::PyOrder;
use pyo3::exceptions::PyTypeError;
use pyo3::intern;
use pyo3::prelude::*;
use pyo3::types::{PyTuple, PyType};
use spanwise_core::{plain_from_atomic, plain_mergeable, Hooks, Pieces};

pub struct PyHooks<'py> {
    pub cls: Bound<'py, PyType>,
    pub from_atomic: bool,
    pub mergeable: bool,
}

impl<'py> PyHooks<'py> {
    pub fn of(o: &PyOrder<'py>, cls: &Bound<'py, PyType>) -> PyResult<Self> {
        let mut hooks = PyHooks {
            cls: cls.clone(),
            from_atomic: false,
            mergeable: false,
        };
        let base = o.reg.interval_type.bind(o.py);
        if cls.is(base) {
            return Ok(hooks);
        }
        let py = o.py;
        for t in cls.getattr(intern!(py, "__mro__"))?.try_iter()? {
            let t = t?;
            if t.is(base) {
                break;
            }
            let d = t.getattr(intern!(py, "__dict__"))?;
            hooks.from_atomic |= d.contains(intern!(py, "from_atomic"))?;
            hooks.mergeable |= d.contains(intern!(py, "_mergeable"))?;
        }
        Ok(hooks)
    }

    pub fn of_obj(o: &PyOrder<'py>, obj: &Bound<'py, PyAny>) -> PyResult<Self> {
        Self::of(o, &obj.get_type())
    }

    pub fn is_plain(&self) -> bool {
        !self.from_atomic && !self.mergeable
    }

    /// `cls.from_atomic(...)` as an object: the override's own result, or a fresh instance.
    pub fn call_from_atomic(&self, o: &PyOrder<'py>, a: PyAtomic) -> PyResult<Bound<'py, PyAny>> {
        if self.from_atomic {
            self.cls
                .getattr(intern!(o.py, "from_atomic"))?
                .call1(atomic_args(o, &a)?)
        } else {
            let atoms = plain_from_atomic(o, a)?.into_iter().collect();
            make(o.py, &self.cls, atoms)
        }
    }
}

pub fn atomic_args<'py>(o: &PyOrder<'py>, a: &PyAtomic) -> PyResult<Bound<'py, PyTuple>> {
    PyTuple::new(
        o.py,
        [
            o.side_obj(&a.left),
            a.lower.bind(o.py).clone(),
            a.upper.bind(o.py).clone(),
            o.side_obj(&a.right),
        ],
    )
}

pub fn atomic_namedtuple<'py>(o: &PyOrder<'py>, a: &PyAtomic) -> PyResult<Bound<'py, PyAny>> {
    o.reg.atomic.bind(o.py).call1(atomic_args(o, a)?)
}

impl<'py> Hooks<crate::bound::PyBound, Py<PyAny>, PyOrder<'py>> for PyHooks<'py> {
    fn from_atomic(
        &self,
        o: &PyOrder<'py>,
        a: PyAtomic,
    ) -> PyResult<Pieces<crate::bound::PyBound, Py<PyAny>>> {
        if !self.from_atomic {
            return Ok(match plain_from_atomic(o, a)? {
                Some(a) => Pieces::One(a),
                None => Pieces::Empty,
            });
        }
        let made = self.call_from_atomic(o, a)?;
        let mut atoms = atoms_of(&made).map_err(|_| {
            PyTypeError::new_err(format!(
                "from_atomic must return an Interval instance, not {}",
                made.get_type()
                    .name()
                    .map(|n| n.to_string())
                    .unwrap_or_default()
            ))
        })?;
        Ok(match atoms.len() {
            0 => Pieces::Empty,
            1 => Pieces::One(atoms.pop().expect("one atomic")),
            _ => Pieces::Many(atoms),
        })
    }

    fn mergeable(&self, o: &PyOrder<'py>, a: &PyAtomic, b: &PyAtomic) -> PyResult<bool> {
        if !self.mergeable {
            return plain_mergeable(o, a, b);
        }
        self.cls
            .getattr(intern!(o.py, "_mergeable"))?
            .call1((atomic_namedtuple(o, a)?, atomic_namedtuple(o, b)?))?
            .is_truthy()
    }
}
