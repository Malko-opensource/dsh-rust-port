//! `@deepseek-ai/dsh-web-fetch-http` (packages/web/web-fetch-http/src): the
//! local HTTP fetch provider `http`.
//!
//! Design note (original 841f76d → Rust):
//! - `policy.ts` → the URL, content-type and charset helpers below;
//!   `transport-failure.ts` → [`classify_transport_failure`] over a
//!   [`Cause`] chain, which is how a `reqwest` error (and its `source()`
//!   chain) is described; `provider.ts` → [`HttpFetchProvider`]; `index.ts`
//!   → [`HttpFetchPlugin`].
//! - undici `fetch` → `reqwest` with automatic redirects off. The request
//!   future runs on the runtime thread (tokio I/O); only name resolution uses
//!   the resolver's own blocking pool, as libuv does (thread policy).
//! - Known differences:
//!   - Charsets: UTF-8, UTF-16LE/BE and windows-1252 (with every WHATWG
//!     label of those, `latin1`/`ascii`/`iso-8859-1` included) decode; any
//!     other declared charset is rejected as unsupported, where the original
//!     decodes it (no `encoding_rs` in this build).
//!   - Transport-failure details name the Rust error text, not undici's;
//!     the codes and the classification rules are the original's.
//!   - Proxies: `reqwest`'s environment/system proxy stands in for the
//!     dispatcher the original's launcher installs (proxy.spec).
//!   - `maxBodyChars` cuts at a UTF-16 boundary but never splits a
//!     surrogate pair (a Rust string cannot hold half of one).
use super::runtime::{WebError, WebFetchBody, WebFetchProvider, WebFetchRequest, WebFetchResult, WebRuntime};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::Signal;
use crate::plugin_host::{BoxFuture, Context};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;
use url::Url;

pub const LOCAL_FETCH_PROVIDER_ID: &str = "http";
pub const DEFAULT_USER_AGENT: &str = "deepseek-harness/0.0.1 (+https://github.com/deepseek-ai)";
pub const WEB_FETCH_MAX_URL_LENGTH: usize = 2048;
const MAX_NODE_TIMER_DELAY_MS: f64 = 2_147_483_647.0;

// ---- policy.ts ----

/// `parseFetchUrl`: an absolute http(s) URL without credentials.
pub fn parse_fetch_url(input: &str) -> Result<Url, WebError> {
    let url = Url::parse(input)
        .map_err(|_| WebError::new(format!("invalid URL: {input}"), "WEB_INVALID_URL"))?;
    if url.scheme() != "http" && url.scheme() != "https" {
        return Err(WebError::new(
            format!(
                "unsupported URL scheme \"{}:\" (only http and https are allowed)",
                url.scheme()
            ),
            "WEB_INVALID_URL",
        ));
    }
    if !url.username().is_empty() || url.password().is_some_and(|password| !password.is_empty()) {
        return Err(WebError::new("credentials in URLs are not allowed", "WEB_BLOCKED_URL"));
    }
    Ok(url)
}

/// `validateFetchUrl`: the length bound (UTF-16 units), then `parseFetchUrl`.
pub fn validate_fetch_url(input: &str) -> Result<Url, WebError> {
    if input.encode_utf16().count() > WEB_FETCH_MAX_URL_LENGTH {
        return Err(WebError::new(
            format!("URL exceeds the maximum length of {WEB_FETCH_MAX_URL_LENGTH}"),
            "WEB_INVALID_URL",
        ));
    }
    parse_fetch_url(input)
}

/// `isSameOrigin`: protocol, hostname and port (default ports elided).
pub fn is_same_origin(a: &Url, b: &Url) -> bool {
    a.scheme() == b.scheme() && a.host_str() == b.host_str() && a.port() == b.port()
}

/// `url.origin`.
fn origin(url: &Url) -> String {
    url.origin().ascii_serialization()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FetchableKind {
    Html,
    Text,
}

/// `classifyContentType`.
pub fn classify_content_type(content_type: Option<&str>) -> Option<FetchableKind> {
    let raw = content_type.unwrap_or("");
    let mime = raw.split(';').next().unwrap_or("");
    let mime = js_trim(mime).to_lowercase();
    if mime == "text/html" || mime == "application/xhtml+xml" {
        return Some(FetchableKind::Html);
    }
    if mime.starts_with("text/")
        || mime == "application/json"
        || mime == "application/xml"
        || mime.ends_with("+json")
        || mime.ends_with("+xml")
    {
        return Some(FetchableKind::Text);
    }
    None
}

fn js_trim(text: &str) -> &str {
    text.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}')
}

