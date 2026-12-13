//! Ports of packages/web/web-fetch-http/tests (fetch-http.spec.ts,
//! network-error.spec.ts). The server is a local loopback listener; no test
//! reaches an external host. Not ported: the cyclic-cause case (a Rust cause
//! chain cannot cycle) and proxy.spec (no installed dispatcher).
use super::*;
use crate::plugin_host::fiber::FiberState;
use crate::plugin_host::{Root, RootFacts};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

// ---- a loopback HTTP/1.1 server ----

struct Request {
    path: String,
    headers: HashMap<String, String>,
}

enum After {
    Close,
    /// Keep the socket open until the client closes it.
    Hold,
    /// Keep the socket open without reading (never answers, never closes).
    Hang,
}

type Handler = dyn Fn(&Request, &mut TcpStream) -> After + Send + Sync;

struct Server {
    base: String,
    port: u16,
    requests: Arc<AtomicUsize>,
    closed: Arc<AtomicUsize>,
}

fn serve(handler: impl Fn(&Request, &mut TcpStream) -> After + Send + Sync + 'static) -> Server {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let handler: Arc<Handler> = Arc::new(handler);
    let requests = Arc::new(AtomicUsize::new(0));
    let closed = Arc::new(AtomicUsize::new(0));
    let (count, close_count) = (requests.clone(), closed.clone());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let (handler, count, close_count) = (handler.clone(), count.clone(), close_count.clone());
            std::thread::spawn(move || {
                let mut head = Vec::new();
                let mut byte = [0u8; 1];
                while !head.ends_with(b"\r\n\r\n") {
                    match stream.read(&mut byte) {
                        Ok(1) => head.push(byte[0]),
                        _ => return,
                    }
                }
                let text = String::from_utf8_lossy(&head).into_owned();
                let mut lines = text.split("\r\n");
                let path = lines
                    .next()
                    .and_then(|line| line.split(' ').nth(1))
                    .unwrap_or("/")
                    .to_owned();
                let headers = lines
                    .filter_map(|line| line.split_once(':'))
                    .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_owned()))
                    .collect();
                count.fetch_add(1, Ordering::SeqCst);
                match handler(&Request { path, headers }, &mut stream) {
                    After::Close => {
                        let _ = stream.flush();
                    }
                    After::Hold => {
                        let mut sink = [0u8; 256];
                        while matches!(stream.read(&mut sink), Ok(n) if n > 0) {}
                        close_count.fetch_add(1, Ordering::SeqCst);
                    }
                    After::Hang => std::thread::sleep(std::time::Duration::from_secs(30)),
                }
            });
        }
    });
    Server {
        base: format!("http://127.0.0.1:{port}"),
        port,
        requests,
        closed,
    }
}

/// Write a complete response; `Connection: close` ends the body.
fn respond(stream: &mut TcpStream, status: u16, headers: &[(&str, &str)], body: &[u8]) -> After {
    let _ = write!(stream, "HTTP/1.1 {status} X\r\nconnection: close\r\n");
    for (name, value) in headers {
        let _ = write!(stream, "{name}: {value}\r\n");
    }
    let _ = stream.write_all(b"\r\n");
    let _ = stream.write_all(body);
    After::Close
}

fn text(stream: &mut TcpStream, status: u16, body: &str) -> After {
    respond(stream, status, &[("content-type", "text/plain")], body.as_bytes())
}

fn limits() -> HttpFetchLimits {
    HttpFetchLimits {
        max_response_bytes: 5_000_000.0,
        max_body_chars: 100_000.0,
        timeout_ms: 5_000.0,
        max_redirects: 5,
        user_agent: "test-agent/1.0".into(),
    }
}

fn provider(edit: impl FnOnce(&mut HttpFetchLimits)) -> HttpFetchProvider {
    let mut limits = limits();
    edit(&mut limits);
    HttpFetchProvider::new(limits).unwrap()
}

fn plain() -> HttpFetchProvider {
    provider(|_| {})
}

async fn fetch(provider: &HttpFetchProvider, url: &str) -> Result<WebFetchResult, WebError> {
    provider.fetch_url(url, None).await
}

fn code(result: Result<WebFetchResult, WebError>) -> String {
    result.unwrap_err().code.unwrap_or_default()
}

// ---- policy helpers ----

