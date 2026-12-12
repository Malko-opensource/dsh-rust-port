//! The live worker against a local raw Relay: a refused registration and a request round trip.
//! The expected IPC events are the worker's recorded behaviour (gateway_worker_tests.rs: the
//! "deferred close after refusal" and "request routing" scenarios) with `ws`'s real event order
//! (relay_socket_tests.rs: `unexpected-response`, then `error`, then `close`).

use super::*;
use crate::experimental::liveshare::relay_socket::{accept_key, relay_client};
use crate::experimental::liveshare_protocol::js_json::js_str;
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const TOKEN: &str = "11111111-1111-4111-8111-111111111111";

struct Relay {
    stream: TcpStream,
    head: String,
    buffer: Vec<u8>,
}

async fn accept(listener: &TcpListener) -> Relay {
    let (mut stream, _) = listener.accept().await.unwrap();
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 4096];
    let end = loop {
        let n = stream.read(&mut chunk).await.unwrap();
        assert!(n > 0, "the request head");
        buffer.extend_from_slice(&chunk[..n]);
        if let Some(at) = buffer.windows(4).position(|w| w == b"\r\n\r\n") {
            break at;
        }
    };
    let head = String::from_utf8_lossy(&buffer[..end]).into_owned();
    buffer.drain(..end + 4);
    Relay {
        stream,
        head,
        buffer,
    }
}

impl Relay {
    fn header(&self, name: &str) -> Option<String> {
        self.head.split("\r\n").find_map(|line| {
            let (key, value) = line.split_once(':')?;
            key.trim()
                .eq_ignore_ascii_case(name)
                .then(|| value.trim().to_owned())
        })
    }
    async fn upgrade(&mut self) {
        let key = self.header("sec-websocket-key").unwrap();
        let answer = format!(
            "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\n\r\n",
            accept_key(&key)
        );
        self.stream.write_all(answer.as_bytes()).await.unwrap();
    }
    async fn send_text(&mut self, text: &str) {
        let mut frame = vec![0x81, text.len() as u8];
        frame.extend_from_slice(text.as_bytes());
        self.stream.write_all(&frame).await.unwrap();
    }
    /// The next client frame: (opcode, unmasked payload).
    async fn frame(&mut self) -> (u8, Vec<u8>) {
        let mut chunk = [0u8; 4096];
        loop {
            if self.buffer.len() >= 6 {
                let len = (self.buffer[1] & 127) as usize;
                assert!(len < 126);
                if self.buffer.len() >= 6 + len {
                    let mask: Vec<u8> = self.buffer[2..6].to_vec();
                    let payload = self.buffer[6..6 + len]
                        .iter()
                        .enumerate()
                        .map(|(i, b)| b ^ mask[i % 4])
                        .collect();
                    let opcode = self.buffer[0] & 15;
                    self.buffer.drain(..6 + len);
                    return (opcode, payload);
                }
            }
            let n = self.stream.read(&mut chunk).await.unwrap();
            assert!(n > 0, "a client frame");
            self.buffer.extend_from_slice(&chunk[..n]);
        }
    }
}

struct Host {
    input: mpsc::UnboundedSender<GatewayInput>,
    outputs: Rc<RefCell<Vec<GatewayOutput>>>,
    done: tokio::task::JoinHandle<Result<i32, Uncaught>>,
}

fn start() -> Host {
    let (input, receiver) = mpsc::unbounded_channel();
    let outputs = Rc::new(RefCell::new(Vec::new()));
    let sink = outputs.clone();
    let output: Rc<RefCell<dyn FnMut(GatewayOutput)>> =
        Rc::new(RefCell::new(move |o| sink.borrow_mut().push(o)));
    let done = tokio::task::spawn_local(run_gateway(
        receiver,
        output,
        relay_client().unwrap(),
        Clock::system(),
    ));
    Host {
        input,
        outputs,
        done,
    }
}