/// `parseCharset`: `/;\s*charset\s*=\s*"?([^";]+)"?/i`, trimmed and lowercased.
pub fn parse_charset(content_type: Option<&str>) -> Option<String> {
    let re = regex::Regex::new(r#"(?i);\s*charset\s*=\s*"?([^";]+)"?"#).unwrap();
    let captures = re.captures(content_type.unwrap_or(""))?;
    Some(js_trim(captures.get(1)?.as_str()).to_lowercase())
}

/// The decoders this build has (`TextDecoder` encodings).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    Utf16Le,
    Utf16Be,
    Windows1252,
}

/// WHATWG Encoding label lookup, restricted to the encodings above.
fn encoding_for_label(label: &str) -> Option<Encoding> {
    // TextDecoder strips ASCII whitespace and compares case-insensitively.
    let label = label
        .trim_matches(|c: char| matches!(c, '\t' | '\n' | '\x0c' | '\r' | ' '))
        .to_ascii_lowercase();
    Some(match label.as_str() {
        "unicode-1-1-utf-8" | "unicode11utf8" | "unicode20utf8" | "utf-8" | "utf8" | "x-unicode20utf8" => {
            Encoding::Utf8
        }
        "csunicode" | "iso-10646-ucs-2" | "ucs-2" | "unicode" | "unicodefeff" | "utf-16" | "utf-16le" => {
            Encoding::Utf16Le
        }
        "unicodefffe" | "utf-16be" => Encoding::Utf16Be,
        "ansi_x3.4-1968" | "ascii" | "cp1252" | "cp819" | "csisolatin1" | "ibm819" | "iso-8859-1"
        | "iso-ir-100" | "iso8859-1" | "iso88591" | "iso_8859-1" | "iso_8859-1:1987" | "l1"
        | "latin1" | "us-ascii" | "windows-1252" | "x-cp1252" => Encoding::Windows1252,
        _ => return None,
    })
}

/// A `TextDecoder`: the encoding and whether it is `fatal`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decoder {
    pub encoding: Encoding,
    pub fatal: bool,
}

