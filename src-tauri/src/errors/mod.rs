//! Typed, serializable error types.
//!
//! Errors crossing the Tauri boundary are explicit enums/structs with stable
//! codes and safe messages; no panics, `unwrap`, or `expect` in production
//! paths, and no leaking of sensitive values (costs, hashes, paths).

use std::fmt;

use serde::{Deserialize, Serialize};
use specta::Type;

/// Stable, machine-readable error codes crossing the IPC boundary.
///
/// Serialized in `SCREAMING_SNAKE_CASE`; the frontend maps them to localized
/// catalog entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    /// The sample probe received an empty message (M0-P3.20).
    ProbeEmptyMessage,
    /// Fallback code for failures that must not leak internal details.
    Internal,
}

/// Error payload returned by Tauri commands.
///
/// Wire shape: `{ "code": "SCREAMING_SNAKE_CASE", "message": "safe text" }`.
/// With tauri-specta's `ErrorHandlingMode::Result`, generated bindings return
/// `{ status: "ok", data } | { status: "error", error }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CommandError {
    pub code: ErrorCode,
    pub message: String,
}

impl CommandError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.code, self.message)
    }
}

impl std::error::Error for CommandError {}
