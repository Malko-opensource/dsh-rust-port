use super::{
    contract, read_operation_history, safe_integer, History, HistoryFacts, HistoryLimits,
    JournalStatus, ReportLimits,
};
use crate::file_version::close_file;
use serde::Serialize;
use std::{fs::OpenOptions, io::Write, path::Path, thread};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Header<'a, J> {
    journal: Option<&'a J>,
    #[serde(flatten)]
    facts: &'a HistoryFacts,
    output_records_omitted: usize,
}

fn header<J: Serialize>(
    facts: &HistoryFacts,
    omitted: usize,
    journal: Option<&J>,
) -> Option<String> {
    let mut json = serde_json::to_string(&Header {
        journal,
        facts,
        output_records_omitted: omitted,
    })
    .ok()?;
    json.pop(); // JSON.stringify({...}).slice(0, -1)
    Some([contract::HEADER, &json, contract::RECORDS].concat())
}

fn render<J: Serialize>(
    history: &History,
    limit: u64,
    journal: Option<&J>,
    cancelled: &dyn Fn() -> bool,
) -> Option<String> {
    // Reserve the original omission-count width even if including more records will shorten it.
    let total = history.records.len();
    let mut used = (header(&history.facts, total, journal)?.len() + contract::FOOTER.len()) as u64;
    if used > limit {
        return None;
    }
    let mut records = String::new();
    let mut included = 0;
    for record in &history.records {
        thread::yield_now();
        if cancelled() {
            return None;
        }
        let encoded = serde_json::to_string(record).ok()?;
        let n = encoded.len() as u64 + u64::from(included > 0);
        if used + n > limit {
            break;
        }
        if included > 0 {
            records.push(',');
        }
        records.push_str(&encoded);
        included += 1;
        used += n;
    }
    Some(
        [
            &header(&history.facts, total - included, journal)?[..],
            &records,
            contract::FOOTER,
        ]
        .concat(),
    )
}

/// The saved basic report is independent. A cancelled, interrupted or failed append can
/// leave an incomplete suffix, whose missing footer signals that collection did not finish.
pub fn append_operation_report(
    report_path: &Path,
    directory: &Path,
    limits: &ReportLimits,
    cancelled: &dyn Fn() -> bool,
    journal: Option<&JournalStatus>,
) -> bool {
    append(report_path, directory, limits, cancelled, journal)
}

/// The worker parses its request through a Zod object before appending. Its journal
/// fields have the schema's insertion order, which is visible in the report bytes.
pub fn append_worker_operation_report(
    report_path: &Path,
    directory: &Path,
    limits: &ReportLimits,
    cancelled: &dyn Fn() -> bool,
    journal: Option<&JournalStatus>,
) -> bool {
    let projected = journal.map(contract::worker_journal);
    append(
        report_path,
        directory,
        limits,
        cancelled,
        projected.as_ref(),
    )
}

fn append<J: Serialize>(
    report_path: &Path,
    directory: &Path,
    limits: &ReportLimits,
    cancelled: &dyn Fn() -> bool,
    journal: Option<&J>,
) -> bool {
    if !safe_integer(limits.output_bytes) || limits.output_bytes < 1.0 {
        return false;
    }
    let read = HistoryLimits {
        bytes: limits.bytes,
        record_bytes: limits.record_bytes,
        records: limits.records,
    };
    let Ok(history) = read_operation_history(directory, &read, cancelled) else {
        return false;
    };
    if cancelled() {
        return false;
    }
    let Some(section) = render(&history, limits.output_bytes as u64, journal, cancelled) else {
        return false;
    };
    thread::yield_now();
    if cancelled() {
        return false;
    }
    let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(report_path)
    else {
        return false;
    };
    // fs.promises.writeFile (flag 'a') checks the signal between bounded writes. It
    // does not abort an issued OS write or truncate bytes already written.
    let mut bytes = section.as_bytes();
    while !bytes.is_empty() {
        if cancelled() {
            return false;
        }
        match file.write(&bytes[..bytes.len().min(512 * 1024)]) {
            Ok(0) | Err(_) => return false,
            Ok(written) => bytes = &bytes[written..],
        }
    }
    close_file(file).is_ok()
}