/// `decoderForCharset`: the declared charset (UTF-8 by default); a
/// malformed declaration that names UTF-8 among its labels decodes as
/// strict UTF-8.
pub fn decoder_for_charset(charset: Option<&str>) -> Result<Decoder, WebError> {
    let declared = charset.unwrap_or("utf-8");
    if let Some(encoding) = encoding_for_label(declared) {
        return Ok(Decoder {
            encoding,
            fatal: false,
        });
    }
    let names_utf8 = declared
        .split(|c: char| c == ',' || (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}')
        .any(|label| encoding_for_label(label) == Some(Encoding::Utf8));
    if names_utf8 {
        return Ok(Decoder {
            encoding: Encoding::Utf8,
            fatal: true,
        });
    }
    Err(WebError::new(
        format!("unsupported charset \"{declared}\""),
        "WEB_UNSUPPORTED_CONTENT_TYPE",
    ))
}

impl Decoder {
    /// `decoder.decode(bytes, { stream })`: replacement decoding, or an
    /// error for a fatal decoder; `stream` holds back an incomplete
    /// trailing sequence instead of failing on it. A leading BOM of the
    /// encoding is dropped (`ignoreBOM: false`).
    pub fn decode(&self, bytes: &[u8], stream: bool) -> Result<String, ()> {
        match self.encoding {
            Encoding::Utf8 => {
                let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
                if !self.fatal {
                    return Ok(String::from_utf8_lossy(bytes).into_owned());
                }
                match std::str::from_utf8(bytes) {
                    Ok(text) => Ok(text.to_owned()),
                    Err(error) if stream && error.error_len().is_none() => {
                        Ok(std::str::from_utf8(&bytes[..error.valid_up_to()]).unwrap().to_owned())
                    }
                    Err(_) => Err(()),
                }
            }
            Encoding::Utf16Le | Encoding::Utf16Be => {
                let little = self.encoding == Encoding::Utf16Le;
                let mut units: Vec<u16> = bytes
                    .chunks(2)
                    .filter(|pair| pair.len() == 2)
                    .map(|pair| {
                        if little {
                            u16::from_le_bytes([pair[0], pair[1]])
                        } else {
                            u16::from_be_bytes([pair[0], pair[1]])
                        }
                    })
                    .collect();
                if units.first() == Some(&0xFEFF) {
                    units.remove(0);
                }
                let mut text = String::from_utf16_lossy(&units);
                if bytes.len() % 2 == 1 {
                    text.push('\u{FFFD}');
                }
                Ok(text)
            }
            Encoding::Windows1252 => Ok(bytes.iter().map(|&byte| windows_1252(byte)).collect()),
        }
    }
}

/// The WHATWG windows-1252 index.
fn windows_1252(byte: u8) -> char {
    const HIGH: [u16; 32] = [
        0x20AC, 0x0081, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160,
        0x2039, 0x0152, 0x008D, 0x017D, 0x008F, 0x0090, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022,
        0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x009D, 0x017E, 0x0178,
    ];
    match byte {
        0x80..=0x9F => char::from_u32(HIGH[(byte - 0x80) as usize] as u32).unwrap(),
        _ => byte as char,
    }
}

// ---- transport-failure.ts ----

/// A rejection as `classifyTransportFailure` sees it: an `Error` with an
/// optional system `code`, `cause` and `AggregateError` attempts, or a
/// non-`Error` value (its `String()`).
#[derive(Clone, Debug, PartialEq)]
pub enum Cause {
    Error {
        /// `error.name` (`Error`, `TypeError`, `AggregateError`, ..).
        name: String,
        message: String,
        code: Option<String>,
        cause: Option<Box<Cause>>,
        /// `Some` for an `AggregateError`.
        errors: Option<Vec<Cause>>,
    },
    Value(String),
}

impl Cause {
    pub fn error(message: impl Into<String>, code: Option<&str>) -> Self {
        Cause::Error {
            name: "Error".into(),
            message: message.into(),
            code: code.map(Into::into),
            cause: None,
            errors: None,
        }
    }

    /// `new AggregateError(errors, message)`.
    pub fn aggregate(errors: Vec<Cause>, message: impl Into<String>) -> Self {
        Cause::Error {
            name: "AggregateError".into(),
            message: message.into(),
            code: None,
            cause: None,
            errors: Some(errors),
        }
    }

    /// The same error under another `name` (`TypeError`, ..).
    pub fn named(self, new_name: &str) -> Self {
        match self {
            Cause::Error { message, code, cause, errors, .. } => Cause::Error {
                name: new_name.into(),
                message,
                code,
                cause,
                errors,
            },
            value => value,
        }
    }

    pub fn caused_by(self, inner: Cause) -> Self {
        match self {
            Cause::Error { name, message, code, errors, .. } => Cause::Error {
                name,
                message,
                code,
                cause: Some(Box::new(inner)),
                errors,
            },
            value => value,
        }
    }

    /// `String(error)`: `Name: message` for an error (`Error` / `AggregateError`).
    fn string(&self) -> String {
        match self {
            Cause::Error { name, message, .. } => {
                if message.is_empty() {
                    name.to_owned()
                } else {
                    format!("{name}: {message}")
                }
            }
            Cause::Value(value) => value.clone(),
        }
    }
}

struct FailureClass {
    code: &'static str,
    summary: &'static str,
    system_codes: &'static [&'static str],
}

const UNREACHABLE: FailureClass = FailureClass {
    code: "WEB_FETCH_NETWORK_UNREACHABLE",
    summary: "the network or host is unreachable",
    system_codes: &["ENETUNREACH", "EHOSTUNREACH", "ENETDOWN", "EHOSTDOWN"],
};

