//! Application services.
//!
//! Services orchestrate domain logic from `print-studio-core` and persistence
//! through `print-studio-db`, enforcing transactions, permissions, and
//! role-specific DTO mapping. Business rules belong in `core`; SQL belongs in
//! `db`.

pub mod probe;
