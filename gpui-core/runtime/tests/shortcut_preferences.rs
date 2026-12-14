use ported_runtime::shortcut_preferences::Preferences;
use serde_json::{json, Value};
use std::{collections::HashMap, fs, path::Path, process::Command};

#[test]
fn device_transactions_match_the_pinned_coordinator() {
    if !cfg!(windows) {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let output = Command::new("node")
        .arg("tools/reference-shortcuts.mjs")
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let trace: Value = serde_json::from_slice(&output.stdout).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("keybindings.json");
    let mut store = Preferences::new(dir.path(), "windows").unwrap();
    let mut old = String::new();
    let mut revisions = HashMap::new();
    let mut unavailable = false;
    for (i, op) in trace["operations"].as_array().unwrap().iter().enumerate() {
        let mut events = vec![];
        let mut value = Value::Null;
        match op[0].as_str().unwrap() {
            "get" => {
                value = store
                    .get(&op[1], |s| events.push(s.sequence))
                    .map(|s| json!(s))
                    .unwrap_or_else(|e| json!({"error":e}));
                if old.is_empty() && value["revision"].is_string() {
                    old = store.snapshot().revision.clone();
                }
            }
            "edit" => {
                let revision = if op[1] == "old" {
                    old.clone()
                } else {
                    store.snapshot().revision.clone()
                };
                value = store
                    .edit(&op[2], &revision, |s| events.push(s.sequence))
                    .unwrap_or_else(|e| json!({"error":e}));
            }
            "read-file" => {
                if file.is_dir() {
                    fs::remove_dir(&file).unwrap();
                } else if file.exists() {
                    fs::remove_file(&file).unwrap();
                }
                if let Some(raw) = op[1].as_str() {
                    fs::write(&file, raw).unwrap();
                }
                unavailable = false;
            }
            "read-error" | "write-error" => {
                if file.is_file() {
                    fs::remove_file(&file).unwrap();
                }
                if !file.is_dir() {
                    fs::create_dir(&file).unwrap();
                }
                unavailable = true;
            }
            "detach" => store.detach(),
            other => panic!("Unexpected operation {other}"),
        }
        let snapshot = if value.get("snapshot").is_some() {
            &mut value["snapshot"]
        } else {
            &mut value
        };
        if let Some(obj) = snapshot.as_object_mut() {
            if let Some(revision) = obj.remove("revision") {
                let sequence = obj["sequence"].as_u64().unwrap();
                assert_eq!(
                    *revisions
                        .entry(revision.as_str().unwrap().to_owned())
                        .or_insert(sequence),
                    sequence
                );
            }
        }
        let raw = if unavailable || !file.exists() {
            None
        } else {
            Some(fs::read_to_string(&file).unwrap())
        };
        assert_eq!(
            json!({"result":value,"events":events,"raw":raw}),
            trace["expected"][i],
            "operation {i}: {op}"
        );
    }
}