const FAILURE_CLASSES: [FailureClass; 6] = [
    FailureClass {
        code: "WEB_FETCH_DNS_FAILED",
        summary: "could not resolve the host name",
        system_codes: &["ENOTFOUND", "EAI_AGAIN", "EAI_FAIL", "EAI_NONAME", "EAI_NODATA"],
    },
    FailureClass {
        code: "WEB_FETCH_CONNECTION_REFUSED",
        summary: "the server refused the connection",
        system_codes: &["ECONNREFUSED"],
    },
    FailureClass {
        code: "WEB_FETCH_CONNECTION_TIMEOUT",
        summary: "the connection timed out",
        system_codes: &["ETIMEDOUT", "UND_ERR_CONNECT_TIMEOUT"],
    },
    FailureClass {
        code: "WEB_FETCH_CERTIFICATE_INVALID",
        summary: "the server certificate could not be verified",
        system_codes: &[
            "CERT_HAS_EXPIRED", "CERT_NOT_YET_VALID", "CERT_REVOKED", "CERT_UNTRUSTED", "CERT_REJECTED",
            "CERT_SIGNATURE_FAILURE", "DEPTH_ZERO_SELF_SIGNED_CERT", "SELF_SIGNED_CERT_IN_CHAIN",
            "UNABLE_TO_GET_ISSUER_CERT", "UNABLE_TO_GET_ISSUER_CERT_LOCALLY", "UNABLE_TO_VERIFY_LEAF_SIGNATURE",
            "UNABLE_TO_DECRYPT_CERT_SIGNATURE", "CERT_CHAIN_TOO_LONG", "INVALID_CA", "HOSTNAME_MISMATCH",
            "ERR_TLS_CERT_ALTNAME_INVALID",
        ],
    },
    FailureClass {
        code: "WEB_FETCH_CONNECTION_INTERRUPTED",
        summary: "the connection was interrupted",
        system_codes: &["ECONNRESET", "ECONNABORTED", "EPIPE", "UND_ERR_SOCKET"],
    },
    UNREACHABLE,
];

const MAX_CAUSE_HOPS: usize = 4;
const MAX_ATTEMPTS: usize = 4;
const MAX_DETAIL_CHARS: usize = 500;

/// `TransportFailure`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransportFailure {
    pub code: String,
    pub message: String,
}

/// `classifyTransportFailure`.
pub fn classify_transport_failure(error: &Cause) -> TransportFailure {
    let innermost = innermost_cause(error);
    let attempts: Vec<&Cause> = match innermost {
        Cause::Error { errors: Some(errors), .. } if !errors.is_empty() => {
            errors.iter().map(innermost_cause).collect()
        }
        _ => vec![innermost],
    };
    let aggregate = matches!(innermost, Cause::Error { errors: Some(errors), .. } if !errors.is_empty());
    let system_codes: Vec<Option<&str>> = attempts.iter().map(|attempt| system_code_of(attempt)).collect();
    // `new Set(classes)` in first-seen order; `undefined` (no class) counts.
    let mut classes: Vec<Option<usize>> = Vec::new();
    for code in &system_codes {
        let class = code.and_then(|code| {
            FAILURE_CLASSES
                .iter()
                .position(|class| class.system_codes.contains(&code))
        });
        if !classes.contains(&class) {
            classes.push(class);
        }
    }
    let unreachable = Some(FAILURE_CLASSES.len() - 1);
    if classes.len() == 2 {
        classes.retain(|class| *class != unreachable);
    }
    let (code, summary) = match classes.as_slice() {
        [Some(only)] => (FAILURE_CLASSES[*only].code, FAILURE_CLASSES[*only].summary),
        _ => ("WEB_FETCH_NETWORK_ERROR", "the network request failed"),
    };
    let mut distinct: Vec<Option<&str>> = Vec::new();
    for code in &system_codes {
        if !distinct.contains(code) {
            distinct.push(*code);
        }
    }
    let system_code = if distinct.len() == 1 { distinct[0] } else { None };
    let detail = bounded(if aggregate {
        attempts_detail(&attempts, error)
    } else {
        message_of(innermost, error)
    });
    TransportFailure {
        code: code.to_owned(),
        message: format!(
            "{summary}{}: {detail}",
            system_code.map(|code| format!(" ({code})")).unwrap_or_default()
        ),
    }
}

