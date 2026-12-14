//! Compare public workspace discovery calls on the same Windows directory as the Node oracle.
use ported_runtime::{
    desktop_profile::DesktopProfile,
    session_artifacts::session_dir,
    session_files::{filename, Encoding, SessionStore, CURRENT},
    wire::WireText,
    workspace_files::{SearchLimits, SearchRequest},
    workspaces::path_units,
};
use serde::Deserialize;
use serde_json::{json, to_value};
use std::{fs, io, path::PathBuf, sync::Arc};

#[derive(Deserialize)]
struct Input {
    workspace: PathBuf,
    executable: PathBuf,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Case {
    List {
        path: WireText,
        #[serde(rename = "maxEntries")]
        max_entries: f64,
    },
    Search {
        request: SearchRequest,
        limits: SearchLimits,
        #[serde(default, rename = "useProfile")]
        use_profile: bool,
    },
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input: Input = serde_json::from_reader(io::stdin().lock())?;
    let state = tempfile::tempdir()?;
    let session: WireText = "browser-parity".into();
    let sessions = state.path().join("sessions");
    let dir = session_dir(&sessions, Some(&path_units(&input.workspace)?), &session.0)?;
    fs::create_dir_all(&dir)?;
    let header = json!({
        "type":"session", "id":session, "version":CURRENT, "cwd":input.workspace,
        "createdAt":0, "isSeeded":false, "delegationDepth":0
    });
    fs::write(
        dir.join(filename(CURRENT, Encoding::Plain)?),
        format!("{header}\n"),
    )?;
    let store = SessionStore {
        root: sessions,
        encoding: Encoding::Plain,
        cache: None,
    };
    let home = state.path().join("home");
    let profile = DesktopProfile::open_for_host(&home)?;
    let host = profile.file_drag_host(&home, state.path(), Ok(Arc::new(store)))?;
    let resources = state.path().join("bundle");
    let search_bin = resources.join("ripgrep/bin");
    fs::create_dir_all(&search_bin)?;
    let executable = search_bin.join("rg.exe");
    fs::copy(&input.executable, &executable)?;
    let files = profile.document_files(host, &resources)?;
    let scope = files.scope_of(&session)?.ok_or("missing stored session")?;
    let mut results = Vec::new();
    for case in input.cases {
        let value = match case {
            Case::List { path, max_entries } => {
                let files = files.as_ref().clone().with_max_entries(max_entries)?;
                let listing = files
                    .list_directory(&scope, &path, &|| false)
                    .map_err(|e| format!("list {path:?}: {e:?}"))?;
                to_value(listing)?
            }
            Case::Search {
                request,
                limits,
                use_profile,
            } => {
                let mut files = files.as_ref().clone();
                if !use_profile {
                    files = files.with_search(limits, Some(executable.clone()))?;
                }
                let result = files
                    .search(&scope, &request, &|| false)
                    .map_err(|e| format!("search: {e:?}"))?;
                to_value(result)?
            }
        };
        results.push(value);
    }
    serde_json::to_writer(io::stdout().lock(), &results)?;
    Ok(())
}
