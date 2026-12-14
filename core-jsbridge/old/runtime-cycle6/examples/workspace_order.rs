//! Windows comparison runner. Every mutation uses a new isolated profile.
use ported_runtime::{
    session_files::{filename, project_key, segment, Encoding, SessionStore, CURRENT},
    workspace_protocol,
    workspaces::{self, WorkspaceFile},
};
use serde_json::json;
use std::fs;

fn main() {
    let requests: Vec<String> = serde_json::from_reader(std::io::stdin().lock()).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let cwd = dunce::canonicalize(temp.path()).unwrap();
    let dir = workspaces::path_units(&cwd).unwrap();
    let store = SessionStore {
        root: cwd.join("sessions"),
        encoding: Encoding::Plain,
        cache: None,
    };
    for (i, id) in ["a", "b", "c"].iter().enumerate() {
        let session = store
            .root
            .join(project_key(&dir).unwrap())
            .join(segment(&id.encode_utf16().collect::<Vec<_>>()).unwrap());
        fs::create_dir_all(&session).unwrap();
        let header = json!({"type":"session","version":CURRENT,"id":id,"createdAt":i,"cwd":cwd,"isSeeded":false,"delegationDepth":0});
        fs::write(
            session.join(filename(CURRENT, Encoding::Plain).unwrap()),
            format!("{header}\n"),
        )
        .unwrap();
    }
    let initial = json!({"path":cwd,"title":"workspace","sessionIds":["a","orphan","b","c"],"createdAt":"2000-01-01T00:00:00.000Z","updatedAt":"2000-01-01T00:00:00.000Z"});
    let path = cwd.join("workspace.json");
    fs::write(&path,json!({"unit":{"name":"workspace","version":2},"global":{"initialized":true,"workspaceIds":["w"]},"tables":{"workspaces":{"w":initial}}}).to_string()).unwrap();
    let file = WorkspaceFile::Json(path);
    let results: Vec<_> = requests
        .iter()
        .map(
            |request| match workspace_protocol::order_session(&file, &store, request) {
                Ok(result) => json!({"value":result}),
                Err(e) => json!({"error":e.into_ipc()}),
            },
        )
        .collect();
    serde_json::to_writer(
        std::io::stdout().lock(),
        &json!({"initial":initial,"results":results}),
    )
    .unwrap();
}
