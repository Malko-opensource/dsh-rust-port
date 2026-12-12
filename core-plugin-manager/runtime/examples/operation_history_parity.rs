//! Windows differential runner. Each case uses the same read-only segments as the pinned Node collector.
use ported_runtime::operation_history::{
    append_operation_report, append_worker_operation_report, read_operation_history, HistoryLimits,
    JournalStatus, ReportLimits,
};
use serde::{Deserialize, Serialize};
use std::{io, path::PathBuf};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case {
    directory: PathBuf,
    report: PathBuf,
    limits: ReportLimits,
    cancelled: bool,
    worker: bool,
    journal: Option<JournalStatus>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Observation {
    history: Option<String>,
    error: Option<String>,
    appended: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cases: Vec<Case> = serde_json::from_reader(io::stdin().lock())?;
    let mut observations = Vec::new();
    for case in cases {
        let cancelled = || case.cancelled;
        let limits = HistoryLimits {
            bytes: case.limits.bytes,
            records: case.limits.records,
            record_bytes: case.limits.record_bytes,
        };
        let (history, error) = match read_operation_history(&case.directory, &limits, &cancelled) {
            Ok(history) => (Some(serde_json::to_string(&history)?), None),
            Err(message) => (None, Some(message.to_owned())),
        };
        let append = if case.worker {
            append_worker_operation_report
        } else {
            append_operation_report
        };
        let appended = append(
            &case.report,
            &case.directory,
            &case.limits,
            &cancelled,
            case.journal.as_ref(),
        );
        observations.push(Observation {
            history,
            error,
            appended,
        });
    }
    serde_json::to_writer(io::stdout().lock(), &observations)?;
    Ok(())
}
