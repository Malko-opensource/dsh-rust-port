use ported_runtime::{
    session_artifacts::session_dir,
    session_files::{filename, Encoding, Header, SessionStore},
    session_headers::{f_assertReleasedV0Keys, f_releasedV0Record, read_header, HeaderRead},
    wire::WireText,
    wire_json::WireJson,
};
use serde::{Deserialize, Serialize};
use std::{fs, io};

#[derive(Deserialize)]
struct Stored {
    id: WireText,
    cwd: WireText,
    version: u64,
    raw: String,
}
#[derive(Deserialize)]
struct Input {
    documents: Vec<String>,
    stored: Vec<Stored>,
    guards: Vec<Guard>,
}

#[derive(Deserialize)]
struct Guard {
    raw: Option<String>,
    label: WireText,
    required: Vec<WireText>,
    optional: Option<Vec<WireText>>,
}

impl Guard {
    fn failure(self) -> Option<(&'static str, WireText)> {
        let value: Option<WireJson> = self.raw.map(|raw| serde_json::from_str(&raw).unwrap());
        fn slices(keys: &[WireText]) -> Vec<&[u16]> { keys.iter().map(|k| k.0.as_slice()).collect() }
        let required = slices(&self.required);
        let optional = self.optional.as_deref().map(slices);
        f_releasedV0Record(value.as_ref().map(WireJson::root), &self.label)
            .and_then(|record| f_assertReleasedV0Keys(record, &required, optional.as_deref(), &self.label))
            .err()
            .map(|error| (error.class, error.message))
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Listed {
    stored_version: u64,
    status: &'static str,
    header: Header,
}

fn list(stored: &[Stored], encoding: Encoding) -> Vec<Listed> {
    let root = tempfile::tempdir().unwrap();
    for sample in stored {
        let path = session_dir(root.path(), Some(&sample.cwd.0), &sample.id.0).unwrap();
        fs::create_dir_all(&path).unwrap();
        let mut line = format!("{}\n", sample.raw).into_bytes();
        if encoding == Encoding::Zstd {
            line = zstd::stream::encode_all(&line[..], 1).unwrap();
        }
        // A header-only listing must still succeed with an unreadable event body.
        line.extend_from_slice(b"invalid event body\n");
        fs::write(path.join(filename(sample.version, encoding).unwrap()), line).unwrap();
    }
    let store = SessionStore {
        root: root.path().to_owned(),
        encoding,
        cache: None,
    };
    let mut rows = Vec::new();
    for header in store.headers().unwrap() {
        let summary = store.summarize(vec![header.clone()]).pop().unwrap();
        rows.push(Listed {
            stored_version: header.stored_version,
            status: summary.format_status,
            header,
        });
    }
    rows.sort_by(|a, b| a.header.id.0.cmp(&b.header.id.0));
    rows
}

fn main() {
    let input: Input = serde_json::from_reader(io::stdin().lock()).unwrap();
    let output: Vec<HeaderRead> = input
        .documents
        .into_iter()
        .map(|text| {
            let raw: WireJson = serde_json::from_str(&text).unwrap();
            read_header(&raw)
        })
        .collect();
    let listed = [
        list(&input.stored, Encoding::Plain),
        list(&input.stored, Encoding::Zstd),
    ];
    let failures: Vec<_> = input.guards.into_iter().map(Guard::failure).collect();
    serde_json::to_writer(io::stdout().lock(), &(output, listed, failures)).unwrap();
}
