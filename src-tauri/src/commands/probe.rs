//! Sample command proving typed bindings generation (M0-P3.20).

use crate::errors::CommandError;
use crate::models::{ProbeRequest, ProbeResponse};
use crate::services::probe;

/// Sample probe command: trims the message and returns its character count.
///
/// Thin IPC entrypoint; validation lives in `services::probe`.
#[tauri::command]
pub fn probe_message(request: ProbeRequest) -> Result<ProbeResponse, CommandError> {
    probe::probe_message(request)
}
