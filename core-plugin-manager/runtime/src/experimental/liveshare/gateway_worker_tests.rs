//! Replays `tests/rust-port/record-gateway-worker.spec.ts` (Node, the real `runGatewayWorker()`
//! with gateway-worker.spec.ts's `ws` double): every scenario's IPC events, console lines, exits,
//! socket counts and per-socket URL, headers, sent frames, pings, termination and ready state.
//! The scenarios cover every case of gateway-worker.spec.ts plus the replay cases of
//! gateway-access-state-replay.spec.ts.

use super::*;
use crate::experimental::liveshare_protocol::js_string::well_formed;

const RECORDED: &str = include_str!("test_frames/gateway_worker.json");

struct FakeSocket {
    url: String,
    headers: Vec<(String, String)>,
    sent: Vec<String>,
    pings: u32,
    terminated: bool,
    ready_state: u16,
}

#[derive(Default)]
struct FakeIo {
    sockets: Vec<(ConnId, FakeSocket)>,
    defer_close: bool,
    deferred: Vec<ConnId>,
    events: Vec<JsJson>,
    console: Vec<(String, String)>,
    no_ipc: bool,
}

impl FakeIo {
    fn socket(&mut self, conn: ConnId) -> &mut FakeSocket {
        &mut self
            .sockets
            .iter_mut()
            .find(|(c, _)| *c == conn)
            .expect("a dialled socket")
            .1
    }
    fn conn_at(&self, index: i64) -> ConnId {
        let at = if index < 0 {
            self.sockets.len() as i64 + index
        } else {
            index
        };
        self.sockets[at as usize].0
    }
}

impl GatewayIo for FakeIo {
    fn dial(&mut self, conn: ConnId, url: &url::Url, headers: &[(String, String)]) {
        self.sockets.push((
            conn,
            FakeSocket {
                url: url.as_str().to_owned(),
                headers: headers.to_vec(),
                sent: Vec::new(),
                pings: 0,
                terminated: false,
                ready_state: 0,
            },
        ));
    }
    fn ready_state(&self, conn: ConnId) -> u16 {
        self.sockets
            .iter()
            .find(|(c, _)| *c == conn)
            .map_or(3, |(_, s)| s.ready_state)
    }
    fn send(&mut self, conn: ConnId, text: String) {
        self.socket(conn).sent.push(text);
    }
    fn ping(&mut self, conn: ConnId) {
        self.socket(conn).pings += 1;
    }
    fn close(&mut self, conn: ConnId, code: u16, reason: &str) -> Option<CloseEvent> {
        let socket = self.socket(conn);
        if socket.ready_state == 3 {
            return None;
        }
        socket.ready_state = 3;
        Some((code, reason.as_bytes().to_vec()))
    }
    fn terminate(&mut self, conn: ConnId) -> Option<CloseEvent> {
        self.socket(conn).terminated = true;
        if self.defer_close {
            self.socket(conn).ready_state = 2;
            self.deferred.push(conn);
            return None;
        }
        self.close(conn, 1006, "")
    }
    fn notify(&mut self, event: JsJson) {
        if !self.no_ipc {
            self.events.push(event);
        }
    }
    fn log(&mut self, line: String) {
        self.console.push(("log".into(), line));
    }
    fn warn(&mut self, line: String) {
        self.console.push(("warn".into(), line));
    }
}

fn num(v: &Value) -> i64 {
    js_number(v).expect("a number") as i64
}

/// Name request tokens by order of first appearance, as the recorder does.
fn name_tokens(events: &[JsJson]) -> Value {
    let mut names: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for event in events {
        let mut value = event.clone().into_held();
        if let Some(Value::String(token)) = value.get_mut("token") {
            if token != "unknown" {
                let at = names.iter().position(|n| n == token).unwrap_or_else(|| {
                    names.push(token.clone());
                    names.len() - 1
                });
                *token = format!("T{at}");
            }
        }
        out.push(value);
    }
    Value::Array(out)
}

