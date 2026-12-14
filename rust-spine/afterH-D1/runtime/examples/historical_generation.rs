//! Windows differential exercise for the passive historical SessionStore reader.
use base64::{engine::general_purpose::STANDARD, Engine};
use ported_runtime::{
    session_artifacts::session_dir,
    session_files::{filename, Encoding, Header, SessionStore},
    session_history::Window,
    wire::WireText,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{fs, io};

#[derive(Deserialize)]
struct Case {
    encoding: String,
    version: u64,
    bytes: String,
}

fn run(case: Case) -> Value {
    let root = tempfile::tempdir().unwrap();
    let encoding = match case.encoding.as_str() {
        "none" => Encoding::Plain,
        "zstd" => Encoding::Zstd,
        _ => panic!("unknown fixture encoding"),
    };
    let store = SessionStore {
        root: root.path().to_owned(),
        encoding,
        cache: None,
    };
    let header = Header {
        id: WireText::from("fixture"),
        cwd: Some(WireText::from("C:\\fixture")),
        parent: None,
        seeded: false,
        origin: None,
        delegation_depth: 0,
        agent_preset: None,
        version: 4,
        stored_version: case.version,
        created_at: 1,
    };
    let dir = session_dir(
        root.path(),
        Some(&header.cwd.as_ref().unwrap().0),
        &header.id.0,
    )
    .unwrap();
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(filename(case.version, encoding).unwrap());
    let bytes = STANDARD.decode(case.bytes).unwrap();
    fs::write(&path, &bytes).unwrap();
    let output = match store.read_history(&header) {
        Ok(history) => {
            let page = serde_json::to_value(history.page(&Window::default()).unwrap()).unwrap();
            let data: Vec<_> = page["records"]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| &r["event"]["data"])
                .collect();
            json!({"data":data})
        }
        Err(reason) => json!({"error":reason}),
    };
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert_eq!(fs::read_dir(dir).unwrap().count(), 1);
    output
}

fn main() {
    let cases: Vec<Case> = serde_json::from_reader(io::stdin().lock()).unwrap();
    let result: Vec<_> = cases.into_iter().map(run).collect();
    serde_json::to_writer(io::stdout().lock(), &result).unwrap();
}
