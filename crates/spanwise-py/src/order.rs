//! `Order` over Python bounds: native keys compare in Rust; anything involving another object
//! calls Python's rich comparison on the original objects, in the operand order asked.

use crate::bound::{native_eq, native_lt, side_obj, side_of, Key, PyBound, PySide};
use crate::registry::{reg, Reg};
use pyo3::prelude::*;
use spanwise_core::Order;

#[derive(Clone, Copy)]
pub struct PyOrder<'py> {
    pub py: Python<'py>,
    pub reg: &'static Reg,
}

impl<'py> PyOrder<'py> {
    pub fn new(py: Python<'py>) -> PyResult<Self> {
        Ok(PyOrder { py, reg: reg(py)? })
    }

    pub fn bound(&self, obj: &Bound<'py, PyAny>) -> PyBound {
        PyBound::new(self.reg, obj)
    }

    pub fn side(&self, obj: &Bound<'py, PyAny>) -> PySide {
        side_of(self.reg, obj)
    }

    pub fn side_obj(&self, side: &PySide) -> Bound<'py, PyAny> {
        side_obj(self.py, self.reg, side)
    }
}

impl<'py> Order<PyBound, Py<PyAny>> for PyOrder<'py> {
    type Error = PyErr;

    fn lt(&self, a: &PyBound, b: &PyBound) -> PyResult<bool> {
        match native_lt(a.key, b.key) {
            Some(r) => Ok(r),
            None => a.bind(self.py).lt(b.bind(self.py)),
        }
    }

    fn eq(&self, a: &PyBound, b: &PyBound) -> PyResult<bool> {
        match native_eq(a.key, b.key) {
            Some(r) => Ok(r),
            None => a.bind(self.py).eq(b.bind(self.py)),
        }
    }

    fn is_pinf(&self, b: &PyBound) -> PyResult<bool> {
        match b.key {
            Key::Obj => b.bind(self.py).eq(self.reg.pinf.bind(self.py)),
            k => Ok(matches!(k, Key::PInf)),
        }
    }

    fn is_ninf(&self, b: &PyBound) -> PyResult<bool> {
        match b.key {
            Key::Obj => b.bind(self.py).eq(self.reg.ninf.bind(self.py)),
            k => Ok(matches!(k, Key::NInf)),
        }
    }

    fn pinf(&self) -> PyBound {
        PyBound {
            obj: self.reg.pinf.clone_ref(self.py),
            key: Key::PInf,
        }
    }

    fn ninf(&self) -> PyBound {
        PyBound {
            obj: self.reg.ninf.clone_ref(self.py),
            key: Key::NInf,
        }
    }

    fn invert_other(&self, s: &Py<PyAny>) -> PyResult<PySide> {
        Ok(self.side(&s.bind(self.py).bitnot()?))
    }

    fn other_side_eq(&self, a: &PySide, b: &PySide) -> PyResult<bool> {
        self.side_obj(a).eq(self.side_obj(b))
    }
}
