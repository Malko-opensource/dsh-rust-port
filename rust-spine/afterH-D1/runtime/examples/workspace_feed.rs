//! Windows comparison producer for committed workspace baseline/increment frames.
use ported_runtime::{
    workspace_protocol as api,
    workspaces::{WorkspaceFeed, WorkspaceFile},
};
use serde_json::{json, Value};
use std::{fs, sync::mpsc};
use uuid::Uuid;

fn capture(file: WorkspaceFile, a: &std::path::Path, b: &std::path::Path) -> Value {
    let observed = WorkspaceFeed::observe(file);
    let WorkspaceFile::Observed(feed) = &observed else {
        unreachable!()
    };
    let (tx, rx) = mpsc::channel();
    let baseline = feed
        .follow(Uuid::new_v4(), feed.generation(), move |frame| {
            tx.send(frame.to_owned()).is_ok()
        })
        .unwrap();
    let create = |path| {
        let response: Value = serde_json::from_str(
            &api::create(&observed, &json!({"path":path}).to_string()).unwrap(),
        )
        .unwrap();
        response["workspace"].clone()
    };
    let first = create(a);
    let second = create(b);
    let id = &first["workspaceId"];
    let other = &second["workspaceId"];
    create(b);
    let result = api::rename(
        &observed,
        &json!({"workspaceId":id,"title":"새 이름"}).to_string(),
    )
    .unwrap();
    let renamed = serde_json::from_str::<Value>(&result).unwrap()["workspace"].clone();
    api::order(
        &observed,
        &json!({"workspaceId":id,"beforeWorkspaceId":other}).to_string(),
    )
    .unwrap();
    api::remove(&observed, &json!({"workspaceId":other}).to_string()).unwrap();
    let frames: Vec<Value> = std::iter::once(baseline)
        .chain(rx.try_iter())
        .map(|s| serde_json::from_str(&s).unwrap())
        .collect();
    json!({"first":first,"second":second,"renamed":renamed,"frames":frames})
}
fn main() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("프로젝트 A");
    let b = dir.path().join("프로젝트 B");
    fs::create_dir(&a).unwrap();
    fs::create_dir(&b).unwrap();
    let cases = [
        capture(
            WorkspaceFile::Json(dir.path().join("registry.json")),
            &a,
            &b,
        ),
        capture(
            WorkspaceFile::Sqlite(dir.path().join("registry.sqlite")),
            &a,
            &b,
        ),
    ];
    serde_json::to_writer(std::io::stdout().lock(), &cases).unwrap();
}
