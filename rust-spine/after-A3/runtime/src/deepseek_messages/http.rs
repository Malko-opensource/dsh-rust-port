use super::{
    http_contract, provider_error, MessagesDecoder, PreparedMessages, ProviderFailure,
    ProviderHeaders, StreamChunk,
};
use reqwest::{
    header::{HeaderMap, HeaderValue, ACCEPT, CONTENT_TYPE, USER_AGENT},
    Client, RequestBuilder, Response, Url,
};
use std::{
    collections::VecDeque,
    future::{pending, Future},
    sync::OnceLock,
    time::Duration,
};
use tokio::{sync::watch, time::Instant};

#[derive(Clone, Copy)]
pub enum CredentialKind {
    Account,
    ApiKey,
}

/// Credentials authorized by the native provider registry for one Messages endpoint.
pub struct MessagesCredential {
    endpoint: Url,
    kind: CredentialKind,
    headers: HeaderMap,
    revoked: Option<watch::Receiver<bool>>,
}

impl MessagesCredential {
    pub fn new(
        base_url: &str,
        kind: CredentialKind,
        mut headers: HeaderMap,
        revoked: Option<watch::Receiver<bool>>,
    ) -> Result<Self, ProviderFailure> {
        if headers.is_empty() || headers.values().all(|value| value.as_bytes().is_empty()) {
            return Err(ProviderFailure::new(
                "MISSING_CREDENTIAL",
                "No DeepSeek credential is available",
            ));
        }
        for (_, value) in &mut headers {
            value.set_sensitive(true);
        }
        Ok(Self {
            endpoint: endpoint(base_url)?,
            kind,
            headers,
            revoked,
        })
    }
}

/// The provider serializer supplies the exact Messages JSON and applicable beta flags.
pub struct MessagesRequest<'a> {
    pub session_id: Option<&'a str>,
    pub user_id: &'a str,
    pub payload: &'a PreparedMessages,
    pub compaction: bool,
    pub additional_headers: HeaderMap,
}

pub struct MessagesClient {
    http: Client,
    endpoint: Url,
    idle: Duration,
}

fn invalid(message: impl Into<String>) -> ProviderFailure {
    ProviderFailure::new("INVALID_REQUEST", message)
}

fn endpoint(base: &str) -> Result<Url, ProviderFailure> {
    let mut url = Url::parse(base).map_err(|_| invalid("Invalid DeepSeek Messages API root"))?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(invalid(
            "DeepSeek Messages API root must be HTTP(S) without credentials, query or fragment",
        ));
    }
    let path = url.path().trim_end_matches('/');
    let path = if path.ends_with("/v1") {
        format!("{path}/messages")
    } else {
        format!("{path}/v1/messages")
    };
    url.set_path(&path);
    Ok(url)
}

fn user_agent() -> Result<HeaderValue, ProviderFailure> {
    static PRODUCT: OnceLock<regex::Regex> = OnceLock::new();
    let mut value = http_contract::USER_AGENT.to_owned();
    if let Some(suffix) =
        std::env::var_os("DSH_USER_AGENT_SUFFIX").filter(|suffix| !suffix.is_empty())
    {
        let suffix = suffix
            .to_str()
            .ok_or_else(|| invalid("Invalid DeepSeek User-Agent suffix"))?;
        let product = PRODUCT.get_or_init(|| {
            regex::Regex::new(r"^[!#$%&'*+.^_`|~0-9A-Za-z-]+(?:/[!#$%&'*+.^_`|~0-9A-Za-z-]+)?$")
                .unwrap()
        });
        if !product.is_match(suffix) {
            return Err(invalid("Invalid DeepSeek User-Agent suffix"));
        }
        value.push(' ');
        value.push_str(suffix);
    }
    HeaderValue::from_str(&value).map_err(|_| invalid("Invalid DeepSeek User-Agent header"))
}

fn header_value(value: &str, name: &str) -> Result<HeaderValue, ProviderFailure> {
    HeaderValue::from_str(value).map_err(|_| invalid(format!("Invalid DeepSeek {name} header")))
}

