//! Foundation layer: units, the error type and the design check record.
//!
//! Every other layer builds on these. Nothing here imports from the rest of
//! the crate.

pub mod check;
pub mod error;
pub mod units;