#[test]
fn validates_scheme_credentials_and_length() {
    assert_eq!(parse_fetch_url("https://example.com/preflight").unwrap().path(), "/preflight");
    assert_eq!(validate_fetch_url("https://example.com/x").unwrap().host_str(), Some("example.com"));
    let code = |input: &str| validate_fetch_url(input).unwrap_err().code.unwrap();
    assert_eq!(code("ftp://example.com"), "WEB_INVALID_URL");
    assert_eq!(code("not a url"), "WEB_INVALID_URL");
    assert_eq!(code("https://user:pass@example.com"), "WEB_BLOCKED_URL");
    let prefix = "https://example.com/";
    let exact = format!("{prefix}{}", "a".repeat(WEB_FETCH_MAX_URL_LENGTH - prefix.len()));
    assert_eq!(validate_fetch_url(&exact).unwrap().as_str(), exact);
    assert_eq!(code(&format!("{exact}a")), "WEB_INVALID_URL");
    assert_eq!(
        validate_fetch_url("ftp://example.com").unwrap_err().message,
        "unsupported URL scheme \"ftp:\" (only http and https are allowed)"
    );
}

#[test]
fn classifies_content_types() {
    assert_eq!(classify_content_type(Some("text/html; charset=utf-8")), Some(FetchableKind::Html));
    assert_eq!(classify_content_type(Some("application/xhtml+xml")), Some(FetchableKind::Html));
    assert_eq!(classify_content_type(Some("text/plain")), Some(FetchableKind::Text));
    assert_eq!(classify_content_type(Some("application/json")), Some(FetchableKind::Text));
    assert_eq!(classify_content_type(Some("image/png")), None);
    assert_eq!(classify_content_type(None), None);
}

#[test]
fn compares_origins() {
    let url = |text: &str| Url::parse(text).unwrap();
    assert!(is_same_origin(&url("https://a.com/x"), &url("https://a.com/y")));
    assert!(!is_same_origin(&url("https://a.com"), &url("https://b.com")));
    assert!(!is_same_origin(&url("http://a.com"), &url("https://a.com")));
}

#[test]
fn parses_the_charset_parameter() {
    assert_eq!(parse_charset(Some("text/html; charset=UTF-8")).as_deref(), Some("utf-8"));
    assert_eq!(parse_charset(Some("text/plain; charset=\"iso-8859-1\"")).as_deref(), Some("iso-8859-1"));
    assert_eq!(parse_charset(Some("text/plain")), None);
    assert_eq!(parse_charset(None), None);
}

#[test]
fn builds_a_decoder_for_a_charset() {
    assert_eq!(decoder_for_charset(None).unwrap().encoding, encoding_rs::UTF_8);
    assert_eq!(decoder_for_charset(Some("iso-8859-1")).unwrap().encoding, encoding_rs::WINDOWS_1252);
    assert_eq!(decoder_for_charset(Some("gb2312")).unwrap().encoding, encoding_rs::GBK);
    assert!(!decoder_for_charset(Some("utf-8")).unwrap().fatal);
    let error = decoder_for_charset(Some("not-a-charset")).unwrap_err();
    assert_eq!(error.code.as_deref(), Some("WEB_UNSUPPORTED_CONTENT_TYPE"));
    assert_eq!(error.message, "unsupported charset \"not-a-charset\"");
    for charset in ["utf-8,gbk", "gbk,utf8", "not-a-charset, utf-8", "utf-8 utf8"] {
        let decoder = decoder_for_charset(Some(charset)).unwrap();
        assert_eq!((decoder.encoding, decoder.fatal), (encoding_rs::UTF_8, true), "{charset}");
    }
    for charset in ["gb2312,gbk", "windows-1252,gbk", ","] {
        assert!(decoder_for_charset(Some(charset)).is_err(), "{charset}");
    }
}

// ---- success ----

#[tokio::test]
async fn fetches_text_and_html_bodies() {
    let server = serve(|request, stream| match request.path.as_str() {
        "/html" => respond(stream, 200, &[("content-type", "text/html")], b"<h1>hi</h1>"),
        _ => text(stream, 200, "hello world"),
    });
    let result = fetch(&plain(), &server.base).await.unwrap();
    assert!(plain().available());
    assert_eq!(result.status_code, 200);
    assert_eq!(result.body, WebFetchBody::Text { content: "hello world".into() });
    assert!(!result.truncated);
    assert_eq!(result.url, format!("{}/", server.base));
    let result = fetch(&plain(), &format!("{}/html", server.base)).await.unwrap();
    assert_eq!(result.body, WebFetchBody::Html { content: "<h1>hi</h1>".into() });
}

