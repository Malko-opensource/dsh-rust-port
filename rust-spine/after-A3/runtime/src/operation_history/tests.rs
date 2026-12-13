use super::*;
use std::{fs, path::Path};

pub(super) const RUN: &str = "c254ab28-97c9-4382-95e6-2db9c66f98c8";
pub(super) const ID: &str = "c254ab28-97c9-4382-95e6-2db9c66f98c9";
pub(super) fn limits() -> HistoryLimits {
    HistoryLimits {
        bytes: 65_536.0,
        record_bytes: 2_048.0,
        records: 100.0,
    }
}
pub(super) fn line(target: &str) -> String {
    format!(
        r#"{{"runId":"{RUN}","transportDropped":0,"operation":{{"id":"{ID}","time":"2026-10-19T00:00:00.000Z","reason":"plugin","phase":"started","target":{},"stage":"enable"}}}}"#,
        serde_json::to_string(target).unwrap()
    ) + "\n"
}
fn report_limits(output_bytes: u64) -> ReportLimits {
    ReportLimits {
        bytes: 65_536.0,
        record_bytes: 4_096.0,
        records: 100.0,
        output_bytes: output_bytes as f64,
    }
}
fn read(directory: &Path, limits: &HistoryLimits) -> History {
    read_operation_history(directory, limits, &|| false).unwrap()
}
fn targets(history: &History) -> Vec<String> {
    history
        .records
        .iter()
        .map(|record| String::from_utf16(&record.operation.target.as_ref().unwrap().0).unwrap())
        .collect()
}
fn collect(
    directory: &Path,
    limits: &ReportLimits,
    journal: Option<&JournalStatus>,
) -> (bool, Vec<u8>) {
    let path = directory.join("report");
    fs::write(&path, b"saved basic report\0\xff").unwrap();
    let basic = fs::read(&path).unwrap();
    let ok = append_operation_report(&path, directory, limits, &|| false, journal);
    let combined = fs::read(path).unwrap();
    assert_eq!(&combined[..basic.len()], basic);
    (ok, combined[basic.len()..].to_vec())
}

#[test]
fn newest_first_complete_records_and_independent_counts() {
    let tmp = tempfile::tempdir().unwrap();
    let newer = line("1") + "{broken}\n\n" + &line("2") + "{\"incomplete\":";
    let older = line("0");
    fs::write(tmp.path().join(contract::SEGMENTS[0]), &newer).unwrap();
    fs::write(tmp.path().join(contract::SEGMENTS[1]), &older).unwrap();
    fs::write(tmp.path().join("other.jsonl"), line("excluded")).unwrap();
    let h = read(tmp.path(), &limits());
    assert_eq!(targets(&h), ["2", "1", "0"]);
    assert_eq!(
        h.facts,
        HistoryFacts {
            bytes_read: (newer.len() + older.len()) as u64,
            files_read: 2,
            truncated: true,
            invalid_records: 1,
            ..Default::default()
        }
    );
    fs::write(
        tmp.path().join(contract::SEGMENTS[0]),
        line("1") + &"x".repeat(4_096) + "\n" + &line("2"),
    )
    .unwrap();
    let h = read(
        tmp.path(),
        &HistoryLimits {
            records: 2.0,
            ..limits()
        },
    );
    assert_eq!(targets(&h), ["2", "1"]);
    assert_eq!(h.facts.invalid_records, 1);
    assert!(h.facts.truncated);
}

#[test]
fn exact_budget_checks_nonempty_predecessor_and_ignores_unrelated_files() {
    let tmp = tempfile::tempdir().unwrap();
    let current = line("1");
    fs::write(tmp.path().join(contract::SEGMENTS[0]), &current).unwrap();
    let spec = HistoryLimits {
        bytes: current.len() as f64,
        records: 1.0,
        ..limits()
    };
    for previous in [None, Some(""), Some("other\n")] {
        if let Some(content) = previous {
            fs::write(tmp.path().join(contract::SEGMENTS[1]), content).unwrap();
        }
        let h = read(tmp.path(), &spec);
        assert_eq!(h.facts.truncated, previous == Some("other\n"));
        assert_eq!(targets(&h), ["1"]);
        assert_eq!(h.facts.files_read, 1);
    }
}

