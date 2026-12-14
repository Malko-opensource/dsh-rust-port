//! The live supervisor over in-process gateway tasks, against a raw local Relay.

use super::*;
use crate::experimental::liveshare::relay_socket::{accept_key, relay_client};
use crate::experimental::liveshare_protocol::js_json::js_str;
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

async fn accept(listener: &TcpListener) -> (TcpStream, String) {
    let (mut stream, _) = listener.accept().await.unwrap();
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        let n = stream.read(&mut chunk).await.unwrap();
        assert!(n > 0);
        buffer.extend_from_slice(&chunk[..n]);
        if buffer.windows(4).any(|w| w == b"\r\n\r\n") {
            break;
        }
    }
    (stream, String::from_utf8_lossy(&buffer).into_owned())
}

fn key(head: &str) -> String {
    head.split("\r\n")
        .find_map(|l| {
            let (k, v) = l.split_once(':')?;
            k.eq_ignore_ascii_case("sec-websocket-key")
                .then(|| v.trim().to_owned())
        })
        .unwrap()
}

struct Host {
    input: mpsc::UnboundedSender<TunnelHostInput>,
    events: Rc<RefCell<Vec<Value>>>,
    warns: Rc<RefCell<Vec<String>>>,
    done: tokio::task::JoinHandle<()>,
}

fn start() -> Host {
    let (input, receiver) = mpsc::unbounded_channel();
    let events = Rc::new(RefCell::new(Vec::new()));
    let warns = Rc::new(RefCell::new(Vec::new()));
    let (e, w) = (events.clone(), warns.clone());
    let listener: Rc<RefCell<dyn FnMut(JsJson)>> = Rc::new(RefCell::new(move |event: JsJson| {
        e.borrow_mut().push(event.into_plain())
    }));
    let warn: Rc<RefCell<dyn FnMut(String)>> =
        Rc::new(RefCell::new(move |line| w.borrow_mut().push(line)));
    let done = tokio::task::spawn_local(run_tunnel_worker(
        receiver,
        listener,
        warn,
        relay_client().unwrap(),
        Clock::system(),
    ));
    Host {
        input,
        events,
        warns,
        done,
    }
}

impl Host {
    async fn until(&self, count: usize) -> Vec<Value> {
        for _ in 0..500 {
            if self.events.borrow().len() >= count {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        self.events.borrow().clone()
    }
}

fn add(port: u16) -> JsJson {
    JsJson::from_plain(json!({"type": "add-share", "share": {
        "shareId": "share", "sessionId": "session", "sessionTitle": "Session", "accessMode": "open",
        "relay": format!("http://127.0.0.1:{port}"), "gatewayToken": "gateway-token",
        "ownerDisplayName": "Owner", "allowedSubjectIds": []}}))
}

#[tokio::test]
async fn starts_a_worker_lazily_publishes_and_stops_it() {
    tokio::task::LocalSet::new()
        .run_until(async {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let port = listener.local_addr().unwrap().port();
            let host = start();
            host.input.send(TunnelHostInput::Send(add(port))).unwrap();
            let (mut stream, head) = accept(&listener).await;
            let answer = format!(
                "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\n\r\n",
                accept_key(&key(&head))
            );
            stream.write_all(answer.as_bytes()).await.unwrap();
            let events = host.until(2).await;
            assert_eq!(events[0], json!({"type": "ready"}));
            assert_eq!(events[1]["type"], "share-connected");
            assert_eq!(events[1]["shareId"], "share");
            let token = js_str(&events[1]["registrationToken"]).unwrap();
            assert_eq!(token.len(), 36, "a randomUUID registration token");
            let (done, stopped) = oneshot::channel();
            host.input.send(TunnelHostInput::Stop(done)).unwrap();
            tokio::time::timeout(std::time::Duration::from_secs(5), stopped)
                .await
                .expect("stop settles once the worker exits")
                .unwrap();
            host.done.await.unwrap();
            // Stop ends the share without reporting it.
            assert_eq!(host.events.borrow().len(), 2);
            assert!(host.warns.borrow().is_empty());
        })
        .await;
}

#[tokio::test]
async fn reports_a_refused_registration_through_the_supervisor() {
    tokio::task::LocalSet::new()
        .run_until(async {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let port = listener.local_addr().unwrap().port();
            let host = start();
            host.input.send(TunnelHostInput::Send(add(port))).unwrap();
            let (mut stream, _) = accept(&listener).await;
            stream
                .write_all(b"HTTP/1.1 403 Forbidden\r\ncontent-length: 0\r\n\r\n")
                .await
                .unwrap();
            let events = host.until(3).await;
            let kinds: Vec<&str> = events.iter().map(|e| js_str(&e["type"]).unwrap()).collect();
            assert_eq!(kinds, ["ready", "share-error", "share-error"]);
            let refusal = "relay refused registration status=403";
            assert_eq!(events[1]["message"], refusal);
            assert_eq!(events[2]["message"], refusal);
            assert_eq!(events[2]["reconnectStopped"], true);
            drop(host.input);
            tokio::time::timeout(std::time::Duration::from_secs(5), host.done)
                .await
                .expect("a dropped host stops the worker")
                .unwrap();
        })
        .await;
}
