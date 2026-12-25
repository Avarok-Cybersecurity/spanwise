//! Set operations, containment, overlap, adjacency and comparisons of `Interval`.

use crate::hooks::PyHooks;
use crate::interval::{make, Interval};
use crate::order::PyOrder;
use pyo3::basic::CompareOp;
use pyo3::exceptions::{PyDeprecationWarning, PyTypeError};
use pyo3::prelude::*;
use pyo3::types::PyTuple;
use spanwise_core::{
    compare, compare_value, complement, contains_value, difference, equal, intersection, union,
    Cmp, Ends,
};

type Op = fn(
    &PyOrder<'_>,
    &Bound<'_, Interval>,
    &Bound<'_, Interval>,
) -> PyResult<Vec<crate::bound::PyAtomic>>;

fn union_atoms(
    o: &PyOrder<'_>,
    a: &Bound<'_, Interval>,
    b: &Bound<'_, Interval>,
) -> PyResult<Vec<crate::bound::PyAtomic>> {
    let h = PyHooks::of_obj(o, a.as_any())?;
    union(o, &h, &a.borrow().atoms, &b.borrow().atoms)
}

pub fn and_atoms(
    o: &PyOrder<'_>,
    a: &Bound<'_, Interval>,
    b: &Bound<'_, Interval>,
) -> PyResult<Vec<crate::bound::PyAtomic>> {
    let ha = PyHooks::of_obj(o, a.as_any())?;
    let disjoint = ha.is_plain() && PyHooks::of_obj(o, b.as_any())?.is_plain();
    intersection(o, &ha, &a.borrow().atoms, &b.borrow().atoms, disjoint)
}

fn sub_atoms(
    o: &PyOrder<'_>,
    a: &Bound<'_, Interval>,
    b: &Bound<'_, Interval>,
) -> PyResult<Vec<crate::bound::PyAtomic>> {
    let ha = PyHooks::of_obj(o, a.as_any())?;
    let hb = PyHooks::of_obj(o, b.as_any())?;
    let disjoint = ha.is_plain() && hb.is_plain();
    difference(o, &ha, &hb, &a.borrow().atoms, &b.borrow().atoms, disjoint)
}

/// Applies `op` and wraps the result in `type(a)`; `NotImplemented` for a non-interval `b`.
fn binop<'py>(a: &Bound<'py, Interval>, b: &Bound<'py, PyAny>, op: Op) -> PyResult<Py<PyAny>> {
    let py = a.py();
    let b = match b.cast::<Interval>() {
        Ok(b) => b,
        Err(_) => return Ok(py.NotImplemented()),
    };
    let o = PyOrder::new(py)?;
    let atoms = op(&o, a, b)?;
    Ok(make(py, &a.get_type(), atoms)?.unbind())
}

pub fn and_empty(
    o: &PyOrder<'_>,
    a: &Bound<'_, Interval>,
    b: &Bound<'_, Interval>,
) -> PyResult<bool> {
    Ok(and_atoms(o, a, b)?.is_empty())
}

fn type_name(obj: &Bound<'_, PyAny>) -> PyResult<String> {
    Ok(obj.get_type().name()?.to_string())
}

fn ends(i: &Interval) -> Option<Ends<'_, crate::bound::PyBound, Py<PyAny>>> {
    Ends::of(&i.atoms)
}

fn cmp_of(op: CompareOp) -> Cmp {
    match op {
        CompareOp::Lt => Cmp::Lt,
        CompareOp::Le => Cmp::Le,
        CompareOp::Gt => Cmp::Gt,
        _ => Cmp::Ge,
    }
}

#[pymethods]
impl Interval {
    fn __or__(slf: &Bound<'_, Self>, other: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        binop(slf, other, union_atoms)
    }

    fn __and__(slf: &Bound<'_, Self>, other: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        binop(slf, other, and_atoms)
    }

    fn __sub__(slf: &Bound<'_, Self>, other: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
        binop(slf, other, sub_atoms)
    }

