//! Original JSON response classifiers after the transport has supplied the body.
use super::{catalog, Schema};
use crate::wire::WireText;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Recognition {
    Text {
        text: WireText,
        #[serde(rename = "durationMs", skip_serializing_if = "Option::is_none")]
        duration_ms: Option<f64>,
    },
    Failed {
        code: &'static str,
        diagnostic: WireText,
    },
}

#[derive(Deserialize)]
struct Recognized {
    text: WireText,
    duration_ms: Option<f64>,
}

#[derive(Deserialize)]
struct Failure {
    error: Message,
}

#[derive(Deserialize)]
struct Message {
    message: WireText,
}

fn body(bytes: &[u8]) -> Option<Box<RawValue>> {
    serde_json::from_str(&String::from_utf8_lossy(bytes)).ok()
}

fn message(schema: &Schema, raw: &RawValue, limit: usize) -> Option<WireText> {
    let value = schema.parse(raw)?;
    let mut detail: Failure = serde_json::from_str(value.get()).ok()?;
    detail.error.message.0.truncate(limit);
    Some(detail.error.message)
}

/// Classify the decoded response consumed by the original recognition worker.
pub fn classify_recognition(status: u16, bytes: &[u8]) -> Recognition {
    let raw = body(bytes);
    if status == 200 {
        if let Some(p) = raw.as_deref().and_then(|v| catalog::RECOGNIZED.parse(v)) {
            let value: Recognized = serde_json::from_str(p.get()).expect("recognized schema");
            return Recognition::Text {
                text: value.text,
                duration_ms: value.duration_ms,
            };
        }
        return Recognition::Failed {
            code: "service-error",
            diagnostic: WireText("recognition result is invalid".encode_utf16().collect()),
        };
    }
    let mut diagnostic: Vec<_> = format!("HTTP {status}").encode_utf16().collect();
    if let Some(detail) = raw.as_deref().and_then(|v| {
        message(
            catalog::RECOGNITION_FAILURE,
            v,
            catalog::RECOGNITION_MESSAGE_LIMIT,
        )
    }) {
        diagnostic.extend(": ".encode_utf16());
        diagnostic.extend(detail.0);
    }
    Recognition::Failed {
        code: catalog::recognition_code(status),
        diagnostic: WireText(diagnostic),
    }
}

/// Extract the message from the complete body accepted by serviceMessage.
pub fn synthesis_error_message(bytes: &[u8]) -> Option<WireText> {
    if bytes.len() > catalog::SYNTHESIS_ERROR_LIMIT {
        return None;
    }
    message(
        catalog::SYNTHESIS_FAILURE,
        &body(bytes)?,
        catalog::SYNTHESIS_MESSAGE_LIMIT,
    )
}