impl MessagesClient {
    pub fn new(base_url: &str, idle: Duration) -> Result<Self, ProviderFailure> {
        // Match the range of the timeout implementation in the released adapter.
        if idle.is_zero() || idle > Duration::from_millis(i32::MAX as u64) {
            return Err(invalid("Invalid DeepSeek Messages idle timeout"));
        }
        let http = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .referer(false)
            .build()
            .map_err(|_| transport_failed())?;
        Ok(Self {
            http,
            endpoint: endpoint(base_url)?,
            idle,
        })
    }

    pub fn stream(
        &self,
        request: MessagesRequest<'_>,
        auth: MessagesCredential,
        cancellation: Option<watch::Receiver<bool>>,
    ) -> Result<MessagesStream, ProviderFailure> {
        if auth.endpoint != self.endpoint {
            return Err(ProviderFailure::new(
                "MISSING_CREDENTIAL",
                "DeepSeek credential does not authorize this endpoint",
            ));
        }
        let mut headers = HeaderMap::new();
        headers.insert(USER_AGENT, user_agent()?);
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        headers.insert(ACCEPT, HeaderValue::from_static("text/event-stream"));
        headers.insert(
            "anthropic-version",
            HeaderValue::from_static(http_contract::ANTHROPIC_VERSION),
        );
        headers.insert(
            "x-deepseek-harness-user-id",
            header_value(request.user_id, "user id")?,
        );
        if let Some(session) = request.session_id {
            headers.insert(
                "x-deepseek-harness-session-id",
                header_value(session, "session id")?,
            );
        }
        let betas = [
            request
                .payload
                .files_beta
                .then_some(http_contract::MESSAGES_FILES_BETA),
            request
                .payload
                .tool_changes_beta
                .then_some(http_contract::MESSAGES_TOOL_CHANGES_BETA),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
        if !betas.is_empty() {
            headers.insert("anthropic-beta", header_value(&betas.join(","), "betas")?);
        }
        merge_headers(&mut headers, request.additional_headers);
        merge_headers(&mut headers, auth.headers);
        if request.compaction {
            headers.insert("x-deepseek-harness-compact", HeaderValue::from_static("1"));
        }
        let request_builder = self
            .http
            .post(self.endpoint.clone())
            .headers(headers)
            .body(request.payload.body.get().to_owned());
        Ok(MessagesStream {
            request: Some(request_builder),
            response: None,
            decoder: MessagesDecoder::new(request.payload.model.clone()),
            idle: self.idle,
            signals: Signals {
                cancellation,
                revoked: auth.revoked,
                kind: auth.kind,
            },
            chunks: VecDeque::new(),
            terminal: None,
        })
    }
}

fn merge_headers(target: &mut HeaderMap, source: HeaderMap) {
    for name in source.keys() {
        // These describe the connection, not the authorized application request.
        if matches!(
            name.as_str(),
            "host" | "content-length" | "connection" | "transfer-encoding" | "proxy-authorization"
        ) {
            continue;
        }
        target.remove(name);
        for value in source.get_all(name) {
            target.append(name.clone(), value.clone());
        }
    }
}

fn transport_failed() -> ProviderFailure {
    ProviderFailure::new("TRANSPORT", "DeepSeek Messages transport failed")
}

async fn signalled(signal: &mut Option<watch::Receiver<bool>>) {
    if let Some(signal) = signal {
        if signal.wait_for(|value| *value).await.is_ok() {
            return;
        }
    }
    pending::<()>().await;
}

struct Signals {
    cancellation: Option<watch::Receiver<bool>>,
    revoked: Option<watch::Receiver<bool>>,
    kind: CredentialKind,
}

impl Signals {
    fn aborted() -> ProviderFailure {
        ProviderFailure::new("ABORTED", "DeepSeek Messages request aborted")
    }

    fn revoked(kind: CredentialKind) -> ProviderFailure {
        match kind {
            CredentialKind::Account => ProviderFailure::new("ACCOUNT_SIGN_IN_REQUIRED",
                "The DeepSeek account signed out before this request finished. Sign in to DeepSeek to use the account provider."),
            CredentialKind::ApiKey => Self::aborted(),
        }
    }

