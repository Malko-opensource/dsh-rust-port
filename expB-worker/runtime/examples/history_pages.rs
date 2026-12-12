use ported_runtime::{
    session_files::{project_key, Encoding, SessionStore},
    session_history::Window,
    workspaces::path_units,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, value::RawValue, Value};
use std::fs;

#[derive(Deserialize)]
struct Samples {
    rows: Vec<Box<RawValue>>,
    windows: Vec<Box<RawValue>>,
    #[serde(rename = "rangeRows")]
    range_rows: Vec<Vec<String>>,
}
#[derive(Serialize)]
struct Output {
    plain: Vec<Option<Box<RawValue>>>,
    zstd: Vec<Option<Box<RawValue>>>,
    outline: Box<RawValue>,
    #[serde(rename = "zstdOutline")]
    zstd_outline: Box<RawValue>,
    ranges: Vec<Value>,
    #[serde(rename = "zstdRanges")]
    zstd_ranges: Vec<Value>,
    vocabulary: &'static [&'static [u16]],
}

fn pages(input: &Samples, enc: Encoding) -> (Vec<Option<Box<RawValue>>>, Box<RawValue>, Vec<Value>) {
    let temp = tempfile::tempdir().unwrap();
    let cwd = dunce::canonicalize(temp.path()).unwrap();
    let store = SessionStore {
        root: temp.path().join("logs"),
        encoding: enc,
        cache: None,
    };
    let dir = store
        .root
        .join(project_key(&path_units(&cwd).unwrap()).unwrap())
        .join("sample");
    fs::create_dir_all(&dir).unwrap();
    let header = format!(
        "{}\n",
        json!({"type":"session","id":"sample","createdAt":10,"isSeeded":false,
        "delegationDepth":0,"version":4,"cwd":cwd})
    )
    .into_bytes();
    let body = input
        .rows
        .iter()
        .map(|v| format!("{}\n", v.get()))
        .collect::<String>()
        .into_bytes();
    let path = dir.join(ported_runtime::session_files::filename(4, enc).unwrap());
    let write = |body: &[u8]| {
        let mut bytes = Vec::new();
        for data in [header.as_slice(), body] {
            match enc {
                Encoding::Plain => bytes.extend_from_slice(data),
                Encoding::Zstd => bytes.extend(ported_runtime::zstd_frames::compress_frame(data).unwrap()),
            }
        }
        fs::write(&path, bytes).unwrap();
    };
    write(&body);
    let listed = store.headers().unwrap().remove(0);
    let snap = store.read_history(&listed).unwrap();
    let pages = input
        .windows
        .iter()
        .map(|w| {
            let window: Window = serde_json::from_str(w.get()).ok()?;
            serde_json::value::to_raw_value(&snap.page(&window).ok()?).ok()
        })
        .collect();
    let ranges = input.range_rows.iter().map(|rows| {
        let text = rows.join("\n") + "\n";
        write(text.as_bytes());
        match store.read_history(&listed) {
            Ok(s) => {
                let page = serde_json::to_value(s.page(&Window::default()).unwrap()).unwrap();
                let values = page["records"].as_array().unwrap().iter()
                    .find_map(|r| r["event"].get("sourceEventSeqs")).unwrap();
                json!({"values": values})
            }
            Err(reason) => json!({"error": reason}),
        }
    }).collect();
    (pages, serde_json::value::to_raw_value(snap.turn_outline()).unwrap(), ranges)
}
fn main() {
    let input: Samples = serde_json::from_reader(std::io::stdin().lock()).unwrap();
    let (plain, outline, ranges) = pages(&input, Encoding::Plain);
    let (zstd, zstd_outline, zstd_ranges) = pages(&input, Encoding::Zstd);
    let out = Output {
        plain,
        zstd,
        outline,
        zstd_outline,
        ranges,
        zstd_ranges,
        vocabulary: ported_runtime::literal_sets::set_5506a173db27::KNOWN_SESSION_EVENT_TYPES,
    };
    serde_json::to_writer(std::io::stdout().lock(), &out).unwrap()
}
