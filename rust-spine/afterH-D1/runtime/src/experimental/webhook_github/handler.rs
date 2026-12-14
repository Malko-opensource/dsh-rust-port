//! The GitHub webhook route (`packages/experimental/webhook-github/src/handler.ts` and the
//! config checks of `src/index.ts`).

use super::body::{read_bounded_body, validate_max_body_bytes, WebhookHttpError};
use serde_json::Value;
use sha2::{Digest, Sha256};

/// One received request; the body is the connection's stream, read only as far as the limit allows.
pub struct WebhookRequest {
    pub method: String,
    /// Header lines with lowercase names, in arrival order (`headersDistinct`).
    pub headers: Vec<(String, String)>,
    pub body: Box<dyn std::io::Read + Send>,
}

impl WebhookRequest {
    fn first(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }
}

/// The response the route writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebhookResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
    /// The connection must drain the unread body (`request.resume()`).
    pub drain: bool,
}

/// A verified delivery for the webhook runtime (`VerifiedWebhookDelivery<'github'>`).
#[derive(Clone, Debug, PartialEq)]
pub struct GitHubDelivery {
    pub source: String,
    pub delivery_id: String,
    pub event_name: String,
    pub payload: Value,
    pub received_at: f64,
}

impl GitHubDelivery {
    /// The provider-neutral delivery `ctx.webhookRuntime.dispatch` receives: kind `github`, event
    /// `{ name, payload }`.
    pub fn into_verified(self) -> crate::experimental::webhook::VerifiedWebhookDelivery {
        let mut event = serde_json::Map::new();
        event.insert("name".into(), Value::String(self.event_name));
        event.insert("payload".into(), self.payload);
        crate::experimental::webhook::VerifiedWebhookDelivery {
            kind: "github".into(),
            source: self.source,
            delivery_id: self.delivery_id,
            event: Value::Object(event),
            received_at: self.received_at,
        }
    }
}

/// `HandlerHost::dispatch` for a [`crate::experimental::webhook::WebhookRuntime`].
pub fn runtime_dispatch(
    runtime: &crate::experimental::webhook::WebhookRuntime,
) -> impl FnMut(GitHubDelivery) -> Result<(), String> + '_ {
    move |delivery| runtime.dispatch(&delivery.into_verified())
}

/// `GitHubWebhookHandlerConfig` with the credential reference already named.
#[derive(Clone, Debug, PartialEq)]
pub struct HandlerConfig {
    pub source: String,
    pub max_body_bytes: f64,
}

impl HandlerConfig {
    /// A handler configuration whose `maxBodyBytes` passed the plugin's schema.
    pub fn new(source: &str, max_body_bytes: f64) -> Result<Self, String> {
        validate_max_body_bytes(max_body_bytes)?;
        Ok(Self {
            source: source.to_string(),
            max_body_bytes,
        })
    }
}

/// `assertConfig` of `src/index.ts`.
pub fn assert_config(source: &str, path: &str) -> Result<(), String> {
    let trimmed = source.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if trimmed != source || source.is_empty() {
        return Err("webhook-github source must be a non-empty trimmed string".into());
    }
    if !path.starts_with('/')
        || path == "/"
        || path.ends_with('/')
        || path.contains('?')
        || path.contains('#')
    {
        return Err("webhook-github path must be an absolute non-root pathname without a trailing slash, query, or fragment".into());
    }
    Ok(())
}

fn required_header(request: &WebhookRequest, name: &str) -> Result<String, WebhookHttpError> {
    let values: Vec<&str> = request
        .headers
        .iter()
        .filter(|(n, _)| n == name)
        .map(|(_, v)| v.as_str())
        .collect();
    match values.as_slice() {
        [value] if !value.trim().is_empty() => Ok(value.to_string()),
        _ => Err(WebhookHttpError::new(
            400,
            &format!("missing {name} header"),
        )),
    }
}

