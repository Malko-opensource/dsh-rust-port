use ported_runtime::{
    projection_cache::{DomainStorage, ProjectionCache},
    session_files::{Encoding, Header, SessionStore, CURRENT},
    wire::WireText,
};
use serde::Deserialize;
use std::{io, path::PathBuf};

#[derive(Deserialize)]
struct Case {
    medium: String,
    path: PathBuf,
    id: String,
    cwd: String,
    disabled: Vec<String>,
}
fn main() {
    let cases: Vec<Case> = serde_json::from_reader(io::stdin().lock()).unwrap();
    let mut results = Vec::new();
    for case in cases {
        let backend = match case.medium.as_str() {
            "json" => DomainStorage::Json(case.path),
            "sqlite" => DomainStorage::Sqlite(case.path),
            _ => panic!("unknown test medium"),
        };
        let cache = ProjectionCache::configured(backend, |name| {
            !case.disabled.iter().any(|other| other == name)
        });
        let store = SessionStore {
            root: PathBuf::new(),
            encoding: Encoding::Plain,
            cache: Some(cache),
        };
        let header = Header {
            id: WireText(case.id.encode_utf16().collect()),
            cwd: Some(WireText(case.cwd.encode_utf16().collect())),
            created_at: 10,
            version: CURRENT,
            stored_version: CURRENT,
            parent: None,
            agent_preset: None,
            origin: None,
            seeded: false,
            delegation_depth: 0,
        };
        results.push(store.summarize(vec![header]).pop().unwrap().projections);
    }
    serde_json::to_writer(io::stdout().lock(), &results).unwrap();
}
