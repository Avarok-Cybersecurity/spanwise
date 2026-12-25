//! Setters of the read-only properties, raising the message a Python `property` without a
//! setter raises.

use crate::interval::Interval;
use pyo3::exceptions::PyAttributeError;
use pyo3::prelude::*;

fn refuse(slf: &Bound<'_, Interval>, name: &str, _value: &Bound<'_, PyAny>) -> PyResult<()> {
    Err(PyAttributeError::new_err(format!(
        "property '{name}' of '{}' object has no setter",
        slf.get_type().name()?
    )))
}

#[pymethods]
impl Interval {
    #[setter(left)]
    fn refuse_left(slf: &Bound<'_, Self>, value: &Bound<'_, PyAny>) -> PyResult<()> {
        refuse(slf, "left", value)
    }

    #[setter(lower)]
    fn refuse_lower(slf: &Bound<'_, Self>, value: &Bound<'_, PyAny>) -> PyResult<()> {
        refuse(slf, "lower", value)
    }

    #[setter(upper)]
    fn refuse_upper(slf: &Bound<'_, Self>, value: &Bound<'_, PyAny>) -> PyResult<()> {
        refuse(slf, "upper", value)
    }

    #[setter(right)]
    fn refuse_right(slf: &Bound<'_, Self>, value: &Bound<'_, PyAny>) -> PyResult<()> {
        refuse(slf, "right", value)
    }

    #[setter(empty)]
    fn refuse_empty(slf: &Bound<'_, Self>, value: &Bound<'_, PyAny>) -> PyResult<()> {
        refuse(slf, "empty", value)
    }

    #[setter(atomic)]
    fn refuse_atomic(slf: &Bound<'_, Self>, value: &Bound<'_, PyAny>) -> PyResult<()> {
        refuse(slf, "atomic", value)
    }

    #[setter(enclosure)]
    fn refuse_enclosure(slf: &Bound<'_, Self>, value: &Bound<'_, PyAny>) -> PyResult<()> {
        refuse(slf, "enclosure", value)
    }

    #[setter(_intervals)]
    fn refuse_intervals(slf: &Bound<'_, Self>, value: &Bound<'_, PyAny>) -> PyResult<()> {
        refuse(slf, "_intervals", value)
    }
}
