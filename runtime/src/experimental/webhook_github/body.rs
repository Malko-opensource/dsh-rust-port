//! Bounded webhook body intake (`packages/experimental/webhook-github/src/body.ts`).

/// An HTTP failure the route answers with its status and message (`WebhookHttpError`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebhookHttpError {
    /// 400, 401, 405, 413, 415, or 503.
    pub status: u16,
    pub message: String,
}

impl WebhookHttpError {
    pub fn new(status: u16, message: &str) -> Self {
        Self {
            status,
            message: message.to_string(),
        }
    }
}

/// One request body as the server delivered it.
#[derive(Clone, Debug, Default)]
pub struct ReceivedBody {
    /// The `content-length` header, when the request carried one.
    pub content_length: Option<String>,
    pub chunks: Vec<Vec<u8>>,
    /// The stream failed after `chunks`.
    pub errored: bool,
    /// `request.complete`.
    pub complete: bool,
}

/// What the reader asks of the connection: drain the rest (`request.resume()`).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Drain(pub bool);

fn content_length(value: Option<&str>) -> Result<Option<f64>, WebhookHttpError> {
    let Some(value) = value else { return Ok(None) };
    let b = value.as_bytes();
    let valid = value == "0"
        || (!b.is_empty() && (b'1'..=b'9').contains(&b[0]) && b.iter().all(u8::is_ascii_digit));
    if !valid {
        return Err(WebhookHttpError::new(400, "invalid Content-Length"));
    }
    let length: f64 = value.parse().unwrap_or(f64::INFINITY);
    if !(length.is_finite() && length <= 9_007_199_254_740_991.0) {
        return Err(WebhookHttpError::new(413, "request body is too large"));
    }
    Ok(Some(length))
}

/// `readBoundedUtf8Body`: the body as UTF-8 within `max_body_bytes`, and whether the
/// connection must be drained.
pub fn read_bounded_utf8_body(
    body: &ReceivedBody,
    max_body_bytes: f64,
) -> (Result<String, WebhookHttpError>, Drain) {
    let declared = match content_length(body.content_length.as_deref()) {
        Ok(declared) => declared,
        Err(error) => return (Err(error), Drain(false)),
    };
    if declared.is_some_and(|d| d > max_body_bytes) {
        return (
            Err(WebhookHttpError::new(413, "request body is too large")),
            Drain(true),
        );
    }
    let mut bytes = Vec::new();
    for chunk in &body.chunks {
        if (bytes.len() + chunk.len()) as f64 > max_body_bytes {
            return (
                Err(WebhookHttpError::new(413, "request body is too large")),
                Drain(true),
            );
        }
        bytes.extend_from_slice(chunk);
    }
    if body.errored || !body.complete {
        return (
            Err(WebhookHttpError::new(400, "request body was aborted")),
            Drain(false),
        );
    }
    // TextDecoder fatal: invalid UTF-8 fails; a leading BOM is removed.
    match String::from_utf8(bytes) {
        Ok(text) => (
            Ok(text
                .strip_prefix('\u{feff}')
                .map(str::to_string)
                .unwrap_or(text)),
            Drain(false),
        ),
        Err(_) => (
            Err(WebhookHttpError::new(
                400,
                "request body is not valid UTF-8",
            )),
            Drain(false),
        ),
    }
}
