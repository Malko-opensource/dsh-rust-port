//! Desktop-owned, bounded diagnostic collection for the isolated report worker.
mod contract;
mod journal;
mod journal_contract;
mod reader;
mod record;
mod report;

pub use journal::{JournalLimits, OperationJournal};
pub use reader::read_operation_history;
pub use record::{parse_plugin_operation_record, Operation, OperationRecord};
pub use report::{append_operation_report, append_worker_operation_report};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryLimits {
    pub bytes: f64,
    pub record_bytes: f64,
    pub records: f64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportLimits {
    pub bytes: f64,
    pub record_bytes: f64,
    pub records: f64,
    pub output_bytes: f64,
}

fn safe_integer(n: f64) -> bool {
    n.abs() <= 9_007_199_254_740_991.0 && n.fract() == 0.0
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalStatus {
    pub dropped: u64,
    pub failed: u64,
    pub queued_bytes: u64,
    pub disabled: bool,
    pub repaired_segments: u64,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct History {
    pub records: Vec<OperationRecord>,
    #[serde(flatten)]
    pub facts: HistoryFacts,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryFacts {
    pub bytes_read: u64,
    pub files_read: u64,
    pub truncated: bool,
    pub invalid_records: u64,
    pub unavailable_files: u64,
    pub cancelled: bool,
}

#[cfg(test)]
mod tests;
