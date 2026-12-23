//! DTOs for the sample bindings probe command (M0-P3.20).

use serde::{Deserialize, Serialize};
use specta::Type;

/// Input of the sample probe command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProbeRequest {
    pub message: String,
}

/// Typed response of the sample probe command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProbeResponse {
    pub message: String,
    pub char_count: u32,
}
