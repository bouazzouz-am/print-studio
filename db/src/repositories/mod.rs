//! Explicit-SQL repositories over the migrated SQLite schema.
//!
//! Repositories exchange plain row records in primitive types and never own
//! business rules or transaction boundaries; services validate input, convert
//! rows to/from `core` types and models, and wrap calls in transactions.

pub mod settings;
pub mod users;
