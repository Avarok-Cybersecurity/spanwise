//! `spanwise._spanwise`: the PyO3 extension holding the `Interval` class, bound keys, the
//! comparison and hook adapters, and the slot store behind `IntervalDict`.
#![forbid(unsafe_code)]

mod bound;
mod hooks;
mod interval;
mod ops;
mod order;
mod readonly;
mod registry;
mod seq;
mod store;
mod store_assign;
mod store_query;

use pyo3::prelude::*;

#[pymodule]
fn _spanwise(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<interval::Interval>()?;
    m.add_class::<store::SlotStore>()?;
    m.add_function(wrap_pyfunction!(registry::_register, m)?)?;
    m.add_function(wrap_pyfunction!(seq::_raw_interval, m)?)?;
    Ok(())
}