impl Host {
    fn command(&self, value: Value) {
        let _ = self
            .input
            .send(GatewayInput::Command(JsJson::from_plain(value)));
    }
    fn events(&self) -> Vec<Value> {
        self.outputs
            .borrow()
            .iter()
            .filter_map(|o| match o {
                GatewayOutput::Event(e) => Some(e.clone().into_plain()),
                _ => None,
            })
            .collect()
    }
    async fn until(&self, count: usize) -> Vec<Value> {
        for _ in 0..500 {
            if self.events().len() >= count {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        self.events()
    }
}

fn add_share(port: u16) -> Value {
    json!({"type": "add-share", "registrationToken": TOKEN, "share": {
        "shareId": "share", "sessionId": "session", "sessionTitle": "Session", "accessMode": "open",
        "relay": format!("http://127.0.0.1:{port}"), "gatewayToken": "gateway-token",
        "ownerDisplayName": "Owner", "allowedSubjectIds": [], "ownerCredential": "cred"}})
}

fn local<F: std::future::Future<Output = ()>>(test: F) -> impl std::future::Future<Output = ()> {
    let set = tokio::task::LocalSet::new();
    async move { set.run_until(test).await }
}

#[tokio::test]
async fn stops_a_share_the_relay_refuses() {
    local(async {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let host = start();
        host.command(add_share(port));
        let mut relay = accept(&listener).await;
        assert!(relay.head.starts_with("GET /__tunnel_gateway__?shareId=share&"), "{}", relay.head);
        assert_eq!(relay.header("authorization").as_deref(), Some("Bearer gateway-token"));
        assert_eq!(relay.header("x-liveshare-owner-credential").as_deref(), Some("cred"));
        relay
            .stream
            .write_all(b"HTTP/1.1 401 Unauthorized\r\ncontent-length: 0\r\n\r\n")
            .await
            .unwrap();
        let events = host.until(3).await;
        let refusal = "relay refused registration status=401";
        assert_eq!(
            events,
            vec![
                json!({"type": "ready"}),
                json!({"type": "share-error", "registrationToken": TOKEN, "shareId": "share", "message": refusal}),
                json!({"type": "share-error", "registrationToken": TOKEN, "shareId": "share", "message": refusal, "reconnectStopped": true}),
            ]
        );
        let warns: Vec<String> = host
            .outputs
            .borrow()
            .iter()
            .filter_map(|o| match o {
                GatewayOutput::Warn(w) => Some(w.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(
            warns,
            vec![
                format!("[liveshare] worker gateway closed share=share code=1006 reason=gateway-error {refusal} socketReason= retryMs=500"),
                format!("[liveshare] worker stopped share=share {refusal}"),
            ]
        );
        host.input.send(GatewayInput::Disconnect).ok();
        assert_eq!(host.done.await.unwrap(), Ok(0));
    })
    .await;
}

#[tokio::test]
async fn routes_a_relay_request_to_the_host_and_its_answer_back() {
    local(async {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let host = start();
        host.command(add_share(port));
        let mut relay = accept(&listener).await;
        relay.upgrade().await;
        let connected = host.until(2).await;
        assert_eq!(
            connected[1],
            json!({"type": "share-connected", "registrationToken": TOKEN, "shareId": "share"})
        );
        relay
            .send_text(r#"{"type":"share-rpc","id":5,"body":{"op":"read"},"actor":{"providerId":"p","tenantId":"t","subjectId":"alice"}}"#)
            .await;
        let events = host.until(3).await;
        let request = &events[2];
        assert_eq!(request["type"], "share-rpc-request");
        assert_eq!(request["id"], 5);
        assert_eq!(request["body"], json!({"op": "read"}));
        let token = js_str(&request["token"]).unwrap().to_owned();
        host.command(json!({"type": "share-rpc-response", "registrationToken": TOKEN, "token": token,
            "id": 5, "shareId": "share", "status": 200, "body": {"v": 1}}));
        let (opcode, payload) = relay.frame().await;
        assert_eq!(opcode, 1);
        assert_eq!(
            String::from_utf8(payload).unwrap(),
            r#"{"type":"share-rpc-res","id":5,"status":200,"body":{"v":1}}"#
        );
        host.command(json!({"type": "shutdown"}));
        let (opcode, payload) = relay.frame().await;
        assert_eq!(opcode, 8);
        assert_eq!(payload, [&1000u16.to_be_bytes()[..], b"share removed"].concat());
        assert_eq!(host.done.await.unwrap(), Ok(0));
        let last = host.outputs.borrow().last().map(|o| format!("{o:?}"));
        assert_eq!(last.as_deref(), Some("Exit(0)"));
    })
    .await;
}