#[test]
fn sparse_two_gib_file_reads_only_the_budgeted_tail() {
    use std::io::{Seek, SeekFrom, Write};
    let tmp = tempfile::tempdir().unwrap();
    let mut file = fs::File::create(tmp.path().join(contract::SEGMENTS[0])).unwrap();
    let tail = "\n".to_owned() + &line("last");
    file.seek(SeekFrom::Start(2 * 1024 * 1024 * 1024 - tail.len() as u64))
        .unwrap();
    file.write_all(tail.as_bytes()).unwrap();
    drop(file);
    let h = read(tmp.path(), &limits());
    assert_eq!(targets(&h), ["last"]);
    assert_eq!(h.facts.bytes_read, 65_536);
    assert_eq!(h.facts.invalid_records, 0);
    assert!(h.facts.truncated);
}

#[test]
fn unreadable_directory_and_missing_segment_preserve_other_records() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir(tmp.path().join(contract::SEGMENTS[0])).unwrap();
    fs::write(tmp.path().join(contract::SEGMENTS[1]), line("older")).unwrap();
    let h = read(tmp.path(), &limits());
    assert_eq!(targets(&h), ["older"]);
    assert_eq!(h.facts.unavailable_files, 1);
    assert!(!h.facts.truncated);
}

#[test]
fn projects_original_diagnostic_order_and_escaped_utf16_with_rounded_numbers() {
    let base=line("x").replace("\"x\"",r#""\ud800""#)
        .replace("\"transportDropped\":0",r#""extra":"hidden","transportDropped":2.0000000000000001"#)
        .replace("\"phase\":\"started\"",r#""application":"restart-required","errorCode":"unsupported-platform","changed":false,"restartReason":"no-hmr","version":"v","enabled":true,"phase":"settled""#);
    let record = parse_plugin_operation_record(base.as_bytes()).unwrap();
    let encoded = serde_json::to_string(&record).unwrap();
    assert!(encoded.starts_with(&format!(r#"{{"runId":"{RUN}","operation":{{"id":"{ID}""#)));
    assert!(encoded.ends_with(r#""target":"\ud800","stage":"enable","enabled":true,"version":"v","phase":"settled","application":"restart-required","changed":false,"errorCode":"unsupported-platform","restartReason":"no-hmr"},"transportDropped":2}"#));
    let started = base
        .replace("\"settled\"", "\"started\"")
        .replace("\"changed\":false", "\"changed\":null");
    let serialized =
        serde_json::to_string(&parse_plugin_operation_record(started.as_bytes()).unwrap()).unwrap();
    assert!(!serialized.contains("changed") && !serialized.contains("application"));
    let utf8 = line("target!").replace("target!", "\u{fffd}").into_bytes();
    let malformed = line("target!").into_bytes();
    let mut malformed = malformed;
    let location = malformed
        .windows(7)
        .position(|bytes| bytes == b"target!")
        .unwrap();
    malformed.splice(location..location + 7, [0xff]);
    assert_eq!(
        parse_plugin_operation_record(&malformed),
        parse_plugin_operation_record(&utf8)
    );
}

#[test]
fn diagnostic_validates_locked_uuid_datetime_enums_and_utf16_caps() {
    let base = line("x");
    for (field, value, ok) in [
        (RUN, "00000000-0000-0000-0000-000000000000", true),
        (RUN, "ffffffff-ffff-ffff-ffff-ffffffffffff", true),
        (RUN, "FFFFFFFF-FFFF-FFFF-FFFF-FFFFFFFFFFFF", false),
        (RUN, "00000000-0000-9000-9000-000000000000", false),
        ("2026-10-19T00:00:00.000Z", "2000-02-29T23:59:59Z", true),
        ("2026-10-19T00:00:00.000Z", "2100-02-29T23:59:59Z", false),
        ("2026-10-19T00:00:00.000Z", "2020-01-01T12:34Z", false),
        (
            "2026-10-19T00:00:00.000Z",
            "2020-01-01T12:34:00+00:00",
            false,
        ),
        (
            "2026-10-19T00:00:00.000Z",
            "2020-01-01T12:34:00.00000000001Z",
            true,
        ),
        ("started", "unknown", true),
        ("started", "settled", false),
        ("started", "future", false),
        ("enable", "invalid", false),
        ("\"x\"", "null", true),
        ("\"x\"", "true", false),
        ("\"transportDropped\":0", "\"transportDropped\":-1", false),
        (
            "\"transportDropped\":0",
            "\"transportDropped\":1e500",
            false,
        ),
        (
            "\"transportDropped\":0",
            "\"transportDropped\":9007199254740992",
            false,
        ),
        ("\"transportDropped\":0", "\"transportDropped\":-0", true),
    ] {
        assert_eq!(
            parse_plugin_operation_record(base.replace(field, value).as_bytes()).is_some(),
            ok,
            "{value}"
        );
    }
    for (n, expected) in [(128, true), (129, false)] {
        assert_eq!(
            parse_plugin_operation_record(line(&"🦀".repeat(n)).as_bytes()).is_some(),
            expected
        );
    }
    for (n, expected) in [(64, true), (65, false)] {
        let version = format!(r#""version":"{}","phase":"started""#, "🦀".repeat(n));
        assert_eq!(
            parse_plugin_operation_record(
                base.replace("\"phase\":\"started\"", &version).as_bytes()
            )
            .is_some(),
            expected
        );
    }
}

#[test]
fn preserved_basic_bytes_and_byte_exact_original_report_snapshot() {
    let tmp = tempfile::tempdir().unwrap();
    let raw = line("test-bundle")
        .replace("\"reason\":\"plugin\"", "\"reason\":\"bundle\"")
        .replace(
            "\"stage\":\"enable\"",
            "\"stage\":\"enable\",\"diagnostic\":\"secret\"",
        );
    fs::write(tmp.path().join(contract::SEGMENTS[0]), raw).unwrap();
    assert_eq!(
        collect(tmp.path(), &report_limits(65_536), None),
        (true, contract::EXPECTED_REPORT.as_bytes().to_vec())
    );
}

#[test]
fn budget_includes_journal_and_omission_count_and_keeps_the_most_recent_multibyte_records() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(
        tmp.path().join(contract::SEGMENTS[0]),
        (0..20)
            .map(|n| line(&format!("测试插件-{n}")))
            .collect::<String>(),
    )
    .unwrap();
    let journal = JournalStatus {
        dropped: 3,
        failed: 5,
        queued_bytes: 20,
        disabled: true,
        repaired_segments: 1,
    };
    let (ok, output) = collect(tmp.path(), &report_limits(1024), Some(&journal));
    assert!(ok && output.len() <= 1024);
    let text = String::from_utf8(output).unwrap();
    let row = text.lines().find(|s| s.starts_with('{')).unwrap();
    assert!(row.starts_with(r#"{"journal":{"dropped":3,"failed":5,"queuedBytes":20,"disabled":true,"repairedSegments":1},"bytesRead":"#));
    let object: serde_json::Value = serde_json::from_str(row).unwrap();
    let kept = object["records"].as_array().unwrap();
    assert!(kept.len() < 20);
    assert_eq!(object["outputRecordsOmitted"], 20 - kept.len());
    assert_eq!(kept[0]["operation"]["target"], "测试插件-19");

    let empty = tempfile::tempdir().unwrap();
    let (_, full) = collect(empty.path(), &report_limits(65_536), None);
    assert_eq!(
        collect(empty.path(), &report_limits(full.len() as u64), None),
        (true, full.clone())
    );
    assert_eq!(
        collect(empty.path(), &report_limits(full.len() as u64 - 1), None),
        (false, vec![])
    );
}

#[test]
fn invalid_budgets_cancel_and_append_errors_are_contained() {
    let tmp = tempfile::tempdir().unwrap();
    let report = tmp.path().join("basic");
    fs::write(&report, b"saved").unwrap();
    let bad = [
        0.0,
        -1.0,
        1.5,
        f64::INFINITY,
        f64::NAN,
        9_007_199_254_740_992.0,
    ];
    for n in bad {
        for read_limits in [
            HistoryLimits {
                bytes: n,
                ..limits()
            },
            HistoryLimits {
                records: n,
                ..limits()
            },
            HistoryLimits {
                record_bytes: n,
                ..limits()
            },
        ] {
            assert_eq!(
                read_operation_history(tmp.path(), &read_limits, &|| panic!(
                    "validation must precede cancellation"
                ))
                .unwrap_err(),
                contract::INVALID_LIMITS
            );
        }
        assert!(!append_operation_report(
            &report,
            tmp.path(),
            &ReportLimits {
                output_bytes: n,
                ..report_limits(512)
            },
            &|| false,
            None
        ));
    }
    assert!(
        read_operation_history(tmp.path(), &limits(), &|| true)
            .unwrap()
            .facts
            .cancelled
    );
    assert!(!append_operation_report(
        &report,
        tmp.path(),
        &report_limits(1024),
        &|| true,
        None
    ));
    assert_eq!(fs::read(&report).unwrap(), b"saved");
    assert!(!append_operation_report(
        tmp.path(),
        tmp.path(),
        &report_limits(1024),
        &|| false,
        None
    ));
}