#[tokio::test]
async fn sends_the_configured_user_agent_and_returns_non_2xx() {
    let seen: Arc<Mutex<Option<String>>> = Arc::default();
    let sink = seen.clone();
    let server = serve(move |request, stream| {
        *sink.lock().unwrap() = request.headers.get("user-agent").cloned();
        text(stream, 404, "nope")
    });
    let result = fetch(&plain(), &server.base).await.unwrap();
    assert_eq!(seen.lock().unwrap().as_deref(), Some("test-agent/1.0"));
    assert_eq!(result.status_code, 404);
    assert_eq!(result.body.content(), "nope");
}

// ---- caps ----

#[tokio::test]
async fn byte_and_character_caps() {
    let server = serve(|request, stream| match request.path.as_str() {
        "/big" => respond(stream, 200, &[("content-type", "text/plain"), ("content-length", "999999")], b"x"),
        "/four" => text(stream, 200, "abcd"),
        "/sized" => respond(stream, 200, &[("content-type", "text/plain"), ("content-length", "5")], b"sized"),
        _ => text(stream, 200, "abcdefghij"),
    });
    let error = fetch(&provider(|l| l.max_response_bytes = 10.0), &format!("{}/big", server.base)).await.unwrap_err();
    assert_eq!(error.code.as_deref(), Some("WEB_FETCH_TOO_LARGE"));
    assert_eq!(error.message, "response exceeds the maximum of 10 bytes");
    let result = fetch(&provider(|l| l.max_response_bytes = 4.0), &server.base).await.unwrap();
    assert_eq!((result.body.content(), result.truncated), ("abcd", true));
    let result = fetch(&provider(|l| l.max_response_bytes = 4.0), &format!("{}/four", server.base)).await.unwrap();
    assert_eq!((result.body.content(), result.truncated), ("abcd", false));
    let result = fetch(&provider(|l| l.max_body_chars = 3.0), &server.base).await.unwrap();
    assert_eq!((result.body.content(), result.truncated), ("abc", true));
    let result = fetch(&plain(), &format!("{}/sized", server.base)).await.unwrap();
    assert_eq!(result.body.content(), "sized");
}

#[tokio::test]
async fn content_type_and_charset_admission() {
    let server = serve(|request, stream| match request.path.as_str() {
        "/png" => respond(stream, 200, &[("content-type", "image/png")], b"binary"),
        "/none" => respond(stream, 200, &[], b"no type"),
        "/latin1" => respond(stream, 200, &[("content-type", "text/plain; charset=iso-8859-1")], &[0x63, 0x61, 0x66, 0xE9]),
        "/bad" => respond(stream, 200, &[("content-type", "text/plain; charset=not-a-charset")], b"x"),
        _ => text(stream, 200, "x"),
    });
    let at = |path: &str| format!("{}{path}", server.base);
    let error = fetch(&plain(), &at("/png")).await.unwrap_err();
    assert_eq!(error.code.as_deref(), Some("WEB_UNSUPPORTED_CONTENT_TYPE"));
    assert_eq!(error.message, "unsupported content type \"image/png\"");
    let error = fetch(&plain(), &at("/none")).await.unwrap_err();
    assert_eq!(error.message, "unsupported content type \"unknown\"");
    assert_eq!(fetch(&plain(), &at("/latin1")).await.unwrap().body.content(), "café");
    assert_eq!(code(fetch(&plain(), &at("/bad")).await), "WEB_UNSUPPORTED_CONTENT_TYPE");
}

// ---- charset recovery ----

fn charset_server(charset: &'static str, body: Vec<u8>) -> Server {
    let content_type = format!("text/plain; charset={charset}");
    serve(move |_request, stream| respond(stream, 200, &[("content-type", &content_type)], &body))
}