    fn check(&self) -> Result<(), ProviderFailure> {
        if self
            .cancellation
            .as_ref()
            .is_some_and(|signal| *signal.borrow())
        {
            return Err(Self::aborted());
        }
        if self.revoked.as_ref().is_some_and(|signal| *signal.borrow()) {
            return Err(Self::revoked(self.kind));
        }
        Ok(())
    }

    async fn wait<T>(
        &mut self,
        deadline: Instant,
        future: impl Future<Output = Result<T, reqwest::Error>>,
    ) -> Result<T, ProviderFailure> {
        tokio::select! {
            biased;
            _ = signalled(&mut self.cancellation) => Err(Self::aborted()),
            _ = signalled(&mut self.revoked) => Err(Self::revoked(self.kind)),
            _ = tokio::time::sleep_until(deadline) => Err(ProviderFailure::new("TIMEOUT", "DeepSeek Messages stream idle timeout")),
            result = future => result.map_err(|_| transport_failed()),
        }
    }

    fn map_account_failure(&self, mut failure: ProviderFailure) -> ProviderFailure {
        if matches!(self.kind, CredentialKind::Account) {
            if failure.code == "QUOTA" {
                failure.code = "ACCOUNT_QUOTA".into();
            } else if failure.status == Some(401) {
                failure.code = "ACCOUNT_TOKEN_INVALID".into();
            }
        }
        failure
    }
}

pub struct MessagesStream {
    request: Option<RequestBuilder>,
    response: Option<Response>,
    decoder: MessagesDecoder,
    signals: Signals,
    idle: Duration,
    chunks: VecDeque<StreamChunk>,
    terminal: Option<Result<(), ProviderFailure>>,
}

impl MessagesStream {
    pub fn model(&self) -> &str {
        self.decoder.model()
    }

    pub(crate) fn caller_aborted(&self) -> bool {
        self.signals
            .cancellation
            .as_ref()
            .is_some_and(|signal| *signal.borrow())
    }

    /// Await one chunk. Each demand has its own idle window, renewed by complete
    /// SSE frames and comments. Time spent by the consumer is outside the window.
    pub async fn next_chunk(&mut self) -> Result<Option<StreamChunk>, ProviderFailure> {
        if self.terminal.is_none() || !self.chunks.is_empty() {
            if let Err(failure) = self.signals.check() {
                self.chunks.clear();
                self.end(Err(failure));
            }
        }
        if self.terminal.is_none() && self.chunks.is_empty() {
            let result = self.fill().await;
            match result {
                Ok(true) => self.end(Ok(())),
                Ok(false) => {}
                Err(failure) => self.end(Err(self.signals.map_account_failure(failure))),
            }
        }
        if let Some(chunk) = self.chunks.pop_front() {
            return Ok(Some(chunk));
        }
        self.terminal.clone().unwrap_or(Ok(())).map(|()| None)
    }

    fn end(&mut self, result: Result<(), ProviderFailure>) {
        self.request = None;
        self.response = None;
        self.terminal = Some(result);
    }

