//! Objects defined by the Python package (the two `Bound` members, the infinities, the `Atomic`
//! namedtuple, `enum.Enum`, the pickle rebuild function), registered once at import. Every entry
//! point fails with a clear error when registration has not happened.

use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::PyType;

pub struct Reg {
    pub closed: Py<PyAny>,
    pub open: Py<PyAny>,
    pub pinf: Py<PyAny>,
    pub ninf: Py<PyAny>,
    pub atomic: Py<PyAny>,
    pub enum_eq: Py<PyAny>,
    pub enum_hash: Py<PyAny>,
    pub rebuild_interval: Py<PyAny>,
    pub interval_type: Py<PyType>,
}

static REG: PyOnceLock<Reg> = PyOnceLock::new();

pub fn reg(py: Python<'_>) -> PyResult<&'static Reg> {
    REG.get(py).ok_or_else(|| {
        PyRuntimeError::new_err(
            "spanwise._spanwise is not initialised: import spanwise (it registers its constants)",
        )
    })
}

/// `_register(closed, open, pinf, ninf, atomic, enum, rebuild_interval)`: called once by
/// `spanwise.interval`. A second call with the same objects is accepted; different ones fail.
#[pyfunction]
#[allow(clippy::too_many_arguments)]
pub fn _register(
    py: Python<'_>,
    closed: Py<PyAny>,
    open: Py<PyAny>,
    pinf: Py<PyAny>,
    ninf: Py<PyAny>,
    atomic: Py<PyAny>,
    enum_class: &Bound<'_, PyAny>,
    rebuild_interval: Py<PyAny>,
) -> PyResult<()> {
    let value = Reg {
        closed,
        open,
        pinf,
        ninf,
        atomic,
        enum_eq: enum_class.getattr("__eq__")?.unbind(),
        enum_hash: enum_class.getattr("__hash__")?.unbind(),
        rebuild_interval,
        interval_type: py.get_type::<crate::interval::Interval>().unbind(),
    };
    if let Err(value) = REG.set(py, value) {
        let current = reg(py)?;
        let same = current.closed.is(&value.closed)
            && current.open.is(&value.open)
            && current.pinf.is(&value.pinf)
            && current.ninf.is(&value.ninf)
            && current.atomic.is(&value.atomic);
        if !same {
            return Err(PyRuntimeError::new_err(
                "spanwise._spanwise is already registered with other constants",
            ));
        }
    }
    Ok(())
}