#[tokio::test]
async fn charset_recovery() {
    for charset in ["utf-8,gbk", "gbk,utf8", "not-a-charset, utf-8"] {
        let body = "<meta charset=\"UTF-8\"><p>你好</p>";
        let content_type = format!("text/html; charset={charset}");
        let server = serve(move |_r, s| respond(s, 200, &[("content-type", &content_type)], body.as_bytes()));
        let result = fetch(&plain(), &server.base).await.unwrap();
        assert_eq!(result.body, WebFetchBody::Html { content: body.into() }, "{charset}");
        assert!(!result.truncated);
    }
    let invalid = "response body is not valid UTF-8 for the malformed charset declaration";
    for (charset, bytes) in [
        ("gbk,utf-8", vec![0xE4, 0xB8]),
        ("gbk,utf-8", vec![0xE4]),
        ("gbk,utf-8", vec![0x81, 0x20]),
        ("gbk,utf-8", vec![0xD6, 0xD0, 0xCE, 0xC4]),
        ("not-a-charset,utf-8", vec![0xD6, 0xD0, 0xCE, 0xC4]),
        ("utf8,utf-8", vec![0x81, 0x20]),
    ] {
        let server = charset_server(charset, bytes.clone());
        let error = fetch(&plain(), &server.base).await.unwrap_err();
        assert_eq!(
            (error.code.as_deref(), error.message.as_str()),
            (Some("WEB_UNSUPPORTED_CONTENT_TYPE"), invalid),
            "{charset} {bytes:?}"
        );
    }
    for charset in ["gb2312,gbk", "windows-1252,gbk"] {
        let server = charset_server(charset, vec![0xD6, 0xD0, 0xCE, 0xC4]);
        let error = fetch(&plain(), &server.base).await.unwrap_err();
        assert_eq!(error.message, format!("unsupported charset \"{charset}\""));
    }
    // Single-label GBK decoding.
    let server = charset_server("gbk", vec![0xD6, 0xD0, 0xCE, 0xC4]);
    assert_eq!(fetch(&plain(), &server.base).await.unwrap().body.content(), "中文");
    let server = charset_server("utf-8", vec![0xE4, 0xB8]);
    assert_eq!(fetch(&plain(), &server.base).await.unwrap().body.content(), "\u{FFFD}");
    for (body, cap, truncated) in [("中文", 5.0, true), ("中文", 3.0, true), ("中", 3.0, false)] {
        let server = charset_server("gbk,utf-8", body.as_bytes().to_vec());
        let result = fetch(&provider(|l| l.max_response_bytes = cap), &server.base).await.unwrap();
        assert_eq!((result.body.content(), result.truncated), ("中", truncated), "{body} {cap}");
    }
    let server = charset_server("gbk,utf-8", vec![0xE4, 0xB8]);
    let error = fetch(&provider(|l| l.max_response_bytes = 2.0), &server.base).await.unwrap_err();
    assert_eq!(error.message, invalid);
    let server = charset_server("gbk,utf-8", vec![0x81, 0x20, 0x61]);
    let error = fetch(&provider(|l| l.max_response_bytes = 2.0), &server.base).await.unwrap_err();
    assert_eq!(error.message, invalid);
    let server = charset_server("gbk,utf-8", "©".repeat(1000).into_bytes());
    assert_eq!(fetch(&plain(), &server.base).await.unwrap().body.content(), "©".repeat(1000));
}

// ---- redirects ----

fn query_n(path: &str) -> u32 {
    path.split("n=").nth(1).and_then(|n| n.parse().ok()).unwrap_or(0)
}

fn redirect(stream: &mut TcpStream, status: u16, location: Option<&str>) -> After {
    match location {
        Some(location) => respond(stream, status, &[("location", location)], b""),
        None => respond(stream, status, &[], b""),
    }
}

#[tokio::test]
async fn follows_same_origin_redirects_and_reports_the_final_url() {
    let server = serve(|request, stream| match request.path.as_str() {
        "/start" => redirect(stream, 302, Some("/end")),
        "/a" => redirect(stream, 301, Some("b")),
        _ => text(stream, 200, "arrived"),
    });
    let result = fetch(&plain(), &format!("{}/start", server.base)).await.unwrap();
    assert_eq!(result.body.content(), "arrived");
    assert_eq!(result.url, format!("{}/end", server.base));
    let result = fetch(&plain(), &format!("{}/a", server.base)).await.unwrap();
    assert_eq!(result.url, format!("{}/b", server.base));
}

