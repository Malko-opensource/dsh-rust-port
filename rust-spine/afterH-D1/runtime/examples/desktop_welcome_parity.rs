//! Windows differential driver. Reads only the synthetic profile directories created by the test.
use ported_runtime::{
    desktop_welcome::{self, WelcomeHost, WelcomeMetadata},
    launch_environment::{Layer, Snapshot, Source},
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{cell::RefCell, fs, io, path::PathBuf};

#[derive(Deserialize)]
struct Projection {
    settings: Value,
    providers: Value,
    replies: Vec<Value>,
    account: Option<bool>,
}
struct Answers<'a> {
    fixture: &'a Projection,
    calls: RefCell<Vec<Vec<String>>>,
}
impl WelcomeMetadata for Answers<'_> {
    fn describe(&self, refs: &[String]) -> Result<Value, String> {
        let mut calls = self.calls.borrow_mut();
        let i = calls.len();
        calls.push(refs.to_vec());
        self.fixture
            .replies
            .get(i)
            .cloned()
            .ok_or_else(|| "desktop welcome: Web RPC failed".into())
    }
    fn account_stored(&self) -> Result<bool, String> {
        self.fixture
            .account
            .ok_or_else(|| "desktop welcome: Web RPC failed".into())
    }
}
#[derive(Deserialize)]
struct Native {
    home: PathBuf,
    rows: Vec<Value>,
    environment: Vec<(Source, Vec<(String, String)>)>,
    actions: Vec<Value>,
}
#[derive(Deserialize)]
struct Input {
    projections: Vec<Projection>,
    native: Vec<Native>,
}

fn safe<T: serde::Serialize>(result: Result<T, String>) -> Value {
    match result {
        Ok(v) => json!({"ok":v}),
        Err(e) => json!({"error":e}),
    }
}
fn main() {
    let input: Input = serde_json::from_reader(io::stdin().lock()).unwrap();
    let projections = input
        .projections
        .iter()
        .map(|p| {
            let answers = Answers {
                fixture: p,
                calls: RefCell::default(),
            };
            let result = desktop_welcome::read(&p.settings, &p.providers, &answers);
            let decision = result.as_ref().ok().map(|v| v.needs_welcome());
            json!({"result":safe(result),"decision":decision,"batches":answers.calls.into_inner()})
        })
        .collect::<Vec<_>>();
    let native = input
        .native
        .into_iter()
        .map(|f| {
            let env = Snapshot::from_layers(
                f.environment.into_iter().map(|(source, values)| Layer {
                    source,
                    path: None,
                    values,
                }),
                true,
            );
            let host = match WelcomeHost::mount(&f.rows, &f.home, env) {
                Err(e) => return json!({"error":e}),
                Ok(h) => h,
            };
            let actions = f
                .actions
                .into_iter()
                .map(|op| match op["op"].as_str().unwrap() {
                    "read" => safe(host.read()),
                    "account" => safe(host.account_view()),
                    "policy" => safe(host.analytics_enabled()),
                    "save" => json!({"ok":host.save(op["value"].as_str().unwrap())}),
                    "replace" => {
                        fs::write(
                            f.home.join(".credentials.yaml"),
                            op["text"].as_str().unwrap(),
                        )
                        .unwrap();
                        Value::Null
                    }
                    _ => panic!("unknown fixture operation"),
                })
                .collect::<Vec<_>>();
            json!({"actions":actions})
        })
        .collect::<Vec<_>>();
    println!("{}", json!({"projections":projections,"native":native}));
}