fn innermost_cause(error: &Cause) -> &Cause {
    let mut current = error;
    for _ in 0..MAX_CAUSE_HOPS {
        match current {
            Cause::Error { cause: Some(cause), .. } => current = cause,
            _ => break,
        }
    }
    current
}

fn system_code_of(error: &Cause) -> Option<&str> {
    match error {
        Cause::Error { code, .. } => code.as_deref(),
        Cause::Value(_) => None,
    }
}

fn attempts_detail(attempts: &[&Cause], fallback: &Cause) -> String {
    let named: Vec<String> = attempts
        .iter()
        .take(MAX_ATTEMPTS)
        .map(|attempt| message_of(attempt, fallback))
        .collect();
    let rest = attempts.len() - named.len();
    let mut detail = named.join("; ");
    if rest > 0 {
        detail.push_str(&format!("; {rest} more"));
    }
    detail
}

fn message_of(error: &Cause, fallback: &Cause) -> String {
    let message = match error {
        Cause::Error { message, .. } => message.clone(),
        Cause::Value(value) => value.clone(),
    };
    if message.is_empty() {
        fallback.string()
    } else {
        message
    }
}

/// `detail.slice(0, 500) + '…'` in UTF-16 units.
fn bounded(detail: String) -> String {
    let units: Vec<u16> = detail.encode_utf16().collect();
    if units.len() <= MAX_DETAIL_CHARS {
        return detail;
    }
    format!("{}…", String::from_utf16_lossy(&units[..MAX_DETAIL_CHARS]))
}

