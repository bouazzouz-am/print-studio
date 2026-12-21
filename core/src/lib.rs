//! Pure domain layer for Print Studio.
//!
//! This crate holds deterministic business logic only: integer money/quantity
//! arithmetic, costing, pricing, stock/FIFO, numbering, permissions, and audit
//! rules. It must never depend on Tauri, the frontend, or the database layer.
//!
//! All money values are integer centimes (`i64`), percentages basis points
//! (`i32`), dimensions millimetres (`i64`), quantities milli-units (`i64`), and
//! unit costs milli-centimes (`i64`); intermediate math uses `i128` and
//! half-up rounding. No `f32`/`f64` in money, quantity, or percentage paths.

#![forbid(unsafe_code)]

pub mod breakdown;
pub mod imposition;
pub mod materials;
pub mod num;
pub mod operations;
pub mod pricing;
pub mod rounding;
pub mod stock;

pub use num::{BasisPoints, Centimes, MilliCentimes, MilliUnits, Millimetres};
pub use rounding::{
    div_ceil, div_floor, div_round_half_up, mul_div_ceil, mul_div_round_half_up, round_to_step,
};
