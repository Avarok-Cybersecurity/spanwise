//! spanwise-core: interval set algebra with the semantics of portion 2.6.4, generic over bound
//! comparison ([`Order`]) and the two subclass hooks ([`Hooks`]). No I/O, no Python.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod algebra;
pub mod atomic;
pub mod index;
pub mod query;
pub mod sort;

pub use algebra::{complement, difference, intersection, normalize, sweep, union, Atoms};
pub use atomic::{
    plain_from_atomic, plain_mergeable, Atomic, Hooks, Order, Pieces, PlainHooks, Side,
};
pub use index::SlotIndex;
pub use query::{compare, compare_value, contains_value, equal, locate, Cmp, Ends};
