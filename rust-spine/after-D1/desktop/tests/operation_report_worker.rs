//! Windows comparison with operation-report-worker.e2e.ts, using the packaged GUI binary.
#![cfg(windows)]
#[path = "../src/operation_report_job.rs"]
mod operation_report_job;

use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

fn product() -> PathBuf {
    // PC3 may point this comparison at the signed/installed release executable.
    std::env::var_os("DSH_REPORT_PACKAGED_EXE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_ported-desktop")))
}

fn frame(json: &[u8]) -> Vec<u8> {
    let mut bytes = (json.len() as u32).to_le_bytes().to_vec();
    bytes.extend_from_slice(json);
    bytes
}

fn exchange(program: &Path, bytes: &[u8], close_input: bool) -> Output {
    let mut child = Command::new(program)
        .arg("--internal-operation-report-worker")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut pipe = child.stdin.take();
    pipe.as_mut().unwrap().write_all(bytes).unwrap();
    if close_input {
        drop(pipe.take());
    }
    let deadline = Instant::now() + Duration::from_secs(30);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("packaged operation report worker did not exit")
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    child.wait_with_output().unwrap()
}

#[test]
fn packaged_worker_and_job_append_the_complete_original_record() {
    let program = product();
    let root = tempfile::tempdir().unwrap();
    let directory = root.path();
    let record = json!({"runId":"c254ab28-97c9-4382-95e6-2db9c66f98c8","transportDropped":0,
        "operation":{"id":"c254ab28-97c9-4382-95e6-2db9c66f98c9","time":"2026-10-19T00:00:00.000Z",
        "reason":"bundle","phase":"started","target":"real-worker-test","stage":"enable"}});
    fs::write(directory.join("operations.jsonl"), format!("{record}\n")).unwrap();

    for mode in ["job", "packaged"] {
        let path = directory.join(format!("{mode}.log"));
        fs::write(&path, "basic report\n").unwrap();
        if mode == "job" {
            assert_eq!(
                operation_report_job::tests::packaged_job(&program, &path, directory),
                (true, false, false)
            );
        } else {
            let input = serde_json::to_vec(
                &json!({"reportPath":path,"directory":directory,"journal":null,
                "limits":{"bytes":65536,"recordBytes":4096,"records":100,"outputBytes":65536}}),
            )
            .unwrap();
            let reply = exchange(&program, &frame(&input), false);
            assert!(reply.status.success());
            assert_eq!(reply.stdout, [1]);
        }
        let text = fs::read_to_string(path).unwrap();
        assert!(text.starts_with("basic report\n"));
        let summary: Value =
            serde_json::from_str(text.lines().find(|line| line.starts_with('{')).unwrap()).unwrap();
        assert_eq!(summary["records"], json!([record]));
        assert!(text.contains("operation history collection complete"));
    }
}

#[test]
fn malformed_oversized_and_truncated_private_requests_exit_without_an_append_result() {
    let program = product();
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("basic.log");
    fs::write(&path, "basic report\n").unwrap();
    let missing_journal = serde_json::to_vec(&json!({"reportPath":path,"directory":root.path(),
        "limits":{"bytes":65536,"recordBytes":4096,"records":100,"outputBytes":65536}}))
    .unwrap();
    let malformed = frame(&missing_journal);
    for frame in [
        malformed,
        u32::MAX.to_le_bytes().to_vec(),
        vec![2, 0, 0, 0, b'{'],
    ] {
        let reply = exchange(&program, &frame, true);
        assert!(!reply.status.success());
        assert!(reply.stdout.is_empty());
        assert_eq!(fs::read_to_string(&path).unwrap(), "basic report\n");
    }
}

#[test]
fn a_valid_request_can_return_a_single_negative_result_with_successful_exit() {
    let program = product();
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("basic.log");
    fs::write(&path, "basic report\n").unwrap();
    let request = serde_json::to_vec(
        &json!({"reportPath":path,"directory":root.path(),"journal":null,
        "limits":{"bytes":65536,"recordBytes":4096,"records":100,"outputBytes":1}}),
    )
    .unwrap();
    let reply = exchange(&program, &frame(&request), false);
    assert!(reply.status.success());
    assert_eq!(reply.stdout, [0]);
    assert_eq!(fs::read_to_string(&path).unwrap(), "basic report\n");
}

#[test]
fn packaged_worker_projects_journal_properties_in_the_original_validator_order() {
    let root = tempfile::tempdir().unwrap();
    let report = root.path().join("basic.log");
    fs::write(&report, "basic report\n").unwrap();
    let request = serde_json::to_vec(&json!({"reportPath":report,"directory":root.path(),
        "journal":{"disabled":false,"queuedBytes":5,"repairedSegments":4,"failed":2,"dropped":1},
        "limits":{"bytes":65536,"recordBytes":4096,"records":100,"outputBytes":65536}}))
    .unwrap();
    let reply = exchange(&product(), &frame(&request), false);
    assert!(reply.status.success());
    assert_eq!(reply.stdout, [1]);
    let text = fs::read_to_string(report).unwrap();
    assert!(text.contains(r#""journal":{"dropped":1,"failed":2,"repairedSegments":4,"queuedBytes":5,"disabled":false}"#));
}
