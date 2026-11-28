//! tool_core: every rule of Cube Circles.
//!
//! Builder requirement: this crate performs no input or output. It takes
//! values and returns values, so `cargo test` reaches every rule without a
//! browser. `tests/boundary.rs` enforces that, along with the dependency
//! allowlist and the reference ban on floats, hash maps and clocks.

pub mod api;
pub mod econ;
pub mod glossary;
pub mod layout;
pub mod observer;
pub mod page;
pub mod rng;
pub mod stats;
pub mod view;
