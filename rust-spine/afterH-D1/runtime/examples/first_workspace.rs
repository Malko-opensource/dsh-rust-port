//! Windows differential fixture. Input directories belong to the caller's temporary profile.
use ported_runtime::{workspace_protocol as api, workspaces::WorkspaceFile};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{io::stdin, path::PathBuf};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Step {
    op: String,
    path: Option<PathBuf>,
    sessions: Option<Vec<bool>>,
    lookup_error: Option<String>,
    missing_service: Option<bool>,
}
#[derive(Deserialize)]
struct Case {
    steps: Vec<Step>,
}

fn observe(file: WorkspaceFile, case: &Case) -> Vec<Value> {
    let mut last_id = None;
    let mut answers = Vec::new();
    for step in &case.steps {
        let mut checks = 0;
        let mut lookups = 0;
        let result = match step.op.as_str() {
            "prepare" => api::initialize_default(
                &file,
                Ok(step.missing_service != Some(true)),
                || {
                    let found = step
                        .sessions
                        .as_deref()
                        .unwrap_or(&[])
                        .get(checks)
                        .copied()
                        .unwrap_or(false);
                    checks += 1;
                    Ok(found)
                },
                || {
                    lookups += 1;
                    if let Some(error) = &step.lookup_error {
                        return Err(error.clone());
                    }
                    Ok(step.path.clone().expect("lookup directory"))
                },
            ),
            "create" => api::create(&file, &json!({"path":step.path}).to_string()).map(Some),
            "delete" => api::remove(&file, &json!({"workspaceId":last_id}).to_string()).map(Some),
            _ => panic!("Unknown fixture operation"),
        };
        let row = match result {
            Ok(Some(raw)) => {
                let data: Value = serde_json::from_str(&raw).unwrap();
                if let Some(row) = data.get("workspace") {
                    let id = row["workspaceId"].as_str().unwrap().to_owned();
                    let reused = last_id.as_ref() == Some(&id);
                    last_id = Some(id);
                    json!({"title":row["title"],"path":row["path"],"sessionIds":row["sessionIds"],"reused":reused})
                } else {
                    data
                }
            }
            Ok(None) => Value::Null,
            Err(error) => {
                let payload: Value = serde_json::from_str(&error.into_ipc()).unwrap();
                json!({"error":payload["message"]})
            }
        };
        answers.push(json!({"result":row,"checks":checks,"lookups":lookups}));
    }
    answers
}

fn main() {
    let cases: Vec<Case> = serde_json::from_reader(stdin().lock()).unwrap();
    let root = tempfile::tempdir().unwrap();
    let results: Vec<_> = cases
        .iter()
        .enumerate()
        .map(|(i, case)| {
            let json = WorkspaceFile::Json(root.path().join(format!("{i}.json")));
            let sqlite = WorkspaceFile::Sqlite(root.path().join(format!("{i}.sqlite")));
            [observe(json, case), observe(sqlite, case)]
        })
        .collect();
    serde_json::to_writer(std::io::stdout().lock(), &results).unwrap();
}
