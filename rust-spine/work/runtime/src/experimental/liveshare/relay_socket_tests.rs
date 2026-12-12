//! Replays `tests/rust-port/record-relay-socket.mjs`: the same raw server script runs on a local
//! TCP listener, the Rust socket takes the client actions the recording's `ws` client took, and
//! the client events and the frames the server received must match the recording.

use super::*;
use crate::experimental::liveshare_protocol::js_json::{self, js_str};
use serde_json::{json, Value};
use std::cell::RefCell;
use tokio::net::{TcpListener, TcpStream};

const RECORDED: &str = include_str!("test_frames/relay_socket.json");

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}

fn server_frame(opcode: u8, payload: &[u8], fin: bool) -> Vec<u8> {
    let mut out = vec![if fin { 0x80 } else { 0 } | opcode];
    if payload.len() < 126 {
        out.push(payload.len() as u8);
    } else {
        out.push(126);
        out.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    }
    out.extend_from_slice(payload);
    out
}

/// Decode masked client frames: `[opcode, fin, masked, payload hex]`.
fn decode(buffer: &mut Vec<u8>, out: &mut Vec<Value>) {
    loop {
        if buffer.len() < 2 {
            return;
        }
        let (b0, b1) = (buffer[0], buffer[1]);
        let mut len = (b1 & 127) as usize;
        let mut off = 2;
        if len == 126 {
            if buffer.len() < 4 {
                return;
            }
            len = u16::from_be_bytes([buffer[2], buffer[3]]) as usize;
            off = 4;
        }
        let masked = b1 & 128 != 0;
        let mask = if masked {
            if buffer.len() < off + 4 {
                return;
            }
            let m = buffer[off..off + 4].to_vec();
            off += 4;
            m
        } else {
            vec![0; 4]
        };
        if buffer.len() < off + len {
            return;
        }
        let payload: Vec<u8> = buffer[off..off + len]
            .iter()
            .enumerate()
            .map(|(i, b)| b ^ mask[i % 4])
            .collect();
        out.push(json!([b0 & 15, b0 & 128 != 0, masked, hex(&payload)]));
        buffer.drain(..off + len);
    }
}

#[derive(Default)]
struct ServerLog {
    request: serde_json::Map<String, Value>,
    received: Vec<Value>,
    /// The client half-closed (`'end'` on the server socket).
    ended: bool,
}

