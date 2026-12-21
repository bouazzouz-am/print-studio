//! Typed, serializable error types.
//!
//! Errors crossing the Tauri boundary are explicit enums/structs with stable
//! codes and safe messages; no panics, `unwrap`, or `expect` in production
//! paths, and no leaking of sensitive values (costs, hashes, paths).
