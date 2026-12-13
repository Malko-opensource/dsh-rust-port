use ported_runtime::{
    session_artifacts::session_dir,
    session_files::{filename, Encoding, Header, SessionStore},
    session_history::Snapshot,
    wire::WireText,
};
use serde_json::json;
use std::fs;

pub fn fixture_header(version: u64) -> Header {
    Header {
        id: WireText::from("v4-admission"),
        cwd: Some(WireText::from("C:\\fixture")),
        parent: None,
        seeded: false,
        origin: None,
        delegation_depth: 0,
        agent_preset: None,
        version,
        stored_version: version,
        created_at: 1,
    }
}

pub fn read_rows(rows: &str, encoding: Encoding) -> Result<Snapshot, String> {
    let root = tempfile::tempdir().unwrap();
    let store = SessionStore {
        root: root.path().to_owned(),
        encoding,
        cache: None,
    };
    let header = fixture_header(4);
    let dir = session_dir(
        root.path(),
        Some(&header.cwd.as_ref().unwrap().0),
        &header.id.0,
    )
    .unwrap();
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(filename(4, encoding).unwrap());
    let mut physical = serde_json::to_value(&header).unwrap();
    physical["type"] = json!("session");
    let text = format!("{physical}\n{rows}\n");
    let bytes = match encoding {
        Encoding::Plain => text.into_bytes(),
        Encoding::Zstd => zstd::stream::encode_all(text.as_bytes(), 1).unwrap(),
    };
    fs::write(&path, &bytes).unwrap();
    let stored = store.read_history(&header);
    assert_eq!(fs::read(&path).unwrap(), bytes);
    stored
}
