use ported_runtime::{
    projection_cache::ProjectionRegistry,
    session_files::{filename, project_key, Encoding, SessionStore, CURRENT},
    session_history::Window,
    workspaces::path_units,
};
use serde::{Deserialize, Serialize};
use serde_json::{
    json,
    value::{to_raw_value, RawValue},
};
use std::{collections::HashMap, fs, io};
#[derive(Deserialize)]
struct Case {
    events: Vec<Box<RawValue>>,
    preset: Option<String>,
    disabled: Option<String>,
}
#[derive(Serialize)]
struct Answer {
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<Box<RawValue>>,
}
fn read(case: &Case, encoding: Encoding) -> Answer {
    let dir = tempfile::tempdir().unwrap();
    let cwd = dunce::canonicalize(dir.path()).unwrap();
    let store = SessionStore {
        root: dir.path().join("sessions"),
        encoding,
        cache: None,
    };
    let record = store
        .root
        .join(project_key(&path_units(&cwd).unwrap()).unwrap())
        .join("example");
    fs::create_dir_all(&record).unwrap();
    let mut header = json!({"type":"session","version":CURRENT,"id":"example","cwd":cwd,"createdAt":20,"isSeeded":false,"delegationDepth":0});
    if let Some(preset) = &case.preset {
        header["agentPreset"] = json!(preset);
    }
    let mut bytes = Vec::new();
    for raw in std::iter::once(to_raw_value(&header).unwrap()).chain(case.events.iter().cloned()) {
        let mut line = raw.get().as_bytes().to_vec();
        line.push(b'\n');
        match encoding {
            Encoding::Plain => bytes.extend(line),
            Encoding::Zstd => {
                bytes.extend(ported_runtime::zstd_frames::compress_frame(&line).unwrap())
            }
        }
    }
    fs::write(record.join(filename(CURRENT, encoding).unwrap()), bytes).unwrap();
    let header = store.headers().unwrap().pop().unwrap();
    let snapshot = store.read_history(&header).unwrap();
    let registry = ProjectionRegistry::configured(|owner| case.disabled.as_deref() != Some(owner));
    let window = Window {
        max_messages: Some(1),
        ..Window::default()
    };
    let page = match snapshot.observed_page(&window, &header, Some(&registry)) {
        Ok(page) => page,
        Err(_) => {
            return Answer {
                ok: false,
                value: None,
            }
        }
    };
    let raw = to_raw_value(&page).unwrap();
    let mut data: HashMap<String, Box<RawValue>> = serde_json::from_str(raw.get()).unwrap();
    let older = Window {
        before_seq: Some(0),
        through_seq: Some(case.events.len() as i64 - 1),
        ..Window::default()
    };
    let older = to_raw_value(
        &snapshot
            .observed_page(&older, &header, Some(&registry))
            .unwrap(),
    )
    .unwrap();
    let fields: HashMap<String, Box<RawValue>> = serde_json::from_str(older.get()).unwrap();
    assert!(!fields.contains_key("projections"));
    Answer {
        ok: true,
        value: Some(data.remove("projections").unwrap()),
    }
}
fn main() {
    let cases: Vec<Case> = serde_json::from_reader(io::stdin().lock()).unwrap();
    #[derive(Serialize)]
    struct Results {
        plain: Vec<Answer>,
        zstd: Vec<Answer>,
    }
    let run = |encoding| cases.iter().map(|case| read(case, encoding)).collect();
    serde_json::to_writer(
        io::stdout().lock(),
        &Results {
            plain: run(Encoding::Plain),
            zstd: run(Encoding::Zstd),
        },
    )
    .unwrap();
}