#[tokio::test]
async fn blocks_cross_origin_credentials_and_locationless_redirects() {
    let port = Arc::new(Mutex::new(0u16));
    let seen = port.clone();
    let server = serve(move |request, stream| match request.path.as_str() {
        "/cross" => redirect(stream, 302, Some("https://example.com/")),
        "/creds" => {
            let location = format!("http://user:pass@127.0.0.1:{}/", *seen.lock().unwrap());
            redirect(stream, 302, Some(&location))
        }
        _ => redirect(stream, 302, None),
    });
    *port.lock().unwrap() = server.port;
    let error = fetch(&plain(), &format!("{}/cross", server.base)).await.unwrap_err();
    assert_eq!(error.code.as_deref(), Some("WEB_REDIRECT_BLOCKED"));
    assert_eq!(
        error.message,
        "cross-origin redirect to https://example.com is not followed automatically; retry against that URL directly"
    );
    assert_eq!(code(fetch(&plain(), &format!("{}/creds", server.base)).await), "WEB_BLOCKED_URL");
    let error = fetch(&plain(), &format!("{}/none", server.base)).await.unwrap_err();
    assert_eq!(error.code.as_deref(), Some("WEB_PROVIDER_ERROR"));
    assert_eq!(error.message, "redirect response (HTTP 302) without a Location header");
}

#[tokio::test]
async fn redirect_hop_cap() {
    // An endless chain: maxRedirects + 1 requests, then "exceeded".
    let server = serve(|request, stream| {
        let n = query_n(&request.path);
        redirect(stream, 302, Some(&format!("/?n={}", n + 1)))
    });
    let error = fetch(&provider(|l| l.max_redirects = 2), &format!("{}/?n=0", server.base)).await.unwrap_err();
    assert_eq!(error.code.as_deref(), Some("WEB_REDIRECT_BLOCKED"));
    assert_eq!(error.message, "exceeded the maximum of 2 redirects");
    assert_eq!(server.requests.load(Ordering::SeqCst), 3);

    // A chain landing on the Nth redirect succeeds in N + 1 requests.
    let server = serve(|request, stream| {
        let n = query_n(&request.path);
        if n >= 2 {
            text(stream, 200, "landed")
        } else {
            redirect(stream, 302, Some(&format!("/?n={}", n + 1)))
        }
    });
    let result = fetch(&provider(|l| l.max_redirects = 2), &format!("{}/?n=0", server.base)).await.unwrap();
    assert_eq!(result.body.content(), "landed");
    assert_eq!(server.requests.load(Ordering::SeqCst), 3);

    // The budget is checked before the over-limit hop's origin.
    let server = serve(|request, stream| {
        let location = if query_n(&request.path) == 0 { "/?n=1" } else { "https://example.com/" };
        redirect(stream, 302, Some(location))
    });
    let error = fetch(&provider(|l| l.max_redirects = 1), &format!("{}/?n=0", server.base)).await.unwrap_err();
    assert_eq!(error.message, "exceeded the maximum of 1 redirects");

    let server = serve(|request, stream| match request.path.as_str() {
        "/r" => redirect(stream, 302, Some("/done")),
        _ => text(stream, 200, "direct"),
    });
    let none = provider(|l| l.max_redirects = 0);
    assert_eq!(code(fetch(&none, &format!("{}/r", server.base)).await), "WEB_REDIRECT_BLOCKED");
    assert_eq!(fetch(&none, &format!("{}/done", server.base)).await.unwrap().body.content(), "direct");
}

// ---- invalid URLs, abort, timeouts, transport failures ----

#[tokio::test]
async fn fetches_non_public_destinations_and_rejects_bad_urls_before_network() {
    let server = serve(|_r, s| text(s, 200, "default"));
    for host in ["localhost", "127.0.0.1"] {
        let result = fetch(&plain(), &format!("http://{host}:{}/", server.port)).await.unwrap();
        assert_eq!(result.body, WebFetchBody::Text { content: "default".into() });
    }
    assert_eq!(code(fetch(&plain(), "ftp://example.com").await), "WEB_INVALID_URL");
    assert_eq!(code(fetch(&plain(), "http://user:pass@127.0.0.1/").await), "WEB_BLOCKED_URL");
}

