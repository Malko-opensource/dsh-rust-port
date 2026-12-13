use super::{error_patterns, field, object, raw, Object, RawValue};
use regex::RegexSet;
use serde::Serialize;
use std::{fmt, sync::OnceLock};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderFailure {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "crate::wire::js_number_opt")]
    pub provider_retry_after_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offload_images: Option<u64>,
}

impl ProviderFailure {
    pub(crate) fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            status: None,
            request_id: None,
            provider_retry_after_ms: None,
            offload_images: None,
        }
    }
}

impl fmt::Display for ProviderFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message.fmt(formatter)
    }
}

impl std::error::Error for ProviderFailure {}

#[derive(Default)]
pub struct ProviderHeaders<'a> {
    pub retry_after: Option<&'a str>,
    pub request_id: Option<&'a str>,
}

fn retry_after(value: &str, now_ms: i64) -> Option<f64> {
    static NUMERIC: OnceLock<regex::Regex> = OnceLock::new();
    let numeric = NUMERIC.get_or_init(|| regex::Regex::new(r"^[0-9]+(?:\.[0-9]+)?$").unwrap());
    let delay = if numeric.is_match(value) {
        value.parse::<f64>().ok()? * 1000.0
    } else {
        let date = chrono::DateTime::parse_from_rfc2822(value).ok()?;
        date.timestamp_millis() as f64 - now_ms as f64
    };
    (delay.is_finite() && delay > 0.0).then_some(delay)
}

fn classify(
    envelope: Object,
    status: Option<u16>,
    headers: ProviderHeaders<'_>,
    now_ms: i64,
) -> ProviderFailure {
    static QUOTA: OnceLock<RegexSet> = OnceLock::new();
    static CONTEXT: OnceLock<RegexSet> = OnceLock::new();
    let error = object(raw(&envelope, "error")).unwrap_or_default();
    let message: String = field(&error, "message").unwrap_or_else(|| {
        format!(
            "DeepSeek Messages request failed ({})",
            status.map_or("stream error".into(), |code| code.to_string())
        )
    });
    let kind: String = field(&error, "type").unwrap_or_default();
    let code: String = field(&error, "code").unwrap_or_default();
    let detail = format!("{kind} {code} {message}");
    let code = if matches!(status, Some(401 | 403))
        || matches!(kind.as_str(), "authentication_error" | "permission_error")
    {
        "AUTH".to_owned()
    } else if status == Some(402)
        || QUOTA
            .get_or_init(|| RegexSet::new(error_patterns::QUOTA).unwrap())
            .is_match(&detail)
    {
        "QUOTA".to_owned()
    } else if status == Some(429) || kind == "rate_limit_error" {
        "RATE_LIMIT".to_owned()
    } else if CONTEXT
        .get_or_init(|| RegexSet::new(error_patterns::CONTEXT).unwrap())
        .is_match(&detail)
    {
        "CONTEXT_WINDOW_EXCEEDED".to_owned()
    } else if matches!(status, Some(400 | 413)) || kind == "invalid_request_error" {
        "INVALID_REQUEST".to_owned()
    } else if status.is_none_or(|code| code >= 500)
        || matches!(kind.as_str(), "api_error" | "overloaded_error")
    {
        "SERVER".to_owned()
    } else {
        format!("HTTP_{}", status.unwrap())
    };
    ProviderFailure {
        code,
        message,
        status,
        request_id: headers
            .request_id
            .filter(|value| !value.is_empty())
            .map(str::to_owned),
        provider_retry_after_ms: headers
            .retry_after
            .and_then(|value| retry_after(value, now_ms)),
        offload_images: None,
    }
}

/// The response status remains authoritative for non-JSON error pages.
pub fn provider_error(
    body: &[u8],
    status: u16,
    headers: ProviderHeaders<'_>,
    now_ms: i64,
) -> ProviderFailure {
    let envelope = serde_json::from_slice::<Box<RawValue>>(body)
        .ok()
        .and_then(|raw| object(Some(&raw)).ok())
        .unwrap_or_default();
    classify(envelope, Some(status), headers, now_ms)
}

pub(super) fn stream_error(envelope: Object) -> ProviderFailure {
    classify(envelope, None, ProviderHeaders::default(), 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_retry_metadata_and_declared_provider_failures() {
        let status = provider_error(
            b"<html>",
            429,
            ProviderHeaders {
                retry_after: Some("1.5"),
                request_id: Some("request"),
            },
            0,
        );
        assert_eq!(status.code, "RATE_LIMIT");
        assert_eq!(status.status, Some(429));
        assert_eq!(status.provider_retry_after_ms, Some(1500.0));
        assert_eq!(status.request_id.as_deref(), Some("request"));
        let context = provider_error(
            br#"{"error":{"code":"context_length_exceeded","message":"limit"}}"#,
            400,
            ProviderHeaders::default(),
            0,
        );
        assert_eq!(context.code, "CONTEXT_WINDOW_EXCEEDED");
        let quota = provider_error(
            br#"{"error":{"message":"Insufficient balance"}}"#,
            429,
            ProviderHeaders::default(),
            0,
        );
        assert_eq!(quota.code, "QUOTA");
    }
}