fn run(scenario: &Value) {
    let name = js_str(&scenario["name"]).unwrap();
    let mut io = FakeIo::default();
    let mut now: u64 = 1_700_000_000_000;
    let mut worker = GatewayWorker::start(&mut io, now as f64);
    let mut exits: Vec<i32> = Vec::new();
    let mut counts: Vec<usize> = Vec::new();
    let record = |flow: Result<Flow, Uncaught>, exits: &mut Vec<i32>| match flow {
        Ok(Flow::Exit(code)) => exits.push(code),
        Ok(Flow::Continue) => {}
        Err(e) => panic!("{name}: uncaught {e}"),
    };
    for step in scenario["steps"].as_array().unwrap() {
        let (kind, arg) = step.as_object().unwrap().iter().next().unwrap();
        let at = |i: &Value, io: &FakeIo| io.conn_at(num(i));
        match kind.as_str() {
            "cmd" => {
                let value = JsJson::from_held(deep_clone(arg));
                let flow = worker.command(&mut io, &value);
                record(flow, &mut exits);
            }
            "respond" => {
                let mut value = Map::new();
                value.insert("type".into(), "share-rpc-response".into());
                if let Some(request) = arg.get("request") {
                    let requests: Vec<&JsJson> = io
                        .events
                        .iter()
                        .filter(|e| e.get("type").and_then(js_str) == Some("share-rpc-request"))
                        .collect();
                    let token = requests[num(request) as usize]
                        .get("token")
                        .unwrap()
                        .clone();
                    value.insert("token".into(), token);
                }
                for (k, v) in arg.as_object().unwrap() {
                    if k != "request" {
                        value.insert(k.clone(), deep_clone(v));
                    }
                }
                let flow = worker.command(&mut io, &JsJson::from_held(Value::Object(value)));
                record(flow, &mut exits);
            }
            "disconnect" => {
                let flow = worker.disconnect(&mut io);
                record(flow, &mut exits);
            }
            "noIpc" => io.no_ipc = true,
            "open" => {
                let conn = at(arg, &io);
                io.socket(conn).ready_state = 1;
                worker.on_open(&mut io, conn);
            }
            "frame" => {
                let conn = at(&arg[0], &io);
                let text = js_json::stringify(&JsJson::from_held(deep_clone(&arg[1])));
                let bytes = well_formed(&text);
                worker.on_message(&mut io, conn, bytes.as_bytes()).unwrap();
            }
            "raw" => {
                let conn = at(&arg[0], &io);
                let bytes = well_formed(js_str(&arg[1]).unwrap());
                worker.on_message(&mut io, conn, bytes.as_bytes()).unwrap();
            }
            "close" => {
                let conn = at(&arg[0], &io);
                let reason = js_str(&arg[2]).unwrap().to_owned();
                if let Some((code, reason)) = io.close(conn, num(&arg[1]) as u16, &reason) {
                    worker.on_close(&mut io, conn, code, &reason).unwrap();
                }
            }
            "reportClose" => {
                let conn = at(&arg[0], &io);
                io.socket(conn).ready_state = 3;
                worker.on_close(&mut io, conn, 1006, b"").unwrap();
            }
            "fail" => {
                let conn = at(&arg[0], &io);
                worker
                    .on_error(&mut io, conn, js_str(&arg[1]).unwrap())
                    .unwrap();
            }
            "refuse" => {
                let conn = at(&arg[0], &io);
                let status = num(&arg[1]) as u16;
                worker
                    .on_unexpected_response(&mut io, conn, status)
                    .unwrap();
            }
            "pong" => {
                let conn = at(arg, &io);
                worker.on_pong(conn);
            }
            "setReadyState" => {
                let conn = at(&arg[0], &io);
                io.socket(conn).ready_state = num(&arg[1]) as u16;
            }
            "deferClose" => io.defer_close = arg.as_bool().unwrap(),
            "flush" => {
                for conn in std::mem::take(&mut io.deferred) {
                    if let Some((code, reason)) = io.close(conn, 1006, "") {
                        worker.on_close(&mut io, conn, code, &reason).unwrap();
                    }
                }
            }
            "advance" => {
                now += num(arg) as u64;
                let flow = worker.advance_to(&mut io, now);
                record(flow, &mut exits);
            }
            "count" => counts.push(io.sockets.len()),
            other => panic!("unknown step {other}"),
        }
    }
    let events = name_tokens(&io.events);
    assert!(
        js_json::deep_eq(&events, &scenario["events"]),
        "{name}: events\n port: {}\n node: {}",
        js_json::stringify_held(&events),
        js_json::stringify_held(&scenario["events"])
    );
    let console: Vec<(String, String)> = scenario["console"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            (
                js_str(&l[0]).unwrap().to_owned(),
                // Held text, lone units included, as the Node spy received it.
                js_str(&l[1]).unwrap().to_owned(),
            )
        })
        .collect();
    assert_eq!(io.console, console, "{name}: console");
    let node_exits: Vec<i32> = scenario["exits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| num(e) as i32)
        .collect();
    assert_eq!(exits, node_exits, "{name}: exits");
    let node_counts: Vec<usize> = scenario["counts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| num(e) as usize)
        .collect();
    assert_eq!(counts, node_counts, "{name}: counts");
    let sockets = scenario["sockets"].as_array().unwrap();
    assert_eq!(io.sockets.len(), sockets.len(), "{name}: socket count");
    for (i, ((_, port), node)) in io.sockets.iter().zip(sockets).enumerate() {
        assert_eq!(
            port.url,
            js_str(&node["url"]).unwrap(),
            "{name}: socket {i} url"
        );
        let headers: Vec<(String, String)> = node["headers"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(k, v)| (k.clone(), js_str(v).unwrap().to_owned()))
            .collect();
        assert_eq!(port.headers, headers, "{name}: socket {i} headers");
        let sent: Vec<&str> = node["sent"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| js_str(s).unwrap())
            .collect();
        assert_eq!(port.sent, sent, "{name}: socket {i} sent");
        assert_eq!(
            i64::from(port.pings),
            num(&node["pings"]),
            "{name}: socket {i} pings"
        );
        assert_eq!(
            Some(port.terminated),
            node["terminated"].as_bool(),
            "{name}: socket {i} terminated"
        );
        assert_eq!(
            i64::from(port.ready_state),
            num(&node["readyState"]),
            "{name}: socket {i} readyState"
        );
    }
}

#[test]
fn replays_every_recorded_gateway_worker_scenario() {
    let recorded = js_json::parse(RECORDED).expect("recorded scenarios");
    let scenarios = recorded.as_array().unwrap();
    assert_eq!(scenarios.len(), 33);
    for scenario in scenarios {
        run(scenario);
    }
}

const STALL: &str = include_str!("test_frames/gateway_stall.json");

/// `tests/rust-port/record-gateway-stall.spec.ts` (real Node timers): after the event loop stalls
/// for 80 s with an open socket, the heartbeat runs once at the wake-up and the next one is a full
/// period later, so the socket survives until two later periods pass without a pong. A replay of
/// every missed tick would ping, miss and terminate at the wake-up itself.
#[test]
fn a_stalled_loop_runs_the_heartbeat_once_and_restarts_its_period() {
    let recorded = js_json::parse(STALL).expect("recorded stall");
    let stall = num(&recorded["stallMs"]) as u64;
    let mut io = FakeIo::default();
    let t0: u64 = 1_700_000_000_000;
    let mut worker = GatewayWorker::start(&mut io, t0 as f64);
    let share = json_value(
        r#"{"type":"add-share","registrationToken":"11111111-1111-4111-8111-111111111111","share":{"shareId":"share","sessionId":"session","sessionTitle":"Session","accessMode":"open","relay":"http://relay.invalid","gatewayToken":"gateway-token","ownerDisplayName":"Owner","allowedSubjectIds":[]}}"#,
    );
    worker.command(&mut io, &share).unwrap();
    let conn = io.conn_at(0);
    io.socket(conn).ready_state = 1;
    worker.on_open(&mut io, conn);
    // Snapshots: when the stall ends (before the loop wakes), then 5 s, 30 s and 55 s later.
    let offsets = [None, Some(5_000), Some(30_000), Some(55_000)];
    let snapshots = recorded["snapshots"].as_array().unwrap();
    assert_eq!(snapshots.len(), offsets.len());
    for (offset, node) in offsets.iter().zip(snapshots) {
        if let Some(offset) = offset {
            // The loop wakes when the stall ends; the later snapshots are later wake-ups.
            worker.advance_to(&mut io, t0 + stall).unwrap();
            worker.advance_to(&mut io, t0 + stall + offset).unwrap();
        }
        let label = js_str(&node["label"]).unwrap();
        let socket = io.socket(conn);
        assert_eq!(
            i64::from(socket.pings),
            num(&node["pings"]),
            "{label}: pings"
        );
        assert_eq!(
            Some(socket.terminated),
            node["terminated"].as_bool(),
            "{label}: terminated"
        );
        assert_eq!(
            i64::from(socket.ready_state),
            num(&node["readyState"]),
            "{label}: readyState"
        );
        assert_eq!(
            io.events.len() as i64,
            num(&node["events"]),
            "{label}: events"
        );
    }
    let console: Vec<(String, String)> = recorded["console"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            (
                js_str(&l[0]).unwrap().to_owned(),
                js_str(&l[1]).unwrap().to_owned(),
            )
        })
        // vitest's own worker IPC messages reach the worker's `message` listener as refused
        // owner commands; the replay sends none.
        .filter(|(_, line)| line != "[liveshare] worker refused one owner command")
        .collect();
    assert_eq!(io.console, console, "console");
    let events = name_tokens(&io.events);
    assert!(
        js_json::deep_eq(&events, &recorded["events"]),
        "events\n port: {}\n node: {}",
        js_json::stringify_held(&events),
        js_json::stringify_held(&recorded["events"])
    );
}

fn json_value(text: &str) -> JsJson {
    js_json::parse(text).unwrap()
}
