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
        // Inspector capture ends at the original's `finally { consumer.abort() }`, which ran
        // only after the generator yielded its last chunks: the response is held until the
        // consumer has taken every queued chunk (or drops the stream). A failure drops the
        // observation now, which records the same abort.
        if let (Ok(()), Some(response), Some(observed)) = (&result, response, self.observed.take()) {
            self.settling = Some((response, observed));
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
('''                let bytes = self.signals.wait(deadline, response.bytes()).await?;''','''                // The error body streams into the capture chunk by chunk, so an abort, idle
                // timeout or read failure keeps the prefix that arrived.
                let mut response = response;
                let mut bytes = Vec::new();
                loop {
                    let read = self
                        .signals
                        .wait(deadline, async { Ok::<_, reqwest::Error>(response.chunk().await) })
                        .await?;
                    match read {
                        Ok(Some(chunk)) => {
                            if let Some(observed) = self.observed.as_mut() {
                                observed.response_body(&chunk);
                            }
                            bytes.extend_from_slice(&chunk);
                        }
                        Ok(None) => break,
                        Err(_) => {
                            if let Some(observed) = self.observed.take() {
                                observed.finish(Some(BODY_TERMINATED));
                            }
                            return Err(transport_failed());
                        }
                    }
                }
                if let Some(observed) = self.observed.take() {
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
    observed: Option<ObservedRequest>,
    /// A completed stream's response and observation, settled once the consumer reaches the
    /// end (the original generator's `finally`).
    settling: Option<(Response, ObservedRequest)>,'''),
('''            request: Some(request_builder),
            response: None,''','''            request: Some(request_builder),
            response: None,
            observed: None,
            settling: None,'''),
('''        if let Some(chunk) = self.chunks.pop_front() {
            return Ok(Some(chunk));
        }
        self.terminal.clone()''','''        if let Some(chunk) = self.chunks.pop_front() {
            return Ok(Some(chunk));
        }
        self.settle();
        self.terminal.clone()'''),
('''    fn end(&mut self, result: Result<(), ProviderFailure>) {''','''    /// Inspector capture at the end of the consumer's iteration (see [`settle_capture`]).
    fn settle(&mut self) {
        if let Some((response, observed)) = self.settling.take() {
            settle_capture(response, observed);
        }
    }

    fn end(&mut self, result: Result<(), ProviderFailure>) {'''),
('''fn merge_headers(target: &mut HeaderMap, source: HeaderMap) {''','''impl Drop for MessagesStream {
    /// A consumer that stops before the end still runs the original's `finally`.
    fn drop(&mut self) {
        self.settle();
    }
}

fn merge_headers(target: &mut HeaderMap, source: HeaderMap) {'''),
('''fn merge_headers(target: &mut HeaderMap, source: HeaderMap) {''','''/// Inspector capture at the end of a completed stream (`finally { consumer.abort() }` in the
/// original adapter): take the bytes, EOF or read error the transport already holds without
/// waiting, then stop. A body still in flight drops the observation, which records the abort
/// (`AbortError`, truncated) exactly as the aborted response clone did. Nothing outlives the
/// stream, so inspector shutdown has no reader to wait for.
fn settle_capture(mut response: Response, mut observed: ObservedRequest) {
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    while !observed.is_ended() {
        let poll = std::pin::pin!(response.chunk()).poll(&mut context);
        match poll {
            std::task::Poll::Ready(Ok(Some(bytes))) => observed.response_body(&bytes),
            std::task::Poll::Ready(Ok(None)) => return observed.finish(None),
            std::task::Poll::Ready(Err(_)) => return observed.finish(Some(BODY_TERMINATED)),
            std::task::Poll::Pending => return,
        }
    }
}

fn merge_headers(target: &mut HeaderMap, source: HeaderMap) {'''),
],'01-provider-http.patch')
