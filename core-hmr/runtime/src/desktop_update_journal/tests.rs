use super::*;
use crate::desktop_update::Operation;

#[test]
#[cfg_attr(not(windows), ignore = "Windows qualification journal comparison")]
fn append_records_keep_order_and_do_not_persist_raw_diagnostics() {
    let dir = tempfile::tempdir().unwrap();
    let journal = Journal::create(dir.path(), "1.0.0".into()).unwrap();
    journal.action(Action::CheckRequested).unwrap();
    let mut state = UpdateState::startup(false);
    state.phase = Phase::Downloading;
    state.version = Some("1.1.0".into());
    state.percent = Some(48.1);
    journal.state(&state).unwrap();
    state.percent = Some(48.9);
    journal.state(&state).unwrap();
    state.phase = Phase::Error;
    state.failed_operation = Some(Operation::Download);
    state.message = Some("ENOSPC with an ETIMEDOUT marker and a private permit".into());
    journal.state(&state).unwrap();

    let raw = fs::read_to_string(&journal.path).unwrap();
    assert!(!raw.contains("private permit"));
    let records = raw
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(records.len(), 4);
    for (sequence, row) in records.iter().enumerate() {
        assert_eq!(row["sequence"], sequence);
        assert_eq!(row["schemaVersion"], 1);
        assert_eq!(row["version"], "1.0.0");
        assert!(row["time"].as_str().unwrap().ends_with('Z'));
    }
    assert_eq!(records[0]["event"], "started");
    assert_eq!(records[1]["event"], "check-requested");
    assert_eq!(records[2]["percent"], 48);
    assert!(records[3].get("percent").is_none());
    assert_eq!(records[3]["failedOperation"], "download");
    assert_eq!(records[3]["errorCode"], "ETIMEDOUT");
    assert!(Journal::create(Path::new("relative"), "1.0.0".into()).is_err());
}