/// A `reqwest` failure as a [`Cause`] chain: each `source()` becomes the
/// `cause` of the one above it; an I/O error carries its system code.
pub fn cause_of(error: &(dyn std::error::Error + 'static)) -> Cause {
    let mut chain: Vec<&(dyn std::error::Error + 'static)> = vec![error];
    while let Some(next) = chain.last().unwrap().source() {
        chain.push(next);
    }
    let mut cause: Option<Cause> = None;
    for error in chain.into_iter().rev() {
        let message = error.to_string();
        let code = system_code(error, &message);
        let mut node = Cause::error(message, code.as_deref());
        if let Some(inner) = cause.take() {
            node = node.caused_by(inner);
        }
        cause = Some(node);
    }
    cause.unwrap()
}

fn system_code(error: &(dyn std::error::Error + 'static), message: &str) -> Option<String> {
    use std::io::ErrorKind;
    if let Some(io) = error.downcast_ref::<std::io::Error>() {
        let code = match io.kind() {
            ErrorKind::ConnectionRefused => "ECONNREFUSED",
            ErrorKind::ConnectionReset => "ECONNRESET",
            ErrorKind::ConnectionAborted => "ECONNABORTED",
            ErrorKind::BrokenPipe => "EPIPE",
            ErrorKind::TimedOut => "ETIMEDOUT",
            ErrorKind::HostUnreachable => "EHOSTUNREACH",
            ErrorKind::NetworkUnreachable => "ENETUNREACH",
            ErrorKind::NetworkDown => "ENETDOWN",
            ErrorKind::UnexpectedEof => "UND_ERR_SOCKET",
            _ => return None,
        };
        return Some(code.to_owned());
    }
    let lower = message.to_ascii_lowercase();
    let code = if lower.starts_with("dns error") || lower.contains("failed to lookup address") {
        "ENOTFOUND"
    } else if lower.contains("certificate expired") {
        "CERT_HAS_EXPIRED"
    } else if lower.contains("certificate not valid yet") {
        "CERT_NOT_YET_VALID"
    } else if lower.contains("certificate revoked") {
        "CERT_REVOKED"
    } else if lower.contains("unknownissuer") || lower.contains("unknown issuer") {
        "UNABLE_TO_GET_ISSUER_CERT_LOCALLY"
    } else if lower.contains("notvalidforname") || lower.contains("not valid for name") {
        "ERR_TLS_CERT_ALTNAME_INVALID"
    } else if lower.contains("bad signature") || lower.contains("badsignature") {
        "CERT_SIGNATURE_FAILURE"
    } else if lower.contains("connection closed before message completed") {
        "UND_ERR_SOCKET"
    } else {
        return None;
    };
    Some(code.to_owned())
}

// ---- provider.ts ----

/// `HttpFetchLimits`.
#[derive(Clone, Debug, PartialEq)]
pub struct HttpFetchLimits {
    pub max_response_bytes: f64,
    pub max_body_chars: f64,
    pub timeout_ms: f64,
    pub max_redirects: u64,
    pub user_agent: String,
}

/// The local HTTP fetch provider (`HttpFetchProvider`).
pub struct HttpFetchProvider {
    limits: HttpFetchLimits,
    client: reqwest::Client,
}

/// How an operation ended early: the caller's signal or the deadline.
enum Stop {
    Aborted,
    TimedOut,
}

impl HttpFetchProvider {
    pub fn new(limits: HttpFetchLimits) -> Result<Self, String> {
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|error| error.to_string())?;
        Ok(Self { limits, client })
    }

    pub fn description() -> Value {
        json!({
            "en": "Free, and can reach intranet and local addresses. Does not support pages that need JavaScript or sign-in, or PDFs.",
            "zh": "免费，可访问内网和本机。不支持需要 JavaScript 或登录的页面，也不支持 PDF。",
            "ja": "無料で、イントラネットやローカルのアドレスにもアクセスできます。JavaScript やログインが必要なページ、PDF には対応しません。",
            "es": "Gratis y puede acceder a direcciones de la intranet y locales. No admite páginas que requieran JavaScript o inicio de sesión, ni PDF.",
            "fr": "Gratuit, et accède aux adresses intranet et locales. Ne prend pas en charge les pages nécessitant JavaScript ou une connexion, ni les PDF.",
            "de": "Kostenlos und erreicht auch Intranet- und lokale Adressen. Keine Seiten, die JavaScript oder eine Anmeldung erfordern, und keine PDFs.",
            "ru": "Бесплатно, доступны адреса интрасети и локальные адреса. Не поддерживает страницы, требующие JavaScript или входа, а также PDF.",
            "pt": "Gratuito e acessa endereços da intranet e locais. Não oferece suporte a páginas que exigem JavaScript ou login, nem a PDFs.",
        })
    }

    /// `fetch(request, signal)`: the deadline joins the caller's signal.
    pub async fn fetch_url(&self, url: &str, signal: Option<Signal>) -> Result<WebFetchResult, WebError> {
        if signal.as_ref().is_some_and(|signal| *signal.borrow()) {
            return Err(WebError::new("web fetch aborted", "WEB_ABORTED"));
        }
        let stop = async {
            let timeout = tokio::time::sleep(Duration::from_secs_f64(self.limits.timeout_ms / 1000.0));
            match signal.clone() {
                Some(mut signal) => {
                    let aborted = async move {
                        // A dropped sender never aborts.
                        if signal.wait_for(|aborted| *aborted).await.is_err() {
                            std::future::pending::<()>().await;
                        }
                    };
                    tokio::select! {
                        _ = timeout => Stop::TimedOut,
                        _ = aborted => Stop::Aborted,
                    }
                }
                None => {
                    timeout.await;
                    Stop::TimedOut
                }
            }
        };
        tokio::select! {
            biased;
            stop = stop => Err(match stop {
                Stop::TimedOut => WebError::new("web fetch timed out", "WEB_FETCH_TIMEOUT"),
                Stop::Aborted => WebError::new("web fetch aborted", "WEB_ABORTED"),
            }),
            result = self.follow_and_read(url) => result,
        }
    }

    async fn follow_and_read(&self, initial: &str) -> Result<WebFetchResult, WebError> {
        let mut current = validate_fetch_url(initial)?;
        let mut followed = 0u64;
        loop {
            let response = self.request_once(&current).await?;
            let status = response.status().as_u16();
            if matches!(status, 301 | 302 | 303 | 307 | 308) {
                // Dropping `response` cancels its body.
                if followed >= self.limits.max_redirects {
                    return Err(WebError::new(
                        format!("exceeded the maximum of {} redirects", self.limits.max_redirects),
                        "WEB_REDIRECT_BLOCKED",
                    ));
                }
                let Some(location) = response.headers().get("location") else {
                    return Err(WebError::new(
                        format!("redirect response (HTTP {status}) without a Location header"),
                        "WEB_PROVIDER_ERROR",
                    ));
                };
                let location = String::from_utf8_lossy(location.as_bytes()).into_owned();
                let target = current.join(&location).map_err(|_| {
                    WebError::new(format!("invalid redirect Location \"{location}\""), "WEB_PROVIDER_ERROR")
                })?;
                let target = validate_fetch_url(target.as_str())?;
                if !is_same_origin(&target, &current) {
                    return Err(WebError::new(
                        format!(
                            "cross-origin redirect to {} is not followed automatically; retry against that URL directly",
                            origin(&target)
                        ),
                        "WEB_REDIRECT_BLOCKED",
                    ));
                }
                current = target;
                followed += 1;
                continue;
            }
            return self.read_body(response, current).await;
        }
    }

    async fn request_once(&self, url: &Url) -> Result<reqwest::Response, WebError> {
        self.client
            .get(url.clone())
            .header("user-agent", &self.limits.user_agent)
            .header(
                "accept",
                "text/html,application/xhtml+xml,text/*;q=0.9,application/json;q=0.8",
            )
            .send()
            .await
            .map_err(|error| network_error(&error))
    }

    async fn read_body(&self, mut response: reqwest::Response, final_url: Url) -> Result<WebFetchResult, WebError> {
        let content_type = response
            .headers()
            .get("content-type")
            .map(|value| String::from_utf8_lossy(value.as_bytes()).into_owned());
        let Some(kind) = classify_content_type(content_type.as_deref()) else {
            return Err(WebError::new(
                format!(
                    "unsupported content type \"{}\"",
                    content_type.as_deref().unwrap_or("unknown")
                ),
                "WEB_UNSUPPORTED_CONTENT_TYPE",
            ));
        };
        let decoder = decoder_for_charset(parse_charset(content_type.as_deref()).as_deref())?;
        let status = response.status().as_u16();
        // `readCapped`.
        if let Some(declared) = response.headers().get("content-length") {
            let length = js_number(&String::from_utf8_lossy(declared.as_bytes()));
            if length.is_finite() && length > self.limits.max_response_bytes {
                return Err(WebError::new(
                    format!(
                        "response exceeds the maximum of {} bytes",
                        js_number_text(self.limits.max_response_bytes)
                    ),
                    "WEB_FETCH_TOO_LARGE",
                ));
            }
        }
        let cap = self.limits.max_response_bytes;
        let mut bytes: Vec<u8> = Vec::new();
        let mut truncated_by_bytes = false;
        loop {
            let chunk = response.chunk().await.map_err(|error| network_error(&error))?;
            let Some(chunk) = chunk else { break };
            let remaining = cap - bytes.len() as f64;
            if chunk.len() as f64 > remaining {
                bytes.extend_from_slice(&chunk[..remaining.max(0.0) as usize]);
                truncated_by_bytes = true;
                break;
            }
            bytes.extend_from_slice(&chunk);
        }
        let decoded = decoder
            .decode(&bytes, decoder.fatal && truncated_by_bytes)
            .map_err(|()| {
                WebError::new(
                    "response body is not valid UTF-8 for the malformed charset declaration",
                    "WEB_UNSUPPORTED_CONTENT_TYPE",
                )
            })?;
        let (content, truncated_by_chars) = cut_utf16(decoded, self.limits.max_body_chars);
        let body = match kind {
            FetchableKind::Html => WebFetchBody::Html { content },
            FetchableKind::Text => WebFetchBody::Text { content },
        };
        Ok(WebFetchResult {
            url: final_url.to_string(),
            status_code: status,
            body,
            truncated: truncated_by_bytes || truncated_by_chars,
        })
    }
}

/// `translateAbortOrNetwork` for a transport failure (abort and timeout are
/// decided by the deadline race in [`HttpFetchProvider::fetch_url`]).
fn network_error(error: &reqwest::Error) -> WebError {
    let failure = classify_transport_failure(&cause_of(error));
    WebError::new(format!("web fetch failed: {}", failure.message), &failure.code)
}

/// `decoded.length > max ? decoded.slice(0, max) : decoded` in UTF-16 units.
fn cut_utf16(text: String, max: f64) -> (String, bool) {
    let length = text.encode_utf16().count();
    if (length as f64) <= max {
        return (text, false);
    }
    let mut units = 0usize;
    let mut end = 0usize;
    for (index, c) in text.char_indices() {
        if (units + c.len_utf16()) as f64 > max {
            break;
        }
        units += c.len_utf16();
        end = index + c.len_utf8();
    }
    (text[..end].to_owned(), true)
}

/// `Number(text)` for a header value.
fn js_number(text: &str) -> f64 {
    let trimmed = js_trim(text);
    if trimmed.is_empty() {
        return 0.0;
    }
    trimmed.parse::<f64>().unwrap_or(f64::NAN)
}

/// A number as JavaScript prints it in a template literal.
fn js_number_text(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e21 {
        format!("{}", value as i64)
    } else {
        value.to_string()
    }
}

impl WebFetchProvider for HttpFetchProvider {
    fn id(&self) -> String {
        LOCAL_FETCH_PROVIDER_ID.into()
    }
    fn description(&self) -> Option<Value> {
        Some(Self::description())
    }
    fn available(&self) -> bool {
        true
    }
    fn fetch(
        &self,
        request: WebFetchRequest,
        signal: Option<Signal>,
    ) -> BoxFuture<'static, Result<WebFetchResult, WebError>> {
        let provider = Self {
            limits: self.limits.clone(),
            client: self.client.clone(),
        };
        Box::pin(async move { provider.fetch_url(&request.url, signal).await })
    }
}

// ---- index.ts ----

/// `Config` with its defaults and the construction checks.
pub fn parse_limits(config: &Value) -> Result<HttpFetchLimits, String> {
    let number = |name: &str, default: f64| -> Result<f64, String> {
        match config.get(name) {
            None | Some(Value::Null) => Ok(default),
            Some(Value::Number(value)) => Ok(value.as_f64().unwrap_or(f64::NAN)),
            Some(other) => Err(format!("expected number but got {other}")),
        }
    };
    let max_response_bytes = number("maxResponseBytes", 5_000_000.0)?;
    let max_body_chars = number("maxBodyChars", 100_000.0)?;
    let timeout_ms = number("timeoutMs", 30_000.0)?;
    let max_redirects = number("maxRedirects", 5.0)?;
    let user_agent = match config.get("userAgent") {
        None | Some(Value::Null) => DEFAULT_USER_AGENT.to_owned(),
        Some(Value::String(value)) => value.clone(),
        Some(other) => return Err(format!("expected string but got {other}")),
    };
    let positive = |name: &str, value: f64| -> Result<(), String> {
        if !value.is_finite() || value <= 0.0 {
            return Err(format!("web-fetch-http: {name} must be a positive finite number"));
        }
        Ok(())
    };
    positive("maxResponseBytes", max_response_bytes)?;
    positive("maxBodyChars", max_body_chars)?;
    positive("timeoutMs", timeout_ms)?;
    if timeout_ms > MAX_NODE_TIMER_DELAY_MS {
        return Err(format!(
            "web-fetch-http: timeoutMs must be no greater than {}",
            MAX_NODE_TIMER_DELAY_MS as i64
        ));
    }
    if max_redirects.fract() != 0.0 || max_redirects < 0.0 || !max_redirects.is_finite() {
        return Err("web-fetch-http: maxRedirects must be a non-negative integer".into());
    }
    Ok(HttpFetchLimits {
        max_response_bytes,
        max_body_chars,
        timeout_ms,
        max_redirects: max_redirects as u64,
        user_agent,
    })
}

/// `@deepseek-ai/dsh-web-fetch-http` (`name = 'web-fetch-http'`).
pub struct HttpFetchPlugin;

impl Plugin for HttpFetchPlugin {
    fn name(&self) -> &str {
        "web-fetch-http"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["web"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let limits = parse_limits(&config)?;
        let web = ctx.get::<WebRuntime>("web").ok_or("the web service is unavailable")?;
        let provider = Arc::new(HttpFetchProvider::new(limits)?);
        web.register_fetch_provider(ctx, provider)
            .map(|_| ())
            .map_err(|error| error.message)
    }
}

#[cfg(test)]
#[path = "fetch_http_tests.rs"]
mod tests;
