//! Stock consumption primitives (PRD §7.6).

pub mod fifo;

pub use fifo::{FifoConsumption, FifoError, FifoMovement, StockLot, consume_fifo};
