//! Stream-mode Remote methods (ask 55): the original's
//! `@Remote({ mode: 'stream' })` (mcp manager `watch(signal)`, the job,
//! session, terminal and workspace controllers, deepseek-account) as one
//! carrier shape over [`super::ServiceBridge::open`]: open, then `next()`
//! until it ends (`None`) or fails (`Some(Err)`); an optional uplink takes
//! client items; the caller's signal aborts it. Everything runs on the
//! runtime thread (thread policy): producers on other threads feed it
//! through a channel, never through host handles.
use super::remote_error::RemoteError;
use super::BoxFuture;
use serde_json::{json, Value};
use tokio::sync::mpsc;

/// One open stream.
pub trait RemoteStream: Send {
    /// The next item; `None` ends the stream, `Some(Err)` fails it.
    fn next(&mut self) -> BoxFuture<'_, Option<Result<Value, RemoteError>>>;
    /// Deliver one uplink item (streams with an input side, such as
    /// `terminal/attach`); `Err` fails the stream.
    fn send(&mut self, item: Value) -> BoxFuture<'_, Result<(), RemoteError>> {
        let _ = item;
        Box::pin(async {
            Err(RemoteError::new(
                "gateway/input-invalid",
                "this stream takes no input",
                json!({}),
            ))
        })
    }
    /// End the uplink (the input iterator's `return()`).
    fn close_input(&mut self) {}
}

pub type BoxRemoteStream = Box<dyn RemoteStream>;

/// `gateway/method-unavailable` for a stream method the bridge lacks.
pub fn unavailable(method: &str) -> RemoteError {
    RemoteError::new(
        "gateway/method-unavailable",
        format!("Remote method {method} is unavailable"),
        json!({ "endpoint": method }),
    )
}

/// A stream fed by a channel: the producer sends items and drops the sender
/// to end it; an `Err` item fails it and is its last item.
pub struct ChannelStream {
    receiver: mpsc::Receiver<Result<Value, RemoteError>>,
    failed: bool,
}

impl ChannelStream {
    /// A stream and the sender that feeds it.
    pub fn new(capacity: usize) -> (mpsc::Sender<Result<Value, RemoteError>>, Self) {
        let (sender, receiver) = mpsc::channel(capacity.max(1));
        (
            sender,
            Self {
                receiver,
                failed: false,
            },
        )
    }
}

impl RemoteStream for ChannelStream {
    fn next(&mut self) -> BoxFuture<'_, Option<Result<Value, RemoteError>>> {
        Box::pin(async move {
            if self.failed {
                return None;
            }
            let item = self.receiver.recv().await;
            if matches!(item, Some(Err(_))) {
                self.failed = true;
                self.receiver.close();
            }
            item
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ask 55: a channel stream delivers items in order, ends when the
    /// producer drops, and a failure is its last item.
    #[tokio::test]
    async fn channel_streams_end_and_fail_like_the_carrier() {
        let (sender, mut stream) = ChannelStream::new(4);
        sender.send(Ok(json!(1))).await.unwrap();
        sender.send(Ok(json!(2))).await.unwrap();
        drop(sender);
        assert_eq!(stream.next().await.unwrap().unwrap(), json!(1));
        assert_eq!(stream.next().await.unwrap().unwrap(), json!(2));
        assert!(stream.next().await.is_none());

        let (sender, mut stream) = ChannelStream::new(4);
        sender
            .send(Err(RemoteError::new("gateway/internal", "boom", json!({}))))
            .await
            .unwrap();
        let _ = sender.send(Ok(json!(3))).await;
        assert_eq!(
            stream.next().await.unwrap().unwrap_err().code,
            "gateway/internal"
        );
        assert!(stream.next().await.is_none(), "an item followed a failure");
        assert_eq!(
            stream.send(json!({})).await.unwrap_err().code,
            "gateway/input-invalid"
        );
    }
}
