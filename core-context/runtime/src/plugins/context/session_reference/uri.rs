//! `uri.ts`: `dsh-session:` URIs and inline `@[label](uri)` mentions.
use base64::Engine;
use serde_json::Value;
use std::sync::LazyLock;

pub const SESSION_REFERENCE_SCHEME: &str = "dsh-session:";

/// One reference: a session id and its display label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionReferenceInput {
    pub session_id: String,
    pub label: Option<String>,
}

fn json_string(text: &str) -> String {
    Value::String(text.to_owned()).to_string()
}

/// `encodeSessionReferenceUri`: base64url of the JSON-encoded id.
pub fn encode_session_reference_uri(session_id: &str) -> String {
    let payload = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(json_string(session_id));
    format!("{SESSION_REFERENCE_SCHEME}{payload}")
}

fn invalid_uri(uri: &str) -> String {
    format!("invalid session reference URI {}", json_string(uri))
}

/// `decodeSessionReferenceUri`: only the canonical encoding of a string id.
pub fn decode_session_reference_uri(uri: &str) -> Result<String, String> {
    let Some(payload) = uri.strip_prefix(SESSION_REFERENCE_SCHEME) else {
        return Err(invalid_uri(uri));
    };
    if payload.is_empty() || !payload.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {
        return Err(invalid_uri(uri));
    }
    // Node decodes leniently, but any non-canonical payload fails the
    // re-encoding check below, so a strict decoder reaches the same outcome.
    let engine = base64::engine::GeneralPurpose::new(
        &base64::alphabet::URL_SAFE,
        base64::engine::GeneralPurposeConfig::new()
            .with_decode_padding_mode(base64::engine::DecodePaddingMode::Indifferent)
            .with_decode_allow_trailing_bits(true),
    );
    let bytes = engine.decode(payload).map_err(|_| invalid_uri(uri))?;
    let text = String::from_utf8_lossy(&bytes);
    let Ok(Value::String(session_id)) = serde_json::from_str::<Value>(&text) else {
        return Err(invalid_uri(uri));
    };
    if encode_session_reference_uri(&session_id) != uri {
        return Err(invalid_uri(uri));
    }
    Ok(session_id)
}

fn escape_label(label: &str) -> String {
    let mut out = String::with_capacity(label.len());
    for c in label.chars() {
        if c == '\\' || c == ']' {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// `unescapeLabel`: `\\(.)` → `$1` (`.` excludes JS line terminators).
fn unescape_label(label: &str) -> String {
    let mut out = String::with_capacity(label.len());
    let mut chars = label.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(&next) = chars.peek() {
                if !matches!(next, '\n' | '\r' | '\u{2028}' | '\u{2029}') {
                    out.push(next);
                    chars.next();
                    continue;
                }
            }
        }
        out.push(c);
    }
    out
}

/// `formatSessionReferenceMention`.
pub fn format_session_reference_mention(reference: &SessionReferenceInput) -> String {
    let label = escape_label(reference.label.as_deref().unwrap_or(&reference.session_id));
    format!("@[{label}]({})", encode_session_reference_uri(&reference.session_id))
}

// `/@\[((?:\\.|[^\\\]])*)\]\((dsh-session:[^\s)]*)\)|(dsh-session:[A-Za-z0-9_-]+)/gu`,
// with JS `.` (no line terminators) and JS `\s` (Unicode White_Space plus U+FEFF).
static MENTION: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(
        r"@\[((?:\\[^\n\r\x{2028}\x{2029}]|[^\\\]])*)\]\((dsh-session:[^\s\x{FEFF})]*)\)|(dsh-session:[A-Za-z0-9_-]+)",
    )
    .expect("mention pattern")
});

/// `parseSessionReferenceText`: mentions become `@label`; references in order.
pub fn parse_session_reference_text(text: &str) -> Result<(String, Vec<SessionReferenceInput>), String> {
    let mut references = Vec::new();
    let mut rendered = String::with_capacity(text.len());
    let mut last = 0;
    for captures in MENTION.captures_iter(text) {
        let whole = captures.get(0).expect("match");
        rendered.push_str(&text[last..whole.start()]);
        last = whole.end();
        let uri = captures.get(2).or_else(|| captures.get(3)).expect("one URI group").as_str();
        let session_id = decode_session_reference_uri(uri)?;
        let label = match captures.get(1) {
            Some(raw) => unescape_label(raw.as_str()),
            None => session_id.clone(),
        };
        rendered.push('@');
        rendered.push_str(&label);
        references.push(SessionReferenceInput { session_id, label: Some(label) });
    }
    rendered.push_str(&text[last..]);
    Ok((rendered, references))
}
