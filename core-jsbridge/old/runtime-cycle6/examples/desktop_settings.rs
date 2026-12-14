use ported_runtime::desktop_settings::{
    Channel, PreferencesPatch, SettingsError, SettingsFile, StartupSettings,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{io, path::PathBuf};

#[derive(Deserialize)]
struct Case {
    home: PathBuf,
    op: String,
}
fn result<T: serde::Serialize>(value: Result<T, SettingsError>) -> Value {
    match value {
        Ok(v) => json!({"ok":v}),
        Err(e) => json!({"error":e.problem}),
    }
}
fn run(c: Case) -> Value {
    let file = SettingsFile::new(&c.home);
    let before = result(file.load_channel());
    let mut popup = None;
    let mut state = None;
    let operation = match c.op.as_str() {
        "read" => Value::Null,
        "open" | "open-save" => {
            let startup = StartupSettings::open(&c.home);
            let op = if c.op == "open-save" {
                result(
                    startup
                        .file
                        .save_channel(Channel::parse("nightly").unwrap()),
                )
            } else {
                Value::Null
            };
            popup = Some(startup.allow_test_auth_popup_window);
            state = Some(startup.channel_state());
            op
        }
        "save" => result(file.save_channel(Channel::parse("nightly").unwrap())),
        "parallel" => {
            let (a, b) = std::thread::scope(|scope| {
                let a = scope.spawn(|| {
                    file.save_updates(&PreferencesPatch {
                        allow_popup: Some(true),
                        unlocked: None,
                        channel: None,
                    })
                });
                let b = scope.spawn(|| file.save_channel(Channel::parse("nightly").unwrap()));
                (a.join().unwrap(), b.join().unwrap())
            });
            json!([result(a), result(b)])
        }
        _ => panic!("unknown settings case"),
    };
    json!({"before":before,"after":result(file.load_channel()),"popup":popup,"state":state,"operation":operation})
}
fn main() {
    let cases: Vec<Case> = serde_json::from_reader(io::stdin().lock()).unwrap();
    serde_json::to_writer(
        io::stdout().lock(),
        &cases.into_iter().map(run).collect::<Vec<_>>(),
    )
    .unwrap();
}