#[tokio::test]
async fn abort_and_timeout() {
    let server = serve(|request, stream| match request.path.as_str() {
        "/partial" => {
            let _ = write!(stream, "HTTP/1.1 200 OK\r\ncontent-type: text/plain\r\ncontent-length: 100\r\n\r\npartial");
            let _ = stream.flush();
            After::Hang
        }
        _ => After::Hang,
    });
    let (abort, signal) = tokio::sync::watch::channel(true);
    let error = plain().fetch_url(&server.base, Some(signal)).await.unwrap_err();
    assert_eq!((error.code.as_deref(), error.message.as_str()), (Some("WEB_ABORTED"), "web fetch aborted"));
    drop(abort);

    let (abort, signal) = tokio::sync::watch::channel(false);
    let provider_ = plain();
    let pending = provider_.fetch_url(&server.base, Some(signal));
    tokio::pin!(pending);
    assert!(tokio::time::timeout(Duration::from_millis(50), &mut pending).await.is_err());
    abort.send_replace(true);
    assert_eq!(code(pending.await), "WEB_ABORTED");

    let error = fetch(&provider(|l| l.timeout_ms = 50.0), &server.base).await.unwrap_err();
    assert_eq!((error.code.as_deref(), error.message.as_str()), (Some("WEB_FETCH_TIMEOUT"), "web fetch timed out"));
    let error = fetch(&provider(|l| l.timeout_ms = 80.0), &format!("{}/partial", server.base)).await.unwrap_err();
    assert_eq!(error.code.as_deref(), Some("WEB_FETCH_TIMEOUT"));
}

#[tokio::test]
async fn classifies_a_closed_connection() {
    // Close each connection once the request arrives.
    let server = serve(|_request, _stream| After::Close);
    let error = fetch(&plain(), &format!("{}/", server.base)).await.unwrap_err();
    assert_eq!(error.code.as_deref(), Some("WEB_FETCH_CONNECTION_INTERRUPTED"), "{}", error.message);
    assert!(
        error.message.starts_with("web fetch failed: the connection was interrupted (UND_ERR_SOCKET): "),
        "{}",
        error.message
    );
}

#[tokio::test]
async fn classifies_a_refused_connection() {
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let error = fetch(&plain(), &format!("http://127.0.0.1:{port}/")).await.unwrap_err();
    assert_eq!(error.code.as_deref(), Some("WEB_FETCH_CONNECTION_REFUSED"), "{}", error.message);
    assert!(
        error.message.starts_with("web fetch failed: the server refused the connection (ECONNREFUSED): "),
        "{}",
        error.message
    );
}

// ---- body cancellation on error paths ----

