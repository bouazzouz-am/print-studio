//! Models and DTOs exchanged with the frontend.
//!
//! Role-specific DTOs omit forbidden fields (for Commercial/Opérateur, cost and
//! margin fields are absent from the serialized payload, not hidden in the UI).
//! Persistence types from `print-studio-db` are never exposed directly.
