from make import patch
rel='runtime/src/deepseek_messages/http.rs'
patch(rel,[
('''use tokio::{sync::watch, time::Instant};''','''use tokio::{sync::watch, time::Instant};
use crate::experimental::inspector::capture::{
    observe_built, ObservedRequest, BODY_TERMINATED, FETCH_FAILED,
};'''),
('''    fn end(&mut self, result: Result<(), ProviderFailure>) {
        self.request = None;
        self.response = None;
        self.terminal = Some(result);
    }''','''    fn end(&mut self, result: Result<(), ProviderFailure>) {
        self.request = None;
        let response = self.response.take();
        // Inspector capture. The original's response clone kept reading after the consumer
        // stopped at `message_stop`; a failure drops the observation, which records the
        // abort the original's `consumer.abort()` caused.
        if let (Ok(()), Some(response), Some(observed)) = (&result, response, self.observed.take()) {
            drain_capture(response, observed, self.idle);
        }
        self.observed = None;
        self.terminal = Some(result);
    }'''),
('''        if let Some(request) = self.request.take() {
            let response = self.signals.wait(deadline, request.send()).await?;
            if matches!(response.status().as_u16(), 301 | 302 | 303 | 307 | 308) {
                return Err(transport_failed());
            }''','''        if let Some(request) = self.request.take() {
            let (client, request) = request.build_split();
            let request = request.map_err(|_| transport_failed())?;
            // Inspector capture starts when the request is actually sent. An abort or the idle
            // timeout drops the observation (`fetch/error`, AbortError, canceled).
            self.observed = observe_built(&request);
            let sent = self
                .signals
                .wait(deadline, async { Ok::<_, reqwest::Error>(client.execute(request).await) })
                .await?;
            let response = match sent {
                Ok(response) => response,
                Err(_) => {
                    if let Some(observed) = self.observed.take() {
                        observed.fail(FETCH_FAILED, false);
                    }
                    return Err(transport_failed());
                }
            };
            if matches!(response.status().as_u16(), 301 | 302 | 303 | 307 | 308) {
                // `redirect: 'error'`: fetch rejects before any response is published.
                if let Some(observed) = self.observed.take() {
                    observed.fail(FETCH_FAILED, false);
                }
                return Err(transport_failed());
            }
            if let Some(observed) = self.observed.as_mut() {
                observed.response_head(&response);
            }'''),
('''                let bytes = self.signals.wait(deadline, response.bytes()).await?;''','''                let bytes = match self
                    .signals
                    .wait(deadline, async { Ok::<_, reqwest::Error>(response.bytes().await) })
                    .await?
                {
                    Ok(bytes) => bytes,
                    Err(_) => {
                        if let Some(observed) = self.observed.take() {
                            observed.finish(Some(BODY_TERMINATED));
                        }
                        return Err(transport_failed());
                    }
                };
                if let Some(mut observed) = self.observed.take() {
                    observed.response_body(&bytes);
                    observed.finish(None);
                }'''),
('''        let response = self.response.as_mut().ok_or_else(transport_failed)?;
        loop {
            let Some(bytes) = self.signals.wait(deadline, response.chunk()).await? else {
                self.decoder.finish()?;
                return Ok(true);
            };''','''        let response = self.response.as_mut().ok_or_else(transport_failed)?;
        loop {
            let read = self
                .signals
                .wait(deadline, async { Ok::<_, reqwest::Error>(response.chunk().await) })
                .await?;
            let Some(bytes) = (match read {
                Ok(bytes) => bytes,
                Err(_) => {
                    // A body read failure keeps its own error (the clone reader's error).
                    if let Some(observed) = self.observed.take() {
                        observed.finish(Some(BODY_TERMINATED));
                    }
                    return Err(transport_failed());
                }
            }) else {
                if let Some(observed) = self.observed.take() {
                    observed.finish(None);
                }
                self.decoder.finish()?;
                return Ok(true);
            };
            if let Some(observed) = self.observed.as_mut() {
                observed.response_body(&bytes);
            }'''),
('''pub struct MessagesStream {
    request: Option<RequestBuilder>,
    response: Option<Response>,''','''pub struct MessagesStream {
    request: Option<RequestBuilder>,
    response: Option<Response>,
    /// Inspector observation of the sent request; dropping it unfinished records the abort.
    observed: Option<ObservedRequest>,'''),
('''            request: Some(request_builder),
            response: None,''','''            request: Some(request_builder),
            response: None,
            observed: None,'''),
('''fn merge_headers(target: &mut HeaderMap, source: HeaderMap) {''','''/// Inspector capture of a completed stream: read the rest of the response to HTTP EOF, as the
/// original's response clone did, within one idle window per read. A read failure keeps its
/// error; an idle read drops the observation (AbortError).
fn drain_capture(mut response: Response, mut observed: ObservedRequest, idle: Duration) {
    let Ok(runtime) = tokio::runtime::Handle::try_current() else { return };
    runtime.spawn(async move {
        loop {
            match tokio::time::timeout(idle, response.chunk()).await {
                Ok(Ok(Some(bytes))) => observed.response_body(&bytes),
                Ok(Ok(None)) => return observed.finish(None),
                Ok(Err(_)) => return observed.finish(Some(BODY_TERMINATED)),
                Err(_) => return,
            }
        }
    });
}

fn merge_headers(target: &mut HeaderMap, source: HeaderMap) {'''),
],'01-provider-http.patch')
