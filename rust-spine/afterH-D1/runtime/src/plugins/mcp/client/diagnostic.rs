//! Connection diagnostics (packages/mcp/mcp-client/src/diagnostic.ts):
//! cause chains, request-failure classification, session-refusal tests and
//! secret redaction.
use crate::plugins::mcp::wire::error::{sdk_code, ErrorKind, ErrorValue, Mark};

/// `segmentOf`: one readable segment of the chain.
fn segment(value: &ErrorValue) -> String {
    if !value.is_error() {
        return value.message.clone();
    }
    let base = if value.name == "Error" || value.message.is_empty() {
        if value.message.is_empty() {
            value.name.clone()
        } else {
            value.message.clone()
        }
    } else {
        format!("{}: {}", value.name, value.message)
    };
    if !base.is_empty() && base != "Error" {
        return base;
    }
    value.errno.clone().unwrap_or_else(|| value.name.clone())
}

/// `describeError`: `outer, cause: inner, …`.
pub fn describe_error(error: &ErrorValue) -> String {
    let mut segments = vec![if error.is_error() { error.display() } else { error.message.clone() }];
    let mut current = error.cause.as_deref();
    let mut depth = 0;
    while let Some(cause) = current {
        depth += 1;
        if depth > 64 {
            break;
        }
        segments.push(segment(cause));
        current = cause.cause.as_deref();
    }
    let head = segments.remove(0);
    head + &segments.iter().map(|segment| format!(", cause: {segment}")).collect::<String>()
}

/// `redactSecrets`: longest first, each occurrence becomes `[redacted]`.
pub fn redact_secrets<'a>(text: &str, secrets: impl IntoIterator<Item = &'a String>) -> String {
    let mut sorted: Vec<&String> = secrets.into_iter().collect();
    sorted.sort_by_key(|secret| std::cmp::Reverse(secret.encode_utf16().count()));
    let mut out = text.to_owned();
    for secret in sorted {
        if !secret.is_empty() {
            out = out.replace(secret.as_str(), "[redacted]");
        }
    }
    out
}

/// `mcpRequestError(error, operation, redact)`.
pub fn mcp_request_error(error: &ErrorValue, operation: &str, redact: Option<&dyn Fn(&str) -> String>) -> ErrorValue {
    if error.is_local() {
        return error.clone();
    }
    let mut code = "MCP_REQUEST_FAILED";
    let mut detail = describe_error(error);
    match &error.kind {
        ErrorKind::Protocol { code: rpc, .. } => detail = format!("JSON-RPC error {rpc}: {}", error.message),
        ErrorKind::Sdk { code: sdk, .. } | ErrorKind::SdkHttp { code: sdk, .. } => {
            code = match sdk.as_str() {
                sdk_code::CONNECTION_CLOSED => "MCP_CONNECTION_CLOSED",
                sdk_code::REQUEST_TIMEOUT => "MCP_TIMEOUT",
                sdk_code::NOT_CONNECTED => "MCP_SERVER_UNAVAILABLE",
                sdk_code::INVALID_RESULT => "MCP_INVALID_RESULT",
                _ => code,
            };
            detail = format!("{sdk}: {}", error.message);
        }
        _ => {}
    }
    let message = format!("MCP {operation} failed: {detail}");
    match redact {
        None => ErrorValue::tool(message, code).with_cause(error.clone()),
        Some(redact) => ErrorValue::tool(redact(&message), code),
    }
}

/// `sessionRejected`: an HTTP 404 (or a 400 naming the session) answer to a POST.
pub fn session_rejected(error: &ErrorValue) -> bool {
    let ErrorKind::SdkHttp { code, status, text, .. } = &error.kind else {
        return false;
    };
    if code != sdk_code::CLIENT_HTTP_NOT_IMPLEMENTED {
        return false;
    }
    if *status == 404 {
        return true;
    }
    *status == 400
        && text.as_deref().is_some_and(|body| {
            let lower = body.to_lowercase();
            lower.contains("session") || lower.contains("not initialized")
        })
}

/// `eventStreamRefused`: the GET event stream was refused.
pub fn event_stream_refused(error: &ErrorValue) -> bool {
    matches!(&error.kind, ErrorKind::SdkHttp { code, .. } if code == sdk_code::CLIENT_HTTP_FAILED_TO_OPEN_STREAM)
}

/// `McpAuthorizationRequired(reason)`.
pub fn authorization_required(reason: &str) -> ErrorValue {
    ErrorValue::local(
        format!("MCP OAuth requires authorization: {reason}"),
        "MCP_AUTHORIZATION_REQUIRED",
    )
    .with_mark(Mark::AuthorizationRequired(reason.to_owned()))
}

/// `oauthFailure` without OAuth (this port refuses OAuth configurations):
/// only an already classified authorization failure counts.
pub fn oauth_failure(error: &ErrorValue) -> Option<ErrorValue> {
    match &error.mark {
        Mark::AuthorizationRequired(_) => Some(error.clone()),
        _ => None,
    }
}

/// `McpSessionRefused` (its replacement wait lives with the supervisor).
pub const SESSION_EXPIRED_NOT_RUN: &str = "MCP server session expired; this call was not run. A new call may succeed after the client reconnects. State the server kept for the expired session may be lost.";

pub fn session_refused() -> ErrorValue {
    ErrorValue::tool(SESSION_EXPIRED_NOT_RUN, "MCP_SERVER_UNAVAILABLE").with_mark(Mark::SessionRefused)
}

/// What requests still awaiting an answer report when the client closes a
/// connection whose session expired.
pub const SESSION_EXPIRED: &str = "MCP server session expired; this call returned no result and may not have run. A new call may succeed after the client reconnects. State the server kept for the expired session may be lost.";

/// `withDeadline`'s rejection.
pub fn timeout(message: &str) -> ErrorValue {
    ErrorValue::local(message, "MCP_TIMEOUT")
}
