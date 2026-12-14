use ported_runtime::{
    desktop_profile::DesktopProfile,
    drag_resource::DragHost,
    session_files::{filename, project_key, segment, Encoding, SessionStore, CURRENT},
    workspaces::path_units,
};
use serde::Deserialize;
use std::{fs, io, path::PathBuf, sync::Arc};

#[derive(Deserialize)]
struct Input {
    root: PathBuf,
    work: PathBuf,
    cases: Vec<Case>,
}
#[derive(Deserialize)]
struct Case {
    address: String,
    name: String,
    size: Option<u64>,
    hash: Option<String>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input: Input = serde_json::from_reader(io::stdin().lock())?;
    let root = input.root.join("sessions");
    let session = root
        .join(project_key(&path_units(&input.work)?)?)
        .join(segment(&"stored".encode_utf16().collect::<Vec<_>>())?);
    fs::create_dir_all(&session)?;
    let header = serde_json::json!({"type":"session","id":"stored","version":CURRENT,"cwd":input.work,"createdAt":5,"isSeeded":false,"delegationDepth":0});
    fs::write(
        session.join(filename(CURRENT, Encoding::Plain)?),
        format!("{header}\n"),
    )?;
    let home = input.root.join("home");
    let profile = DesktopProfile::open_for_host(&home)?;
    let store = SessionStore {
        root,
        encoding: Encoding::Plain,
        cache: None,
    };
    let host = profile.file_drag_host(&home, &input.root, Ok(Arc::new(store)))?;
    let mut results = Vec::new();
    for case in input.cases {
        let checked = (|| -> Result<_, String> {
            let reference =
                DragHost::session_request(&case.address.encode_utf16().collect::<Vec<_>>())?;
            let Some(file) = host.authorize_session(reference, &|| Ok(()))? else {
                return Ok(false);
            };
            Ok(file
                .verify(&case.name, case.size, case.hash.as_deref(), &|| Ok(()))?
                .is_some_and(|v| v.still_current()))
        })();
        results.push(match checked {
            Ok(true) => "borrow".into(),
            Ok(false) => "copy".into(),
            Err(msg) => msg,
        });
    }
    serde_json::to_writer(io::stdout().lock(), &results)?;
    Ok(())
}