async fn serve(stream: TcpStream, script: Vec<Value>, log: Rc<RefCell<ServerLog>>) {
    let (mut rd, mut wr) = stream.into_split();
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 4096];
    // The request head.
    let end = loop {
        let n = rd.read(&mut chunk).await.unwrap_or(0);
        if n == 0 {
            return;
        }
        buffer.extend_from_slice(&chunk[..n]);
        if let Some(at) = buffer.windows(4).position(|w| w == b"\r\n\r\n") {
            break at;
        }
    };
    let head = String::from_utf8_lossy(&buffer[..end]).into_owned();
    buffer.drain(..end + 4);
    let mut lines = head.split("\r\n");
    let key;
    {
        let mut log = log.borrow_mut();
        log.request
            .insert("line".into(), lines.next().unwrap_or_default().into());
        let mut fields = std::collections::HashMap::new();
        for line in lines {
            if let Some((name, value)) = line.split_once(':') {
                fields.insert(name.trim().to_ascii_lowercase(), value.trim().to_owned());
            }
        }
        for (field, name) in [
            ("authorization", "authorization"),
            ("credential", "x-liveshare-owner-credential"),
            ("upgrade", "upgrade"),
            ("version", "sec-websocket-version"),
        ] {
            let value = fields.get(name).map_or(Value::Null, |v| v.clone().into());
            log.request.insert(field.into(), value);
        }
        key = fields.get("sec-websocket-key").cloned().unwrap_or_default();
    }
    // Frames the client sends are read by a local task while the script runs.
    let reader_log = log.clone();
    let (more_tx, mut more) = mpsc::unbounded_channel::<()>();
    tokio::task::spawn_local(async move {
        let mut buffer = buffer;
        loop {
            {
                let mut log = reader_log.borrow_mut();
                decode(&mut buffer, &mut log.received);
            }
            let _ = more_tx.send(());
            let n = rd.read(&mut chunk).await.unwrap_or(0);
            if n == 0 {
                reader_log.borrow_mut().ended = true;
                let _ = more_tx.send(());
                return;
            }
            buffer.extend_from_slice(&chunk[..n]);
        }
    });
    for action in script {
        let kind = js_str(&action[0]).unwrap();
        let (a, b) = (&action[1], &action[2]);
        match kind {
            "respond" => {
                let status = a.as_u64().unwrap();
                let text = if status == 101 {
                    format!(
                        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\n\r\n",
                        accept_key(&key)
                    )
                } else {
                    format!("HTTP/1.1 {status} Refused\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
                };
                let _ = wr.write_all(text.as_bytes()).await;
            }
            "badAccept" => {
                let _ = wr.write_all(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: AAAAAAAAAAAAAAAAAAAAAAAAAAA=\r\n\r\n").await;
            }
            "delay" => {
                tokio::time::sleep(std::time::Duration::from_millis(a.as_u64().unwrap())).await
            }
            "text" => {
                let _ = wr
                    .write_all(&server_frame(1, js_str(a).unwrap().as_bytes(), true))
                    .await;
            }
            "binary" => {
                let _ = wr
                    .write_all(&server_frame(2, &unhex(js_str(a).unwrap()), true))
                    .await;
            }
            "ping" => {
                let _ = wr
                    .write_all(&server_frame(9, js_str(a).unwrap().as_bytes(), true))
                    .await;
            }
            "pong" => {
                let _ = wr
                    .write_all(&server_frame(10, js_str(a).unwrap().as_bytes(), true))
                    .await;
            }
            "close" => {
                let mut payload = Vec::new();
                if let Some(code) = a.as_u64() {
                    payload.extend_from_slice(&(code as u16).to_be_bytes());
                    payload.extend_from_slice(js_str(b).unwrap().as_bytes());
                }
                let _ = wr.write_all(&server_frame(8, &payload, true)).await;
            }
            "frame" => {
                let _ = wr.write_all(&unhex(js_str(a).unwrap())).await;
            }
            "fragments" => {
                let parts = a.as_array().unwrap();
                for (i, part) in parts.iter().enumerate() {
                    let opcode = if i == 0 { 1 } else { 0 };
                    let frame = server_frame(
                        opcode,
                        js_str(part).unwrap().as_bytes(),
                        i + 1 == parts.len(),
                    );
                    let _ = wr.write_all(&frame).await;
                }
            }
            "expect" => {
                let n = a.as_u64().unwrap() as usize;
                let wait = async {
                    while log.borrow().received.len() < n {
                        if more.recv().await.is_none() {
                            break;
                        }
                    }
                };
                let _ = tokio::time::timeout(std::time::Duration::from_secs(2), wait).await;
            }
            "end" => {
                let _ = wr.shutdown().await;
            }
            "manyFragments" => {
                let n = a.as_u64().unwrap() as usize;
                let mut bytes = server_frame(1, b"a", false);
                for _ in 1..n {
                    bytes.extend_from_slice(&server_frame(0, b"", false));
                }
                let _ = wr.write_all(&bytes).await;
            }
            "expectEnd" => {
                let wait = async {
                    while !log.borrow().ended {
                        if more.recv().await.is_none() {
                            break;
                        }
                    }
                };
                let ms = a.as_u64().unwrap();
                let _ = tokio::time::timeout(std::time::Duration::from_millis(ms), wait).await;
                let ended = log.borrow().ended;
                let marker = if ended { "ended" } else { "open" };
                log.borrow_mut()
                    .received
                    .push(json!([-1, true, false, marker]));
            }
            "destroy" => return,
            other => panic!("unknown server action {other}"),
        }
    }
    // Keep the write half open until the client is done (Node's socket stays open).
    let _ = tokio::time::timeout(std::time::Duration::from_secs(40), async {
        while more.recv().await.is_some() {}
    })
    .await;
}

type Actions = Vec<Value>;

fn act(socket: &RelaySocket, actions: &Actions) {
    for action in actions {
        let _ = match js_str(&action[0]).unwrap() {
            "send" => socket.send(js_str(&action[1]).unwrap().to_owned()),
            "ping" => socket.ping(js_str(&action[1]).unwrap().as_bytes().to_vec()),
            "close" => socket.close(
                action[1].as_u64().map(|c| c as u16),
                js_str(&action[2]).unwrap_or_default(),
            ),
            "terminate" => {
                socket.terminate();
                Ok(())
            }
            other => panic!("unknown client action {other}"),
        };
    }
}

async fn run(scenario: Value) {
    let name = js_str(&scenario["name"]).unwrap().to_owned();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let log = Rc::new(RefCell::new(ServerLog::default()));
    let script = scenario["server"].as_array().unwrap().clone();
    let server_log = log.clone();
    let server = tokio::task::spawn_local(async move {
        let (stream, _) = listener.accept().await.unwrap();
        serve(stream, script, server_log).await;
    });
    let url = url::Url::parse(&format!(
        "ws://127.0.0.1:{port}/__tunnel_gateway__?shareId=s&x=%E2%9C%93"
    ))
    .unwrap();
    let headers: Vec<(String, String)> = scenario
        .get("headers")
        .and_then(Value::as_object)
        .map(|h| {
            h.iter()
                .map(|(k, v)| (k.clone(), js_str(v).unwrap().to_owned()))
                .collect()
        })
        .unwrap_or_default();
    let actions = |key: &str| -> Actions {
        scenario
            .get(key)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let (on_open, on_message, on_unexpected) = (
        actions("onOpen"),
        actions("onMessage"),
        actions("onUnexpected"),
    );
    let holder: Rc<RefCell<Option<Rc<RelaySocket>>>> = Rc::new(RefCell::new(None));
    let events: Rc<RefCell<Vec<Value>>> = Rc::new(RefCell::new(Vec::new()));
    let (closed_tx, mut closed) = mpsc::unbounded_channel::<()>();
    let sink = {
        let (holder, events) = (holder.clone(), events.clone());
        let mut first = true;
        Box::new(move |event: SocketEvent| {
            let socket = holder.borrow().clone();
            let record = match &event {
                SocketEvent::Open => json!(["open"]),
                SocketEvent::Message { data, binary } => json!(["message", hex(data), binary]),
                SocketEvent::Pong(data) => json!(["pong", hex(data)]),
                SocketEvent::Error(message) => json!(["error", message]),
                SocketEvent::UnexpectedResponse(status) => json!(["unexpected-response", status]),
                SocketEvent::Close(code, reason) => {
                    json!(["close", code, String::from_utf8_lossy(reason)])
                }
            };
            events.borrow_mut().push(record);
            let socket = socket.expect("connected");
            match event {
                SocketEvent::Open => act(&socket, &on_open),
                SocketEvent::Message { .. } if first => {
                    first = false;
                    act(&socket, &on_message);
                }
                SocketEvent::UnexpectedResponse(_) => act(&socket, &on_unexpected),
                SocketEvent::Close(..) => {
                    let _ = closed_tx.send(());
                }
                _ => {}
            }
        })
    };
    let client = relay_client().unwrap();
    let socket = Rc::new(RelaySocket::connect(&client, &url, &headers, sink));
    *holder.borrow_mut() = Some(socket.clone());
    if let Some(start) = scenario.get("atStart").and_then(Value::as_array) {
        let delay = start[0].as_u64().unwrap();
        let later: Actions = start[1..].to_vec();
        let socket = socket.clone();
        tokio::task::spawn_local(async move {
            tokio::time::sleep(std::time::Duration::from_millis(delay)).await;
            act(&socket, &later);
        });
    }
    let _ = tokio::time::timeout(std::time::Duration::from_secs(40), closed.recv()).await;
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    assert_eq!(socket.ready_state(), CLOSED, "{name}: readyState");
    server.abort();
    let events = Value::Array(events.borrow().clone());
    assert_eq!(
        events,
        scenario["events"].clone().into_plain_value(),
        "{name}: events"
    );
    let log = log.borrow();
    assert_eq!(
        Value::Array(log.received.clone()),
        scenario["received"].clone().into_plain_value(),
        "{name}: frames the server received"
    );
    for field in ["line", "authorization", "credential", "upgrade", "version"] {
        assert_eq!(
            log.request.get(field).cloned().unwrap_or(Value::Null),
            scenario["request"][field].clone().into_plain_value(),
            "{name}: request {field}"
        );
    }
}

trait Plain {
    fn into_plain_value(self) -> Value;
}

impl Plain for Value {
    fn into_plain_value(self) -> Value {
        js_json::JsJson::from_held(self).into_plain()
    }
}

#[tokio::test]
async fn replays_every_recorded_ws_client_scenario() {
    let recorded = js_json::parse(RECORDED).expect("recorded scenarios");
    let scenarios = recorded.as_array().unwrap().clone();
    assert_eq!(scenarios.len(), 22);
    tokio::task::LocalSet::new()
        .run_until(async move {
            for scenario in scenarios {
                run(scenario).await;
            }
        })
        .await;
}

/// `ws` throws for `send`/`ping` while connecting, and for an invalid close code or an over-long
/// close reason while open (leaving the socket CLOSING with no close frame).
#[tokio::test]
async fn refuses_what_ws_throws_for() {
    tokio::task::LocalSet::new()
        .run_until(async {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let port = listener.local_addr().unwrap().port();
            let url = url::Url::parse(&format!("ws://127.0.0.1:{port}/")).unwrap();
            let client = relay_client().unwrap();
            let opened: Rc<RefCell<Vec<SocketEvent>>> = Rc::new(RefCell::new(Vec::new()));
            let sink = {
                let opened = opened.clone();
                Box::new(move |e: SocketEvent| opened.borrow_mut().push(e))
            };
            let socket = RelaySocket::connect(&client, &url, &[], sink);
            assert_eq!(socket.send("x".into()), Err(NOT_OPEN.to_owned()));
            assert_eq!(socket.ping(Vec::new()), Err(NOT_OPEN.to_owned()));
            // Answer the handshake.
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut head = Vec::new();
            let mut chunk = [0u8; 1024];
            while !head.windows(4).any(|w| w == b"\r\n\r\n") {
                let n = stream.read(&mut chunk).await.unwrap();
                head.extend_from_slice(&chunk[..n]);
            }
            let text = String::from_utf8_lossy(&head).into_owned();
            let key = text
                .split("\r\n")
                .find_map(|l| l.strip_prefix("sec-websocket-key: "))
                .unwrap()
                .to_owned();
            let answer = format!(
                "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\n\r\n",
                accept_key(&key)
            );
            stream.write_all(answer.as_bytes()).await.unwrap();
            for _ in 0..200 {
                if socket.ready_state() == OPEN {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
            assert_eq!(socket.ready_state(), OPEN);
            assert_eq!(
                socket.close(Some(1006), ""),
                Err("TypeError: First argument must be a valid error code number".to_owned())
            );
            assert_eq!(socket.ready_state(), CLOSING);
            // Closing: further closes are quiet, sends are dropped.
            assert_eq!(socket.close(Some(1000), &"r".repeat(124)), Ok(()));
            assert_eq!(socket.send("x".into()), Ok(()));
            socket.terminate();
            for _ in 0..200 {
                if socket.ready_state() == CLOSED {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
            // No close frame was written before the terminate.
            let mut rest = Vec::new();
            let _ = tokio::time::timeout(
                std::time::Duration::from_millis(200),
                stream.read_to_end(&mut rest),
            )
            .await;
            assert!(rest.is_empty(), "{rest:?}");
            let second = RelaySocket::connect(&client, &url, &[], Box::new(|_| {}));
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut head = Vec::new();
            while !head.windows(4).any(|w| w == b"\r\n\r\n") {
                let n = stream.read(&mut chunk).await.unwrap();
                head.extend_from_slice(&chunk[..n]);
            }
            let text = String::from_utf8_lossy(&head).into_owned();
            let key = text
                .split("\r\n")
                .find_map(|l| l.strip_prefix("sec-websocket-key: "))
                .unwrap()
                .to_owned();
            let answer = format!(
                "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\n\r\n",
                accept_key(&key)
            );
            stream.write_all(answer.as_bytes()).await.unwrap();
            for _ in 0..200 {
                if second.ready_state() == OPEN {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
            assert_eq!(
                second.close(Some(1000), &"r".repeat(124)),
                Err("RangeError: The message must not be greater than 123 bytes".to_owned())
            );
            assert_eq!(second.close(Some(1000), &"r".repeat(123)), Ok(()));
            second.terminate();
        })
        .await;
}