/// `isJsonContentType`.
pub fn is_json_content_type(value: Option<&str>) -> bool {
    let Some(value) = value else { return false };
    let parts: Vec<&str> = value.split(';').map(js_trim).collect();
    if parts[0].to_lowercase() != "application/json" {
        return false;
    }
    match parts.get(1) {
        None => true,
        Some(parameter) => {
            parts.len() == 2
                && matches!(
                    parameter.to_ascii_lowercase().as_str(),
                    "charset=utf-8" | "charset=\"utf-8\""
                )
        }
    }
}

fn js_trim(text: &str) -> &str {
    text.trim_matches(|c: char| {
        matches!(
            c,
            '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
                ..='\u{200a}'
                    | '\u{2028}'
                    | '\u{2029}'
                    | '\u{202f}'
                    | '\u{205f}'
                    | '\u{3000}'
                    | '\u{feff}'
        )
    })
}

/// HMAC-SHA256 as hex.
pub fn hmac_sha256_hex(key: &[u8], message: &[u8]) -> String {
    let mut block = [0u8; 64];
    if key.len() > 64 {
        block[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    let mut inner = Sha256::new();
    inner.update(block.map(|b| b ^ 0x36));
    inner.update(message);
    let mut outer = Sha256::new();
    outer.update(block.map(|b| b ^ 0x5c));
    outer.update(inner.finalize());
    outer
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// `@octokit/webhooks-methods` `verify`: `Err` where it throws (an empty secret, payload, or
/// signature), else a constant-time comparison with `sha256=<hex>`.
pub fn verify_signature(secret: &str, payload: &str, signature: &str) -> Result<bool, String> {
    if secret.is_empty() || payload.is_empty() || signature.is_empty() {
        return Err("[@octokit/webhooks-methods] secret, eventPayload & signature required".into());
    }
    let expected = format!(
        "sha256={}",
        hmac_sha256_hex(secret.as_bytes(), payload.as_bytes())
    );
    let (a, b) = (signature.as_bytes(), expected.as_bytes());
    // `Buffer.from(signature).length !== Buffer.from(expected).length` returns false before comparing; the
    // expected length (71 bytes) is public, so this early return reveals nothing about the secret.
    if a.len() != b.len() {
        return Ok(false);
    }
    Ok(constant_time_eq(a, b))
}

/// `crypto.timingSafeEqual` for equal-length inputs: every byte is visited and folded without a data-dependent
/// branch; `black_box` keeps the optimizer from turning the fold into an early-exit comparison. (The `subtle`
/// crate is in the lock file only transitively; the runtime manifest is not this module's to change.)
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    assert_eq!(a.len(), b.len(), "constant_time_eq needs equal lengths");
    let mut difference = 0u8;
    for i in 0..a.len() {
        difference |= std::hint::black_box(a[i] ^ b[i]);
    }
    std::hint::black_box(difference) == 0
}

/// `JSON.parse` number semantics over `serde_json`: every number becomes the nearest `f64` (so
/// `9007199254740993` reads as `9007199254740992`), kept as an integer when it is one that fits `i64`.
fn js_numbers(value: Value) -> Value {
    match value {
        Value::Number(n) => {
            let f = n.as_f64().unwrap_or(f64::NAN);
            if f.fract() == 0.0 && f.abs() < 9.223_372_036_854_775e18 {
                Value::Number((f as i64).into())
            } else {
                serde_json::Number::from_f64(f).map_or(Value::Null, Value::Number)
            }
        }
        Value::Array(items) => Value::Array(items.into_iter().map(js_numbers).collect()),
        Value::Object(map) => {
            Value::Object(map.into_iter().map(|(k, v)| (k, js_numbers(v))).collect())
        }
        other => other,
    }
}

/// Number tokens `JSON.parse` would read as `±Infinity` or `-0`, which `snapshotJsonValue` refuses in the parsed
/// value: each is replaced by a marker string, so the syntax and shape checks run first and the check sees only the
/// values that survive parsing (a repeated key keeps its last value). The marker carries the body's SHA-256, which
/// the body cannot contain. Returns the text and its marker, when any token was replaced.
fn neutralize_lossy_numbers(body: &str) -> (std::borrow::Cow<'_, str>, Option<String>) {
    fn json_number(token: &str) -> bool {
        let b = token.as_bytes();
        let mut i = 0;
        if b.get(i) == Some(&b'-') {
            i += 1;
        }
        match b.get(i) {
            Some(b'0') => i += 1,
            Some(b'1'..=b'9') => {
                while b.get(i).is_some_and(u8::is_ascii_digit) {
                    i += 1;
                }
            }
            _ => return false,
        }
        if b.get(i) == Some(&b'.') {
            i += 1;
            let start = i;
            while b.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1;
            }
            if i == start {
                return false;
            }
        }
        if matches!(b.get(i), Some(b'e' | b'E')) {
            i += 1;
            if matches!(b.get(i), Some(b'+' | b'-')) {
                i += 1;
            }
            let start = i;
            while b.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1;
            }
            if i == start {
                return false;
            }
        }
        i == b.len()
    }
    let bytes = body.as_bytes();
    let marker = format!(
        "\u{FDD0}lossy-{}",
        Sha256::digest(body.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
    let mut out: Option<String> = None;
    let mut copied = 0;
    let mut i = 0;
    let mut in_string = false;
    while i < bytes.len() {
        let c = bytes[i];
        if in_string {
            match c {
                b'\\' => i += 2,
                b'"' => {
                    in_string = false;
                    i += 1;
                }
                _ => i += 1,
            }
            continue;
        }
        if c == b'"' {
            in_string = true;
            i += 1;
            continue;
        }
        if c == b'-' || c.is_ascii_digit() {
            let start = i;
            while i < bytes.len()
                && matches!(bytes[i], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
            {
                i += 1;
            }
            let token = &body[start..i];
            if json_number(token) {
                let f: f64 = token.parse().unwrap_or(f64::NAN);
                if !f.is_finite() || (f == 0.0 && f.is_sign_negative()) {
                    let text = out.get_or_insert_with(String::new);
                    text.push_str(&body[copied..start]);
                    text.push('"');
                    text.push_str(&marker);
                    text.push('"');
                    copied = i;
                }
            }
            continue;
        }
        i += 1;
    }
    match out {
        Some(mut text) => {
            text.push_str(&body[copied..]);
            (std::borrow::Cow::Owned(text), Some(marker))
        }
        None => (std::borrow::Cow::Borrowed(body), None),
    }
}

/// Whether a replaced token survived parsing somewhere in `value`.
fn holds_marker(value: &Value, marker: &str) -> bool {
    let mut todo = vec![value];
    while let Some(value) = todo.pop() {
        match value {
            Value::String(s) if s == marker => return true,
            Value::Array(items) => todo.extend(items),
            Value::Object(map) => todo.extend(map.values()),
            _ => {}
        }
    }
    false
}

/// `parsePayload`: syntax (`JSON.parse`), then shape (a JSON object), then losslessness of the parsed object
/// (`snapshotJsonValue`: no `±Infinity` or `-0`), with JavaScript number values.
pub fn parse_payload(body: &str) -> Result<Value, WebhookHttpError> {
    // `JSON.parse` judges the body as sent: the syntax is checked before any number is rewritten, so a rewrite
    // cannot make malformed JSON (an unquoted numeric key) legal. Skipping values only scans them, so `1e400` passes
    // here as it does in JavaScript.
    if serde_json::from_str::<serde::de::IgnoredAny>(body).is_err() {
        return Err(WebhookHttpError::new(400, "request body is not valid JSON"));
    }
    let (text, marker) = neutralize_lossy_numbers(body);
    let parsed: Value = match serde_json::from_str(&text) {
        Ok(parsed) => js_numbers(parsed),
        Err(_) => return Err(WebhookHttpError::new(400, "request body is not valid JSON")),
    };
    if !parsed.is_object() {
        return Err(WebhookHttpError::new(
            400,
            "GitHub webhook payload must be a JSON object",
        ));
    }
    if marker.is_some_and(|marker| holds_marker(&parsed, &marker)) {
        return Err(WebhookHttpError::new(
            400,
            "GitHub webhook payload is not lossless JSON",
        ));
    }
    Ok(parsed)
}

/// What the host gives the handler for one request.
pub struct HandlerHost<'a> {
    /// Resolve the webhook secret: `Err` when the credential store fails.
    pub resolve_secret: &'a mut dyn FnMut() -> Result<Option<String>, String>,
    /// `ctx.webhookRuntime.dispatch`: `Err` when the runtime is unavailable.
    pub dispatch: &'a mut dyn FnMut(GitHubDelivery) -> Result<(), String>,
    /// `ctx.logger.warn`.
    pub warn: &'a mut dyn FnMut(&str),
    pub now: f64,
}

/// `createGitHubWebhookHandler(...)(request, response)`.
pub fn handle(
    config: &HandlerConfig,
    request: &mut WebhookRequest,
    host: HandlerHost<'_>,
) -> WebhookResponse {
    let mut headers = Vec::new();
    let mut drain = false;
    let outcome = (|| -> Result<Result<(), WebhookHttpError>, ()> {
        if request.method != "POST" {
            headers.push(("allow".to_string(), "POST".to_string()));
            return Ok(Err(WebhookHttpError::new(405, "method not allowed")));
        }
        if !is_json_content_type(request.first("content-type")) {
            return Ok(Err(WebhookHttpError::new(
                415,
                "content type must be application/json",
            )));
        }
        let content_length = request.first("content-length").map(str::to_string);
        let (body, drained) = read_bounded_body(
            content_length.as_deref(),
            &mut *request.body,
            config.max_body_bytes,
        );
        drain = drained.0;
        let body = match body {
            Ok(body) => body,
            Err(error) => return Ok(Err(error)),
        };
        let header = |name| required_header(request, name);
        let (signature, delivery_id, event_name) = match (
            header("x-hub-signature-256"),
            header("x-github-delivery"),
            header("x-github-event"),
        ) {
            (Ok(s), Ok(d), Ok(e)) => (s, d, e),
            (Err(e), _, _) | (_, Err(e), _) | (_, _, Err(e)) => return Ok(Err(e)),
        };
        let secret = match (host.resolve_secret)() {
            Ok(Some(secret)) if !secret.is_empty() => secret,
            Ok(_) => {
                return Ok(Err(WebhookHttpError::new(
                    503,
                    "GitHub webhook secret is unavailable",
                )))
            }
            Err(_) => return Err(()),
        };
        if !verify_signature(&secret, &body, &signature).unwrap_or(false) {
            return Ok(Err(WebhookHttpError::new(401, "invalid webhook signature")));
        }
        let payload = match parse_payload(&body) {
            Ok(payload) => payload,
            Err(error) => return Ok(Err(error)),
        };
        let delivery = GitHubDelivery {
            source: config.source.clone(),
            delivery_id,
            event_name,
            payload,
            received_at: host.now,
        };
        if (host.dispatch)(delivery).is_err() {
            (host.warn)("webhook-github: dispatch unavailable");
            return Ok(Err(WebhookHttpError::new(
                503,
                "webhook runtime is unavailable",
            )));
        }
        Ok(Ok(()))
    })();
    let (status, body) = match outcome {
        Ok(Ok(())) => (202, None),
        Ok(Err(error)) => (error.status, Some(error.message)),
        Err(()) => {
            (host.warn)("webhook-github: request failed");
            (503, Some("webhook ingress is unavailable".to_string()))
        }
    };
    if body.is_some() {
        headers.push(("content-type".into(), "text/plain; charset=utf-8".into()));
    }
    WebhookResponse {
        status,
        headers,
        body: body.unwrap_or_default(),
        drain,
    }
}
