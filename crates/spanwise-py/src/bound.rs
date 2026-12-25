//! Bound keys: native keys for exact ints/bools, exact floats and the two infinities, computed
//! once when a bound enters an interval; every other object compares through Python.

use crate::registry::Reg;
use core::cmp::Ordering;
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyFloat, PyInt};
use spanwise_core::{Atomic, Side};

#[derive(Clone, Copy, Debug)]
pub enum Key {
    Int(i64),
    Float(f64),
    PInf,
    NInf,
    Obj,
}

#[derive(Clone, Debug)]
pub struct PyBound {
    pub obj: Py<PyAny>,
    pub key: Key,
}

pub type PySide = Side<Py<PyAny>>;
pub type PyAtomic = Atomic<PyBound, Py<PyAny>>;

impl PyBound {
    pub fn new(reg: &Reg, obj: &Bound<'_, PyAny>) -> Self {
        PyBound {
            obj: obj.clone().unbind(),
            key: key_of(reg, obj),
        }
    }

    pub fn bind<'py>(&self, py: Python<'py>) -> &Bound<'py, PyAny> {
        self.obj.bind(py)
    }
}

fn key_of(reg: &Reg, obj: &Bound<'_, PyAny>) -> Key {
    if obj.is(&reg.pinf) {
        Key::PInf
    } else if obj.is(&reg.ninf) {
        Key::NInf
    } else if obj.is_exact_instance_of::<PyInt>() {
        obj.extract::<i64>().map(Key::Int).unwrap_or(Key::Obj)
    } else if obj.is_exact_instance_of::<PyBool>() {
        Key::Int(i64::from(obj.is_truthy().unwrap_or(false)))
    } else if obj.is_exact_instance_of::<PyFloat>() {
        obj.extract::<f64>().map(Key::Float).unwrap_or(Key::Obj)
    } else {
        Key::Obj
    }
}

/// Side of a boundary object: `CLOSED`/`OPEN` by identity, anything else kept as given.
pub fn side_of(reg: &Reg, obj: &Bound<'_, PyAny>) -> PySide {
    if obj.is(&reg.closed) {
        Side::Closed
    } else if obj.is(&reg.open) {
        Side::Open
    } else {
        Side::Other(obj.clone().unbind())
    }
}

pub fn side_obj<'py>(py: Python<'py>, reg: &Reg, side: &PySide) -> Bound<'py, PyAny> {
    match side {
        Side::Closed => reg.closed.bind(py).clone(),
        Side::Open => reg.open.bind(py).clone(),
        Side::Other(o) => o.bind(py).clone(),
    }
}

/// Exact comparison of an int and a float, as Python performs it (`None` for NaN).
fn cmp_int_float(i: i64, f: f64) -> Option<Ordering> {
    if f.is_nan() {
        return None;
    }
    const TWO_63: f64 = 9_223_372_036_854_775_808.0;
    if f >= TWO_63 {
        return Some(Ordering::Less);
    }
    if f < -TWO_63 {
        return Some(Ordering::Greater);
    }
    let t = f.trunc();
    let ti = t as i64;
    Some(match i.cmp(&ti) {
        Ordering::Equal => 0.0f64.partial_cmp(&(f - t)).unwrap_or(Ordering::Equal),
        other => other,
    })
}

/// Native `<` when both keys are native; `None` when Python must decide.
pub fn native_lt(a: Key, b: Key) -> Option<bool> {
    use Key::*;
    Some(match (a, b) {
        (Obj, _) | (_, Obj) => return None,
        (PInf, _) => false,
        (_, PInf) => true,
        (_, NInf) => false,
        (NInf, _) => true,
        (Int(x), Int(y)) => x < y,
        (Float(x), Float(y)) => x < y,
        (Int(x), Float(y)) => cmp_int_float(x, y) == Some(Ordering::Less),
        (Float(x), Int(y)) => cmp_int_float(y, x) == Some(Ordering::Greater),
    })
}

/// Native `==` when both keys are native; `None` when Python must decide.
pub fn native_eq(a: Key, b: Key) -> Option<bool> {
    use Key::*;
    Some(match (a, b) {
        (Obj, _) | (_, Obj) => return None,
        (PInf, PInf) | (NInf, NInf) => true,
        (PInf, _) | (_, PInf) | (NInf, _) | (_, NInf) => false,
        (Int(x), Int(y)) => x == y,
        (Float(x), Float(y)) => x == y,
        (Int(x), Float(y)) | (Float(y), Int(x)) => cmp_int_float(x, y) == Some(Ordering::Equal),
    })
}
