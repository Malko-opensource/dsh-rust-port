// Generated from the Desktop history reader, report appender, diagnostic schema and locked Zod regexes.
pub(super) const SEGMENTS: &[&str] = &["operations.jsonl", "operations.previous.jsonl"];
#[cfg(windows)]
pub(super) const TRANSIENT_ERRORS: &[&str] = &["EACCES", "EBUSY", "EPERM"];
pub(super) const RETRY_INITIAL_MS: u64 = 10;
pub(super) const RETRY_MAX_MS: u64 = 40;
pub(super) const RETRY_LIMIT: u64 = 4;
pub(super) const READ_CHUNK: usize = 16384;
pub(super) const INVALID_LIMITS: &str = "Operation history budgets must be positive safe integers";
pub(super) const HEADER: &str = "\n--- recent plugin operations (context, not proof of cause) ---\n";
pub(super) const RECORDS: &str = ",\"records\":[";
pub(super) const FOOTER: &str = "]}\n--- operation history collection complete; consult omission counters above ---\n";
pub(super) const TARGET_UNITS: usize = 256;
pub(super) const VERSION_UNITS: usize = 128;
pub(super) const REASON: &[&str] = &["plugin", "bundle", "install", "remove"];
pub(super) const STAGE: &[&str] = &["install", "enable", "remove"];
pub(super) const APPLICATION: &[&str] = &["applied", "restart-required", "overridden", "failed", "cancelled"];
pub(super) const ERROR_CODE: &[&str] = &["management-required", "unaddressable", "unknown-plugin", "invalid-spec", "already-installed", "ambiguous-install", "not-bundle", "not-removable", "stop-profile", "bundle-in-use", "stale-approval", "incompatible-version", "unsupported-platform", "unexpected-package", "operation-error"];
pub(super) const RESTART_REASON: &[&str] = &["no-hmr", "package-moved", "host-module", "unmanaged-plugin", "module-comparison"];
pub(super) const PHASE: &[&str] = &["started", "unknown", "settled"];
pub(super) const UUID: &str = "^([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[1-8][0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12}|00000000-0000-0000-0000-000000000000|ffffffff-ffff-ffff-ffff-ffffffffffff)$";
pub(super) const DATETIME: &str = "^(?:(?:[0-9][0-9][2468][048]|[0-9][0-9][13579][26]|[0-9][0-9]0[48]|[02468][048]00|[13579][26]00)-02-29|[0-9]{4}-(?:(?:0[13578]|1[02])-(?:0[1-9]|[12][0-9]|3[01])|(?:0[469]|11)-(?:0[1-9]|[12][0-9]|30)|(?:02)-(?:0[1-9]|1[0-9]|2[0-8])))T(?:(?:[01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](?:\\.[0-9]+)?(?:Z))$";
pub(super) fn worker_journal(status: &super::JournalStatus) -> serde_json::Value {
    serde_json::json!({
        "dropped": status.dropped,
        "failed": status.failed,
        "repairedSegments": status.repaired_segments,
        "queuedBytes": status.queued_bytes,
        "disabled": status.disabled,
    })
}
#[cfg(test)]
pub(super) const EXPECTED_REPORT: &str = "\n--- recent plugin operations (context, not proof of cause) ---\n{\"journal\":null,\"bytesRead\":260,\"filesRead\":1,\"truncated\":false,\"invalidRecords\":0,\"unavailableFiles\":0,\"cancelled\":false,\"outputRecordsOmitted\":0,\"records\":[{\"runId\":\"c254ab28-97c9-4382-95e6-2db9c66f98c8\",\"operation\":{\"id\":\"c254ab28-97c9-4382-95e6-2db9c66f98c9\",\"time\":\"2026-10-19T00:00:00.000Z\",\"reason\":\"bundle\",\"target\":\"test-bundle\",\"stage\":\"enable\",\"phase\":\"started\"},\"transportDropped\":0}]}\n--- operation history collection complete; consult omission counters above ---\n";
