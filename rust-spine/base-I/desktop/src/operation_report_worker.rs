//! Private pipe protocol for the same-executable report collector.
use super::contract;
use ported_runtime::operation_history::{
    append_worker_operation_report, JournalStatus, ReportLimits,
};
use ported_runtime::wire::{WireRecord, WireText};
use serde::{Deserialize, Deserializer, Serialize};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

pub(super) const SWITCH: &str = "--internal-operation-report-worker";
pub(super) const CANCEL: u8 = b'C';
// Two maximum-length Win32 paths, even if every UTF-16 code unit needs a six-byte escape.
const MAX_FRAME: usize = 512 * 1024;
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Input {
    report_path: WireText,
    directory: WireText,
    limits: WireRecord<ReportLimits>,
    // A missing journal differs from an explicit null in the source schema.
    #[serde(deserialize_with = "journal")]
    journal: Option<WireRecord<JournalStatus>>,
}

fn journal<'de, D: Deserializer<'de>>(d: D) -> Result<Option<WireRecord<JournalStatus>>, D::Error> {
    // JS accepts numeric integer spellings such as 1.0 as well as 1.
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Status {
        dropped: f64,
        failed: f64,
        repaired_segments: f64,
        queued_bytes: f64,
        disabled: bool,
    }
    let integer = |n: f64| {
        if (0.0..=MAX_SAFE_INTEGER).contains(&n) && n.fract() == 0.0 {
            Ok(n as u64)
        } else {
            Err(serde::de::Error::custom(
                "expected a nonnegative safe integer",
            ))
        }
    };
    Option::<WireRecord<Status>>::deserialize(d)?
        .map(|status| {
            let s = status.0;
            Ok(WireRecord(JournalStatus {
                dropped: integer(s.dropped)?,
                failed: integer(s.failed)?,
                repaired_segments: integer(s.repaired_segments)?,
                queued_bytes: integer(s.queued_bytes)?,
                disabled: s.disabled,
            }))
        })
        .transpose()
}

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "invalid operation report worker input",
    )
}

#[cfg(windows)]
fn native_path(text: WireText) -> io::Result<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    Ok(std::ffi::OsString::from_wide(&text.0).into())
}
#[cfg(not(windows))]
fn native_path(text: WireText) -> io::Result<PathBuf> {
    String::from_utf16(&text.0)
        .map(PathBuf::from)
        .map_err(|_| invalid())
}

pub(super) fn frame(
    report: &Path,
    directory: &Path,
    journal: Option<JournalStatus>,
) -> io::Result<Vec<u8>> {
    let text = |path: &Path| {
        ported_runtime::workspaces::path_units(path)
            .map(WireText)
            .map_err(|_| invalid())
    };
    let input = Input {
        report_path: text(report)?,
        directory: text(directory)?,
        limits: WireRecord(ReportLimits {
            bytes: contract::BYTES,
            records: contract::RECORDS,
            record_bytes: contract::RECORD_BYTES,
            output_bytes: contract::OUTPUT_BYTES,
        }),
        journal: journal.map(WireRecord),
    };
    let body = serde_json::to_vec(&input)?;
    if body.len() > MAX_FRAME {
        return Err(invalid());
    }
    let mut result = Vec::with_capacity(4 + body.len());
    result.extend_from_slice(&(body.len() as u32).to_le_bytes());
    result.extend_from_slice(&body);
    Ok(result)
}

fn read_input(mut stream: impl Read) -> io::Result<Input> {
    let mut prefix = [0; 4];
    stream.read_exact(&mut prefix)?;
    let len = u32::from_le_bytes(prefix) as usize;
    if len > MAX_FRAME {
        return Err(invalid());
    }
    let mut body = vec![0; len];
    stream.read_exact(&mut body)?;
    let input: WireRecord<Input> = serde_json::from_slice(&body)?;
    let l = &input.0.limits.0;
    if ![l.bytes, l.records, l.record_bytes, l.output_bytes]
        .into_iter()
        .all(|n| (1.0..=MAX_SAFE_INTEGER).contains(&n) && n.fract() == 0.0)
    {
        return Err(invalid());
    }
    Ok(input.0)
}

fn monitor(mut input: impl Read, signal: &AtomicBool) {
    let mut byte = [0];
    loop {
        match input.read_exact(&mut byte) {
            Ok(()) if byte[0] != CANCEL => continue,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            _ => break,
        }
    }
    signal.store(true, Ordering::Release);
}

