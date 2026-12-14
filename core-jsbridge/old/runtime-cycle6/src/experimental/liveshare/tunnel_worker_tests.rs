//! Replays `tests/rust-port/record-tunnel-worker.spec.ts` (the real `TunnelWorker` with the
//! supervisor spec's fake child and fake timers; `randomUUID` counted): every scenario's emitted
//! events, warnings, settled stops, and per child the messages sent and the signals.

use super::*;

const RECORDED: &str = include_str!("test_frames/tunnel_worker.json");

#[derive(Default)]
struct FakeChild {
    sent: Vec<JsJson>,
    kills: Vec<String>,
    connected: bool,
    exit_code: Option<i32>,
}

#[derive(Default)]
struct FakeIo {
    children: Vec<(ChildId, FakeChild)>,
    events: Vec<JsJson>,
    warns: Vec<String>,
    uuids: u64,
}

impl FakeIo {
    fn child(&mut self, id: ChildId) -> &mut FakeChild {
        &mut self.children.iter_mut().find(|(c, _)| *c == id).unwrap().1
    }
    fn get(&self, id: ChildId) -> &FakeChild {
        &self.children.iter().find(|(c, _)| *c == id).unwrap().1
    }
}

impl TunnelChildIo for FakeIo {
    fn spawn(&mut self, child: ChildId) {
        self.children.push((
            child,
            FakeChild {
                connected: true,
                ..FakeChild::default()
            },
        ));
    }
    fn send(&mut self, child: ChildId, command: JsJson) {
        self.child(child).sent.push(command);
    }
    fn connected(&self, child: ChildId) -> bool {
        self.get(child).connected
    }
    fn exited(&self, child: ChildId) -> bool {
        self.get(child).exit_code.is_some()
    }
    fn kill(&mut self, child: ChildId, signal: &str) {
        self.child(child).kills.push(signal.into());
    }
    fn emit(&mut self, event: JsJson) {
        self.events.push(event);
    }
    fn warn(&mut self, line: String) {
        self.warns.push(line);
    }
    fn new_token(&mut self) -> String {
        self.uuids += 1;
        format!("00000000-0000-4000-8000-{:012}", self.uuids)
    }
}

fn num(v: &Value) -> f64 {
    js_number(v).expect("a number")
}

/// `$reg:<child>:<shareId>`: the token of that child's first `add-share` for the share.
fn resolve(io: &FakeIo, value: &Value) -> Value {
    match value {
        Value::String(text) if text.starts_with("$reg:") => {
            let mut parts = text.splitn(3, ':').skip(1);
            let index: usize = parts.next().unwrap().parse().unwrap();
            let share_id = parts.next().unwrap();
            let token = io.children.get(index).and_then(|(_, child)| {
                child.sent.iter().find_map(|c| {
                    let is_add = c.get("type").and_then(js_str) == Some("add-share");
                    let same = c
                        .get("share")
                        .and_then(|s| s.get("shareId"))
                        .and_then(js_str)
                        == Some(share_id);
                    (is_add && same).then(|| c.get("registrationToken").and_then(js_str))?
                })
            });
            Value::String(token.unwrap_or("unregistered").to_owned())
        }
        Value::Array(items) => Value::Array(items.iter().map(|v| resolve(io, v)).collect()),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(k, v)| (k.clone(), resolve(io, v)))
                .collect(),
        ),
        other => deep_clone(other),
    }
}

fn run(scenario: &Value) {
    let name = js_str(&scenario["name"]).unwrap();
    let mut io = FakeIo::default();
    let mut now: u64 = 1_700_000_000_000;
    let mut worker = TunnelWorker::new(now as f64);
    let mut stops = 0;
    for step in scenario["steps"].as_array().unwrap() {
        let (kind, arg) = step.as_object().unwrap().iter().next().unwrap();
        let child_at = |io: &FakeIo, i: &Value| io.children[num(i) as usize].0;
        match kind.as_str() {
            "send" => worker.send(&mut io, &JsJson::from_held(deep_clone(arg))),
            "start" => worker.start(&mut io),
            "spawn" => {
                let child = child_at(&io, arg);
                worker.on_spawn(child);
            }
            "msg" => {
                let child = child_at(&io, &arg[0]);
                let value = JsJson::from_held(resolve(&io, &arg[1]));
                worker.on_message(&mut io, child, &value);
            }
            "exit" => {
                let child = child_at(&io, &arg[0]);
                let code = num(&arg[1]) as i32;
                io.child(child).exit_code = Some(code);
                if worker.on_exit_event(&mut io, child, Some(code), None) == StopProgress::Stopped {
                    stops += 1;
                }
            }
            "exitCodeOnly" => {
                let child = child_at(&io, &arg[0]);
                io.child(child).exit_code = Some(num(&arg[1]) as i32);
            }
            "error" => {
                let child = child_at(&io, &arg[0]);
                worker.on_error(&mut io, child, js_str(&arg[1]).unwrap());
            }
            "connected" => {
                let child = child_at(&io, &arg[0]);
                io.child(child).connected = arg[1].as_bool().unwrap();
            }
            "advance" => {
                now += num(arg) as u64;
                worker.advance_to(&mut io, now);
            }
            "stop" => {
                if worker.stop(&mut io) == StopProgress::Stopped {
                    stops += 1;
                }
            }
            "flush" => {}
            other => panic!("unknown step {other}"),
        }
    }
    let events = Value::Array(io.events.iter().map(|e| e.clone().into_held()).collect());
    assert!(
        js_json::deep_eq(&events, &scenario["events"]),
        "{name}: events\n port: {}\n node: {}",
        js_json::stringify_held(&events),
        js_json::stringify_held(&scenario["events"])
    );
    let warns: Vec<&str> = scenario["warns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| js_str(w).unwrap())
        .collect();
    assert_eq!(io.warns, warns, "{name}: warns");
    assert_eq!(stops as f64, num(&scenario["stops"]), "{name}: stops");
    let children = scenario["children"].as_array().unwrap();
    assert_eq!(io.children.len(), children.len(), "{name}: children");
    for (i, ((_, port), node)) in io.children.iter().zip(children).enumerate() {
        let sent = Value::Array(port.sent.iter().map(|c| c.clone().into_held()).collect());
        assert!(
            js_json::deep_eq(&sent, &node["sent"]),
            "{name}: child {i} sent\n port: {}\n node: {}",
            js_json::stringify_held(&sent),
            js_json::stringify_held(&node["sent"])
        );
        let kills: Vec<&str> = node["kills"]
            .as_array()
            .unwrap()
            .iter()
            .map(|k| js_str(k).unwrap())
            .collect();
        assert_eq!(port.kills, kills, "{name}: child {i} kills");
    }
}

#[test]
fn replays_every_recorded_tunnel_worker_scenario() {
    let recorded = js_json::parse(RECORDED).expect("recorded scenarios");
    let scenarios = recorded.as_array().unwrap();
    assert_eq!(scenarios.len(), 24);
    for scenario in scenarios {
        run(scenario);
    }
}