    fn union<'py>(
        slf: &Bound<'py, Self>,
        other: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        slf.as_any().bitor(other)
    }

    fn intersection<'py>(
        slf: &Bound<'py, Self>,
        other: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        slf.as_any().bitand(other)
    }

    fn difference<'py>(
        slf: &Bound<'py, Self>,
        other: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        slf.as_any().sub(other)
    }

    fn __invert__<'py>(slf: &Bound<'py, Self>) -> PyResult<Bound<'py, PyAny>> {
        let o = PyOrder::new(slf.py())?;
        let h = PyHooks::of_obj(&o, slf.as_any())?;
        let atoms = complement(&o, &h, &slf.borrow().atoms)?;
        make(slf.py(), &slf.get_type(), atoms)
    }

    #[pyo3(signature = (*args))]
    fn complement<'py>(
        slf: &Bound<'py, Self>,
        args: &Bound<'py, PyTuple>,
    ) -> PyResult<Bound<'py, PyAny>> {
        if !args.is_empty() {
            return Err(PyTypeError::new_err(format!(
                "Interval.complement() takes 1 positional argument but {} were given",
                args.len() + 1
            )));
        }
        Self::__invert__(slf)
    }

    fn __contains__(slf: &Bound<'_, Self>, item: &Bound<'_, PyAny>) -> PyResult<bool> {
        let o = PyOrder::new(slf.py())?;
        if let Ok(i) = item.cast::<Interval>() {
            let inter = and_atoms(&o, slf, i)?;
            return equal(&o, &inter, &i.borrow().atoms);
        }
        contains_value(&o, &slf.borrow().atoms, &o.bound(item))
    }

    fn contains(slf: &Bound<'_, Self>, item: &Bound<'_, PyAny>) -> PyResult<bool> {
        Self::__contains__(slf, item)
    }

    fn overlaps(slf: &Bound<'_, Self>, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let other = other.cast::<Interval>().map_err(|_| {
            let t = other
                .get_type()
                .repr()
                .map(|r| r.to_string())
                .unwrap_or_default();
            let r = other.repr().map(|r| r.to_string()).unwrap_or_default();
            PyTypeError::new_err(format!("Unsupported type {t} for {r}"))
        })?;
        let o = PyOrder::new(slf.py())?;
        Ok(!and_empty(&o, slf, other)?)
    }

    fn adjacent(slf: &Bound<'_, Self>, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        let b = other.cast::<Interval>().map_err(|_| {
            PyTypeError::new_err(format!(
                "unsupported operand type(s) for &: '{}' and '{}'",
                type_name(slf.as_any()).unwrap_or_default(),
                type_name(other).unwrap_or_default()
            ))
        })?;
        let o = PyOrder::new(slf.py())?;
        Ok(and_empty(&o, slf, b)? && union_atoms(&o, slf, b)?.len() <= 1)
    }

    fn __richcmp__(
        slf: &Bound<'_, Self>,
        other: &Bound<'_, PyAny>,
        op: CompareOp,
    ) -> PyResult<Py<PyAny>> {
        let py = slf.py();
        let o = PyOrder::new(py)?;
        let me = slf.borrow();
        let result = match (op, other.cast::<Interval>()) {
            (CompareOp::Eq | CompareOp::Ne, Err(_)) => return Ok(py.NotImplemented()),
            (CompareOp::Eq, Ok(b)) => equal(&o, &me.atoms, &b.borrow().atoms)?,
            (CompareOp::Ne, Ok(b)) => !equal(&o, &me.atoms, &b.borrow().atoms)?,
            (op, Ok(b)) => compare(&o, cmp_of(op), ends(&me), ends(&b.borrow()))?,
            (op, Err(_)) => {
                PyErr::warn(
                    py,
                    &py.get_type::<PyDeprecationWarning>(),
                    c"Comparing an interval and a value is deprecated. Convert value to singleton first.",
                    1,
                )?;
                compare_value(&o, cmp_of(op), ends(&me), &o.bound(other))?
            }
        };
        Ok(pyo3::types::PyBool::new(py, result)
            .to_owned()
            .into_any()
            .unbind())
    }
}
