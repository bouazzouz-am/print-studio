//! Material consumption calculations (PRD §7.3–7.4).

pub mod roll;

pub use roll::{RollBreakdown, RollError, RollInput, RollPolicy, calculate_roll};
