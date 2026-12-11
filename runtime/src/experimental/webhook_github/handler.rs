//! The GitHub webhook route (`packages/experimental/webhook-github/src/handler.ts` and the
//! config checks of `src/index.ts`).

use super::body::{read_bounded_utf8_body, ReceivedBody, WebhookHttpError};
use serde_json::Value;
use sha2::{Digest, Sha256};

/// One received request.
#[derive(Clone, Debug, Default)]
pub struct WebhookRequest {
    pub method: String,
    /// Header lines with lowercase names, in arrival order (`headersDistinct`).
    pub headers: Vec<(String, String)>,
    pub body: ReceivedBody,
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

/// `GitHubWebhookHandlerConfig` with the credential reference already named.
#[derive(Clone, Debug, PartialEq)]
pub struct HandlerConfig {
    pub source: String,
    pub max_body_bytes: f64,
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
    if a.len() != b.len() {
        return Ok(false);
    }
    Ok(a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0)
}

fn lossless(value: &Value) -> bool {
    match value {
        Value::Number(n) => n
            .as_f64()
            .is_some_and(|f| f.is_finite() && !(f == 0.0 && f.is_sign_negative())),
        Value::Array(items) => items.iter().all(lossless),
        Value::Object(map) => map.values().all(lossless),
        _ => true,
    }
}

/// `parsePayload`.
pub fn parse_payload(body: &str) -> Result<Value, WebhookHttpError> {
    let parsed: Value = match serde_json::from_str(body) {
        Ok(parsed) => parsed,
        // JSON.parse reads 1e400 as Infinity, which the lossless check refuses.
        Err(error) if error.to_string().starts_with("number out of range") => {
            return Err(WebhookHttpError::new(
                400,
                "GitHub webhook payload is not lossless JSON",
            ))
        }
        Err(_) => return Err(WebhookHttpError::new(400, "request body is not valid JSON")),
    };
    if !parsed.is_object() {
        return Err(WebhookHttpError::new(
            400,
            "GitHub webhook payload must be a JSON object",
        ));
    }
    if !lossless(&parsed) {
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
    request: &WebhookRequest,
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
        let mut received = request.body.clone();
        received.content_length = request.first("content-length").map(str::to_string);
        let (body, drained) = read_bounded_utf8_body(&received, config.max_body_bytes);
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