#[tokio::test]
async fn cancels_the_body_on_error_paths() {
    let open = |status: u16, headers: Vec<(&'static str, String)>| {
        serve(move |_r, stream| {
            let _ = write!(stream, "HTTP/1.1 {status} X\r\n");
            for (name, value) in &headers {
                let _ = write!(stream, "{name}: {value}\r\n");
            }
            let _ = write!(stream, "transfer-encoding: chunked\r\n\r\na\r\nunfinished\r\n");
            let _ = stream.flush();
            After::Hold
        })
    };
    let mut cases = vec![(open(302, vec![("location", "https://elsewhere.test/".into())]), "WEB_REDIRECT_BLOCKED")];
    for charset in ["not-a-charset", "gb2312,gbk", "windows-1252,gbk"] {
        cases.push((
            open(200, vec![("content-type", format!("text/plain; charset={charset}"))]),
            "WEB_UNSUPPORTED_CONTENT_TYPE",
        ));
    }
    cases.push((open(302, vec![]), "WEB_PROVIDER_ERROR"));
    for (server, expected) in cases {
        assert_eq!(code(fetch(&plain(), &server.base).await), expected);
        for _ in 0..200 {
            if server.closed.load(Ordering::SeqCst) > 0 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert_eq!(server.closed.load(Ordering::SeqCst), 1, "{expected}: body not cancelled");
    }
}

// ---- transport-failure classification (network-error.spec.ts) ----

fn system(message: &str, code: &str) -> Cause {
    Cause::error(message, Some(code))
}

/// undici's `new TypeError('fetch failed', { cause })`.
fn fetch_failed(cause: Cause) -> Cause {
    Cause::error("fetch failed", None).named("TypeError").caused_by(cause)
}

fn classified(error: Cause) -> (String, String) {
    let failure = classify_transport_failure(&error);
    (failure.code, format!("web fetch failed: {}", failure.message))
}

#[test]
fn transport_failure_classes() {
    for (detail, system_code, code, summary) in [
        ("getaddrinfo ENOTFOUND origin.test", "ENOTFOUND", "WEB_FETCH_DNS_FAILED", "could not resolve the host name"),
        ("getaddrinfo EAI_AGAIN origin.test", "EAI_AGAIN", "WEB_FETCH_DNS_FAILED", "could not resolve the host name"),
        ("connect ECONNREFUSED 127.0.0.1:8080", "ECONNREFUSED", "WEB_FETCH_CONNECTION_REFUSED", "the server refused the connection"),
        ("Connect Timeout Error", "UND_ERR_CONNECT_TIMEOUT", "WEB_FETCH_CONNECTION_TIMEOUT", "the connection timed out"),
        ("read ETIMEDOUT", "ETIMEDOUT", "WEB_FETCH_CONNECTION_TIMEOUT", "the connection timed out"),
        ("Hostname mismatch", "HOSTNAME_MISMATCH", "WEB_FETCH_CERTIFICATE_INVALID", "the server certificate could not be verified"),
        ("self-signed certificate", "DEPTH_ZERO_SELF_SIGNED_CERT", "WEB_FETCH_CERTIFICATE_INVALID", "the server certificate could not be verified"),
        ("certificate has expired", "CERT_HAS_EXPIRED", "WEB_FETCH_CERTIFICATE_INVALID", "the server certificate could not be verified"),
        ("Hostname/IP does not match certificate's altnames", "ERR_TLS_CERT_ALTNAME_INVALID", "WEB_FETCH_CERTIFICATE_INVALID", "the server certificate could not be verified"),
        ("read ECONNRESET", "ECONNRESET", "WEB_FETCH_CONNECTION_INTERRUPTED", "the connection was interrupted"),
        ("other side closed", "UND_ERR_SOCKET", "WEB_FETCH_CONNECTION_INTERRUPTED", "the connection was interrupted"),
        ("connect ENETUNREACH 10.0.0.1:443", "ENETUNREACH", "WEB_FETCH_NETWORK_UNREACHABLE", "the network or host is unreachable"),
        ("connect EHOSTUNREACH 10.0.0.1:443", "EHOSTUNREACH", "WEB_FETCH_NETWORK_UNREACHABLE", "the network or host is unreachable"),
    ] {
        assert_eq!(
            classified(fetch_failed(system(detail, system_code))),
            (code.to_owned(), format!("web fetch failed: {summary} ({system_code}): {detail}"))
        );
    }
    assert_eq!(
        classified(fetch_failed(system("write EPROTO", "EPROTO"))),
        ("WEB_FETCH_NETWORK_ERROR".into(), "web fetch failed: the network request failed (EPROTO): write EPROTO".into())
    );
    // A non-string code reads as no code.
    assert_eq!(
        classified(fetch_failed(Cause::error("socket hang up", None))).1,
        "web fetch failed: the network request failed: socket hang up"
    );
    assert_eq!(
        classified(fetch_failed(Cause::error("bad port", None))),
        ("WEB_FETCH_NETWORK_ERROR".into(), "web fetch failed: the network request failed: bad port".into())
    );
}

#[test]
fn multi_address_transport_failures() {
    let both = Cause::aggregate(
        vec![
            system("connect ECONNREFUSED ::1:8080", "ECONNREFUSED"),
            system("connect ECONNREFUSED 127.0.0.1:8080", "ECONNREFUSED"),
        ],
        "",
    );
    assert_eq!(
        classified(fetch_failed(both)),
        (
            "WEB_FETCH_CONNECTION_REFUSED".into(),
            "web fetch failed: the server refused the connection (ECONNREFUSED): connect ECONNREFUSED ::1:8080; connect ECONNREFUSED 127.0.0.1:8080".into()
        )
    );
    let family = Cause::aggregate(
        vec![
            system("connect ENETUNREACH 2001:db8::1:443", "ENETUNREACH"),
            system("connect ECONNREFUSED 192.0.2.1:443", "ECONNREFUSED"),
        ],
        "",
    );
    assert_eq!(
        classified(fetch_failed(family)),
        (
            "WEB_FETCH_CONNECTION_REFUSED".into(),
            "web fetch failed: the server refused the connection: connect ENETUNREACH 2001:db8::1:443; connect ECONNREFUSED 192.0.2.1:443".into()
        )
    );
    let two = Cause::aggregate(
        vec![
            system("connect ETIMEDOUT 2001:db8::1:443", "ETIMEDOUT"),
            system("connect ECONNREFUSED 192.0.2.1:443", "ECONNREFUSED"),
        ],
        "",
    );
    assert_eq!(classified(fetch_failed(two)).0, "WEB_FETCH_NETWORK_ERROR");
    let attempts = |n: usize| Cause::aggregate((1..=n).map(|i| Cause::error(format!("attempt {i}"), None)).collect(), "");
    assert_eq!(
        classified(fetch_failed(attempts(4))).1,
        "web fetch failed: the network request failed: attempt 1; attempt 2; attempt 3; attempt 4"
    );
    assert_eq!(
        classified(fetch_failed(attempts(5))).1,
        "web fetch failed: the network request failed: attempt 1; attempt 2; attempt 3; attempt 4; 1 more"
    );
    let inner = Cause::aggregate(vec![Cause::error("deep", None)], "inner attempts");
    assert_eq!(
        classified(Cause::aggregate(vec![inner], "")).1,
        "web fetch failed: the network request failed: inner attempts"
    );
}

#[test]
fn transport_failure_detail() {
    assert_eq!(
        classified(Cause::Value("socket closed".into())).1,
        "web fetch failed: the network request failed: socket closed"
    );
    assert_eq!(
        classified(fetch_failed(Cause::Value("socket closed".into()))).1,
        "web fetch failed: the network request failed: socket closed"
    );
    let mut chain = Cause::error("hop 0", None);
    for hop in 1..=5 {
        chain = Cause::error(format!("hop {hop}"), None).caused_by(chain);
    }
    assert_eq!(classified(chain).1, "web fetch failed: the network request failed: hop 1");
    assert_eq!(
        classified(fetch_failed(Cause::aggregate(vec![], ""))).1,
        "web fetch failed: the network request failed: TypeError: fetch failed"
    );
    let prefix = "web fetch failed: the server certificate could not be verified (ERR_TLS_CERT_ALTNAME_INVALID): ";
    let long = |n: usize| fetch_failed(system(&"x".repeat(n), "ERR_TLS_CERT_ALTNAME_INVALID"));
    assert_eq!(classified(long(500)).1, format!("{prefix}{}", "x".repeat(500)));
    assert_eq!(classified(long(501)).1, format!("{prefix}{}…", "x".repeat(500)));
}

// ---- plugin registration ----

fn root() -> Context {
    Root::new(RootFacts {
        home: std::env::temp_dir(),
        cwd: "/".into(),
        env: HashMap::new(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    })
}

#[tokio::test]
async fn registers_the_provider_into_web_and_validates_config() {
    let server = serve(|_r, s| text(s, 200, "default"));
    let ctx = root();
    ctx.plugin(Arc::new(super::super::runtime::WebPlugin), json!({"fetchProvider": "http"}), Default::default())
        .unwrap();
    let web = ctx.get::<WebRuntime>("web").unwrap();
    let fiber = ctx.plugin(Arc::new(HttpFetchPlugin), json!({}), Default::default()).unwrap();
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let request = || WebFetchRequest { url: format!("{}/", server.base) };
    assert_eq!(web.fetch(request(), None).await.unwrap().status_code, 200);
    fiber.stop(&ctx);
    ctx.root().settle().await;
    assert_eq!(
        web.fetch(request(), None).await.unwrap_err().code.as_deref(),
        Some("WEB_PROVIDER_CONFIGURED_MISSING")
    );
    for (config, message) in [
        (json!({"maxResponseBytes": -1}), "maxResponseBytes must be a positive finite number"),
        (json!({"timeoutMs": 0}), "timeoutMs must be a positive finite number"),
        (json!({"timeoutMs": 2_147_483_648u64}), "timeoutMs must be no greater than 2147483647"),
        (json!({"maxRedirects": 1.5}), "maxRedirects must be a non-negative integer"),
        (json!({"maxRedirects": -1}), "maxRedirects must be a non-negative integer"),
    ] {
        let error = parse_limits(&config).unwrap_err();
        assert!(error.contains(message), "{error}");
    }
    let fiber = ctx.plugin(Arc::new(HttpFetchPlugin), json!({"maxRedirects": 0}), Default::default()).unwrap();
    assert_eq!(fiber.state(), FiberState::Active);
    assert_eq!(web.fetch(request(), None).await.unwrap().status_code, 200);
}