pub(super) fn run() -> io::Result<()> {
    let input = read_input(io::stdin().lock())?;
    let report = native_path(input.report_path)?;
    let directory = native_path(input.directory)?;
    let cancelled = Arc::new(AtomicBool::new(false));
    let signal = Arc::clone(&cancelled);
    // The monitor and collector use separate threads so an in-flight synchronous
    // filesystem operation does not prevent cancellation from being observed.
    thread::Builder::new()
        .name("report-control".into())
        .spawn(move || monitor(io::stdin().lock(), &signal))?;
    let collector = thread::Builder::new()
        .name("report-collector".into())
        .stack_size(contract::STACK_MB * 1024 * 1024)
        .spawn(move || {
            append_worker_operation_report(
                &report,
                &directory,
                &input.limits.0,
                &|| cancelled.load(Ordering::Acquire),
                input.journal.as_ref().map(|j| &j.0),
            )
        })?;
    let appended = collector
        .join()
        .map_err(|_| io::Error::other("operation report collector failed"))?;
    let mut output = io::stdout().lock();
    output.write_all(&[u8::from(appended)])?;
    output.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode(json: &str) -> bool {
        let mut frame = (json.len() as u32).to_le_bytes().to_vec();
        frame.extend_from_slice(json.as_bytes());
        read_input(&frame[..]).is_ok()
    }

    #[test]
    fn schema_requires_objects_safe_integer_limits_and_a_nullable_status() {
        let valid = r#"{"reportPath":"\ud800","directory":"x","limits":{"bytes":1,"records":2,"recordBytes":1,"outputBytes":3},"journal":null}"#;
        assert!(decode(valid));
        for invalid in [
            valid.replace(",\"journal\":null", ""),
            valid.replace("null", "[]"),
            valid.replace("\"bytes\":1", "\"bytes\":0"),
            valid.replace("\"bytes\":1", "\"bytes\":1.5"),
            valid.replace("\"bytes\":1", "\"bytes\":9007199254740992"),
            String::from("[]"),
        ] {
            assert!(!decode(&invalid));
        }
        let status =
            r#"{"dropped":1.0,"failed":0,"repairedSegments":0,"queuedBytes":5,"disabled":false}"#;
        assert!(decode(&valid.replace("null", status)));
        assert!(!decode(
            &valid.replace("null", &status.replace("1.0", "-1"))
        ));
        assert!(read_input(&u32::MAX.to_le_bytes()[..]).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn cancel_received_during_an_open_keeps_the_saved_report() {
        use std::{cell::Cell, os::windows::fs::OpenOptionsExt, sync::mpsc, time::Duration};
        use windows_sys::Win32::Foundation::ERROR_SHARING_VIOLATION;
        let root = tempfile::tempdir().unwrap();
        let directory = root.path();
        let report = directory.join("basic.log");
        let report_path = report.as_path();
        std::fs::write(report_path, "basic report\n").unwrap();
        let history = directory.join("operations.jsonl");
        std::fs::write(&history, "{}\n").unwrap();
        let (rx, mut tx) = io::pipe().unwrap();
        let abort = AtomicBool::new(false);
        let signal = &abort;
        let (opened, hold) = mpsc::channel();
        let (release, resume) = mpsc::channel();
        let wait = Duration::from_secs(10);
        thread::scope(|scope| {
            let monitor = scope.spawn(move || monitor(rx, signal));
            let collector = scope.spawn(move || {
                let paused = Cell::new(false);
                append_worker_operation_report(
                    report_path,
                    directory,
                    &ReportLimits {
                        bytes: contract::BYTES,
                        records: contract::RECORDS,
                        record_bytes: contract::RECORD_BYTES,
                        output_bytes: contract::OUTPUT_BYTES,
                    },
                    &|| {
                        // An exclusive open first fails when the real history reader holds
                        // its read handle. Freeze that exact checkpoint as in the JS open hook.
                        if !paused.get()
                            && std::fs::File::options()
                                .read(true)
                                .share_mode(0)
                                .open(&history)
                                .is_err_and(|e| {
                                    e.raw_os_error() == Some(ERROR_SHARING_VIOLATION as i32)
                                })
                        {
                            paused.set(true);
                            opened.send(()).unwrap();
                            resume.recv_timeout(wait).unwrap();
                        }
                        signal.load(Ordering::Acquire)
                    },
                    None,
                )
            });
            if hold.recv_timeout(wait).is_err() {
                drop(tx);
                panic!("collector never opened the history file")
            }
            tx.write_all(&[b'?', CANCEL]).unwrap();
            monitor.join().unwrap();
            release.send(()).unwrap();
            assert!(!collector.join().unwrap());
        });
        assert_eq!(std::fs::read_to_string(&report).unwrap(), "basic report\n");
    }
}
