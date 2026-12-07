//! Presentation layer: the multi-line calculation reports.
//!
//! Each result type that an engineer files in a design note implements
//! `Display` here, away from the arithmetic that produces it. The layers
//! below never format a report, and this layer never calculates: it only
//! prints fields the result already carries.

mod canal;
mod planning;
mod works;
