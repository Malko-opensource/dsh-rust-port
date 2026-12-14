//! The Relay transport the owner host's supervision reads through (`RelayFetch` of
//! `src/host/relay-fetch.ts`), as a host trait, plus a plain `reqwest` implementation.
//!
//! Known differences of [`ReqwestRelayFetch`]: no proxy routing (the original routes through
//! `@deepseek-ai/dsh-http-proxy`'s dispatcher from the launcher's proxy variables) and no HTTP/2
//! idle guard (`relay-h2-idle.ts`); transport errors are mapped onto undici's `fetch failed`
//! causes for ECONNREFUSED, ECONNRESET, ETIMEDOUT and ENOTFOUND only.

use crate::experimental::liveshare::owner_http_routes::HostFuture;

/// One Relay request (`fetchRelay(url, init)`).
#[derive(Clone, Debug, PartialEq)]
pub struct RelayRequest {
    /// The URL as the original passes it (`new URL(...)`'s href, or the raw Relay address).
    pub url: String,
    /// `init.method ?? 'GET'`.
    pub method: &'static str,
    /// `init.headers`, in the original's key order.
    pub headers: Vec<(&'static str, String)>,
    /// `init.body`.
    pub body: Option<String>,
    /// `redirect: 'manual'`: a redirect answer is returned as is.
    pub redirect_manual: bool,
    /// The abort deadline the original's signal carries, in ms. The caller enforces it (the
    /// request future is dropped then); the transport may ignore it.
    pub deadline_ms: Option<u64>,
}

/// The Relay's answer: status and the whole body.
#[derive(Clone, Debug, PartialEq)]
pub struct RelayResponse {
    pub status: u16,
    /// `response.headers.get('content-type')`.
    pub content_type: Option<String>,
    pub body: Vec<u8>,
}

impl RelayResponse {
    /// `response.ok`.
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }
}

/// A rejection: an `Error` (message, string `code`, `cause`) or a thrown non-`Error` value.
#[derive(Clone, Debug, PartialEq)]
pub enum FetchError {
    Error {
        message: String,
        code: Option<String>,
        cause: Option<Box<FetchError>>,
    },
    /// `String(value)` of a thrown value that is not an `Error`.
    Thrown(String),
}

impl FetchError {
    /// An `Error` with only a message.
    pub fn message(message: impl Into<String>) -> Self {
        Self::Error {
            message: message.into(),
            code: None,
            cause: None,
        }
    }

    /// undici's `TypeError('fetch failed', { cause })` around a system error.
    pub fn fetch_failed(code: &str, message: impl Into<String>) -> Self {
        Self::Error {
            message: "fetch failed".into(),
            code: None,
            cause: Some(Box::new(Self::Error {
                message: message.into(),
                code: Some(code.into()),
                cause: None,
            })),
        }
    }

    /// `new URL(text)` on an unparsable address: `TypeError` code `ERR_INVALID_URL`.
    pub fn invalid_url() -> Self {
        Self::Error {
            message: "Invalid URL".into(),
            code: Some("ERR_INVALID_URL".into()),
            cause: None,
        }
    }

    /// `AbortSignal.timeout(ms)` expiring: the `TimeoutError` the fetch rejects with.
    pub fn timeout() -> Self {
        Self::message("The operation was aborted due to timeout")
    }

    /// `controller.abort()` without a reason: the `AbortError` the fetch rejects with.
    pub fn aborted() -> Self {
        Self::message("This operation was aborted")
    }
}

/// `describeTransportFailure(error)`: the cause (or the error itself), prefixed with its code.
pub fn describe_transport_failure(error: &FetchError) -> String {
    let cause = match error {
        FetchError::Error {
            cause: Some(cause), ..
        } => cause.as_ref(),
        _ => error,
    };
    match cause {
        FetchError::Error {
            message,
            code: Some(code),
            ..
        } => format!("{code}: {message}"),
        FetchError::Error { message, .. } => message.clone(),
        FetchError::Thrown(text) => text.clone(),
    }
}

/// The host's Relay transport.
pub trait RelayFetch {
    /// Send one request and read its whole answer.
    fn fetch(&self, request: RelayRequest) -> HostFuture<Result<RelayResponse, FetchError>>;
}

/// A `reqwest` transport: one client that follows redirects and one that does not.
#[derive(Clone)]
pub struct ReqwestRelayFetch {
    follow: reqwest::Client,
    manual: reqwest::Client,
}

impl ReqwestRelayFetch {
    pub fn new() -> Result<Self, String> {
        let build = |policy| {
            reqwest::Client::builder()
                .redirect(policy)
                .build()
                .map_err(|e| e.to_string())
        };
        Ok(Self {
            follow: build(reqwest::redirect::Policy::limited(20))?,
            manual: build(reqwest::redirect::Policy::none())?,
        })
    }
}

fn transport_error(error: &reqwest::Error, url: &url::Url) -> FetchError {
    let host = url.host_str().unwrap_or_default().to_owned();
    let target = format!("{host}:{}", url.port_or_known_default().unwrap_or(0));
    let mut source: Option<&(dyn std::error::Error + 'static)> = Some(error);
    while let Some(e) = source {
        if let Some(io) = e.downcast_ref::<std::io::Error>() {
            use std::io::ErrorKind::*;
            return match io.kind() {
                ConnectionRefused => {
                    FetchError::fetch_failed("ECONNREFUSED", format!("connect ECONNREFUSED {target}"))
                }
                ConnectionReset => FetchError::fetch_failed("ECONNRESET", "read ECONNRESET"),
                TimedOut => {
                    FetchError::fetch_failed("ETIMEDOUT", format!("connect ETIMEDOUT {target}"))
                }
                _ => FetchError::Error {
                    message: "fetch failed".into(),
                    code: None,
                    cause: Some(Box::new(FetchError::message(io.to_string()))),
                },
            };
        }
        let text = e.to_string();
        if text.contains("dns error") || text.contains("failed to lookup address") {
            return FetchError::fetch_failed("ENOTFOUND", format!("getaddrinfo ENOTFOUND {host}"));
        }
        source = e.source();
    }
    FetchError::Error {
        message: "fetch failed".into(),
        code: None,
        cause: Some(Box::new(FetchError::message(error.to_string()))),
    }
}

impl RelayFetch for ReqwestRelayFetch {
    fn fetch(&self, request: RelayRequest) -> HostFuture<Result<RelayResponse, FetchError>> {
        let client = if request.redirect_manual {
            self.manual.clone()
        } else {
            self.follow.clone()
        };
        Box::pin(async move {
            let url = url::Url::parse(&request.url).map_err(|_| FetchError::Error {
                message: format!("Failed to parse URL from {}", request.url),
                code: None,
                cause: Some(Box::new(FetchError::invalid_url())),
            })?;
            let method = reqwest::Method::from_bytes(request.method.as_bytes())
                .map_err(|e| FetchError::message(e.to_string()))?;
            let mut builder = client.request(method, url.clone());
            for (name, value) in &request.headers {
                builder = builder.header(*name, value.as_str());
            }
            if let Some(body) = request.body {
                builder = builder.body(body);
            }
            let response = builder.send().await.map_err(|e| transport_error(&e, &url))?;
            let status = response.status().as_u16();
            let content_type = response
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);
            let body = response
                .bytes()
                .await
                .map_err(|e| transport_error(&e, &url))?;
            Ok(RelayResponse {
                status,
                content_type,
                body: body.to_vec(),
            })
        })
    }
}