    async fn fill(&mut self) -> Result<bool, ProviderFailure> {
        let mut deadline = Instant::now() + self.idle;
        if let Some(request) = self.request.take() {
            let response = self.signals.wait(deadline, request.send()).await?;
            if matches!(response.status().as_u16(), 301 | 302 | 303 | 307 | 308) {
                return Err(transport_failed());
            }
            if !response.status().is_success() {
                let status = response.status().as_u16();
                let headers = response.headers().clone();
                let bytes = self.signals.wait(deadline, response.bytes()).await?;
                let header = |key: &str| headers.get(key).and_then(|value| value.to_str().ok());
                let metadata = ProviderHeaders {
                    retry_after: header("retry-after"),
                    request_id: header("request-id")
                        .or_else(|| header("x-request-id"))
                        .or_else(|| header("x-deepseek-request-id")),
                };
                return Err(provider_error(
                    &bytes,
                    status,
                    metadata,
                    chrono::Utc::now().timestamp_millis(),
                ));
            }
            self.response = Some(response);
        }
        let response = self.response.as_mut().ok_or_else(transport_failed)?;
        loop {
            let Some(bytes) = self.signals.wait(deadline, response.chunk()).await? else {
                self.decoder.finish()?;
                return Ok(true);
            };
            let complete = self.decoder.push(
                &bytes,
                || deadline = Instant::now() + self.idle,
                |chunk| self.chunks.push_back(chunk),
            )?;
            if complete || !self.chunks.is_empty() {
                return Ok(complete);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    #[tokio::test]
    #[cfg_attr(
        not(windows),
        ignore = "Provider HTTP integration is verified on Windows"
    )]
    async fn sends_bound_credential_and_decodes_a_messages_response() {
        let socket = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let base = format!("http://{}/deployment/v1/", socket.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut connection, _) = socket.accept().unwrap();
            connection
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut request = Vec::new();
            while !request.windows(4).any(|bytes| bytes == b"\r\n\r\n") {
                let mut buffer = [0; 1024];
                let count = connection.read(&mut buffer).unwrap();
                assert!(count > 0);
                request.extend_from_slice(&buffer[..count]);
            }
            let body = concat!(
                ": hello\n\n",
                "data: {\"type\":\"message_start\",\"message\":{\"usage\":{}}}\n\n",
                "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"hi\"}}\n\n",
                "data: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
                "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"}}\n\n",
                "data: {\"type\":\"message_stop\"}\n\n",
            );
            write!(connection,
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()).unwrap();
            String::from_utf8(request).unwrap()
        });
        let mut client = MessagesClient::new(&base, Duration::from_secs(5)).unwrap();
        client.http = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap();
        let mut headers = HeaderMap::new();
        headers.insert("x-api-key", HeaderValue::from_static("mock-credential"));
        let credential =
            MessagesCredential::new(&base, CredentialKind::ApiKey, headers, None).unwrap();
        use super::super::{prepare_messages, GenerateOptions, MessagesRoute, RequestImages};
        use serde_json::value::RawValue;
        let user: Box<RawValue> =
            serde_json::from_str(r#"{"role":"user","content":[{"type":"text","text":"Example"}]}"#)
                .unwrap();
        let developer: Box<RawValue> = serde_json::from_str(
            r#"{"role":"developer","content":[{"type":"tool-addition","toolName":"tool"}]}"#,
        )
        .unwrap();
        let payload = prepare_messages(
            GenerateOptions {
                model: "mock",
                reasoning_effort: None,
                system: None,
                max_tokens: None,
                temperature: None,
                stop: None,
                tools: None,
            },
            &MessagesRoute {
                default_max_tokens: 10,
                model_max_tokens: None,
                default_reasoning_effort: None,
                thinking_disabled: false,
                system_updates_in_history: true,
            },
            &[&user, &developer],
            &RequestImages::default(),
            |_| None,
            |_| {},
        )
        .unwrap();
        let request = MessagesRequest {
            session_id: Some("session"),
            user_id: "user",
            payload: &payload,
            compaction: false,
            additional_headers: HeaderMap::new(),
        };
        let mut stream = client.stream(request, credential, None).unwrap();
        assert!(matches!(
            stream.next_chunk().await.unwrap(),
            Some(StreamChunk::BlockStart { .. })
        ));
        assert!(matches!(
            stream.next_chunk().await.unwrap(),
            Some(StreamChunk::TextDelta { .. })
        ));
        assert!(matches!(
            stream.next_chunk().await.unwrap(),
            Some(StreamChunk::BlockEnd { .. })
        ));
        assert!(matches!(
            stream.next_chunk().await.unwrap(),
            Some(StreamChunk::Usage { .. })
        ));
        assert!(matches!(
            stream.next_chunk().await.unwrap(),
            Some(StreamChunk::Finish { .. })
        ));
        assert!(stream.next_chunk().await.unwrap().is_none());
        let request = server.join().unwrap().to_ascii_lowercase();
        assert!(request.starts_with("post /deployment/v1/messages http/1.1\r\n"));
        assert!(request.contains("\r\nx-api-key: mock-credential\r\n"));
        assert!(
            request.contains("\r\nanthropic-beta: mid-conversation-tool-changes-2026-07-01\r\n")
        );
    }
}
