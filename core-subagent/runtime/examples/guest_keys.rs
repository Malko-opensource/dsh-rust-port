//! Windows differential runner for per-controller key decisions and delivery.
use ported_runtime::{
    guest_keys::{GuestKeyRouter, KeyInput},
    shortcut_config::PhysicalBinding,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashSet;

#[derive(Deserialize)]
struct Binding {
    code: String,
    second: Option<String>,
    modifiers: u8,
}
#[derive(Deserialize)]
struct Input {
    frame: usize,
    revision: String,
    recording: bool,
    code: String,
    mask: u8,
    down: bool,
    repeat: bool,
    dead: bool,
    composing: bool,
    altgr: bool,
    modifier: bool,
}
#[derive(Deserialize)]
struct Case {
    bindings: Vec<Binding>,
    lease: String,
    events: Vec<Option<Input>>,
}
fn main() {
    let case: Case = serde_json::from_reader(std::io::stdin().lock()).unwrap();
    let keys: HashSet<_> = case
        .bindings
        .iter()
        .map(|b| PhysicalBinding::from_input(&b.code, b.second.as_deref(), b.modifiers).unwrap())
        .collect();
    let mut router = GuestKeyRouter::default();
    let mut outputs = Vec::new();
    for event in case.events {
        let Some(e) = event else {
            router.reset();
            continue;
        };
        let input = KeyInput {
            code: &e.code,
            down: e.down,
            repeat: e.repeat,
            modifier: e.modifier,
            modifiers: e.mask,
            dead: e.dead,
            composing: e.composing,
            altgr: e.altgr,
        };
        let action = router.route(&input, e.frame, &e.revision, e.recording, |b| {
            keys.contains(b)
        });
        let packet=action.binding.map(|b|{
            let mut p=json!({"kind":"webview","frameName":case.lease,"revision":e.revision,"code":b.code(),"repeat":e.repeat,
                "control":e.mask&1!=0,"alt":e.mask&2!=0,"shift":e.mask&4!=0,"meta":e.mask&8!=0});
            if let Some(second)=b.second_code(){p["secondCode"]=Value::from(second);}
            p
        });
        outputs.push(json!({"prevented":action.handled,"packet":packet}));
    }
    serde_json::to_writer(std::io::stdout().lock(), &outputs).unwrap();
}
