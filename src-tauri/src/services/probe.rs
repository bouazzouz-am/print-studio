//! Sample service proving typed bindings (M0-P3.20; not a business service).

use crate::errors::{CommandError, ErrorCode};
use crate::models::{ProbeRequest, ProbeResponse};

/// Trims the probe message and returns it with its character count.
///
/// An empty (or whitespace-only) message maps to
/// [`ErrorCode::ProbeEmptyMessage`].
pub fn probe_message(request: ProbeRequest) -> Result<ProbeResponse, CommandError> {
    let trimmed = request.message.trim();
    if trimmed.is_empty() {
        return Err(CommandError::new(
            ErrorCode::ProbeEmptyMessage,
            "Message must not be empty.",
        ));
    }

    let char_count = u32::try_from(trimmed.chars().count()).unwrap_or(u32::MAX);
    Ok(ProbeResponse {
        message: trimmed.to_owned(),
        char_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_message_and_counts_characters() {
        let response = probe_message(ProbeRequest {
            message: "  Bonjour عربية  ".to_owned(),
        })
        .expect("non-empty message should succeed");

        assert_eq!(response.message, "Bonjour عربية");
        assert_eq!(response.char_count, 13);
    }

    #[test]
    fn rejects_empty_message_with_stable_code() {
        let error = probe_message(ProbeRequest {
            message: "   ".to_owned(),
        })
        .expect_err("blank message should be rejected");

        assert_eq!(error.code, ErrorCode::ProbeEmptyMessage);
        assert_eq!(
            serde_json::to_value(&error).expect("error serializes"),
            serde_json::json!({
                "code": "PROBE_EMPTY_MESSAGE",
                "message": "Message must not be empty."
            })
        );
    }

    #[test]
    fn response_serializes_camel_case() {
        let response = probe_message(ProbeRequest {
            message: "Dibond 3mm".to_owned(),
        })
        .expect("non-empty message should succeed");

        assert_eq!(
            serde_json::to_value(&response).expect("response serializes"),
            serde_json::json!({
                "message": "Dibond 3mm",
                "charCount": 10
            })
        );
    }
}
