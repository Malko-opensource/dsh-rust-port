//! Replays `screen_corpus.json`: @xterm/headless 6.0.0 + @xterm/addon-serialize 0.14.0 under Node 24.22.3, driven
//! the way terminal.ts drives them (expC-term/record/screen.mjs). Every step compares the whole active buffer
//! (`translateToString(false)`, `translateToString(true)`, `isWrapped` per row), the cursor, `baseY`, `viewportY`,
//! the buffer type, the marker lines and `serialize()`.
use serde_json::{json, Value};

use super::Terminal;

fn snapshot(terminal: &Terminal, markers: &[Option<u64>]) -> Value {
    let buffer = terminal.active();
    let rows: Vec<Value> = (0..buffer.length())
        .map(|i| {
            let line = buffer.line(i).expect("dense buffer");
            json!([
                line.translate_to_string(false, None, None),
                line.translate_to_string(true, None, None),
                line.is_wrapped
            ])
        })
        .collect();
    let markers: Vec<Value> = markers
        .iter()
        .map(|marker| match marker {
            Some(id) => {
                let (line, disposed) = terminal.marker(*id);
                json!([line, disposed])
            }
            None => json!([-1, true]),
        })
        .collect();
    json!({
        "type": buffer.kind(),
        "length": buffer.length(),
        "baseY": buffer.base_y(),
        "viewportY": buffer.viewport_y(),
        "cursorX": buffer.cursor_x(),
        "cursorY": buffer.cursor_y(),
        "rows": rows,
        "markers": markers,
        "serialized": terminal.serialize(),
    })
}

fn run(case: &Value) -> Vec<Value> {
    let int = |value: &Value| value.as_i64().expect("integer");
    let scrollback = case
        .get("scrollback")
        .and_then(Value::as_i64)
        .unwrap_or(1000);
    let mut terminal = Terminal::new(int(&case["cols"]), int(&case["rows"]), scrollback);
    let mut markers: Vec<Option<u64>> = Vec::new();
    let mut steps = Vec::new();
    for op in case["ops"].as_array().expect("ops") {
        if let Some(text) = op.get("write").and_then(Value::as_str) {
            terminal.write(text);
        } else if let Some(units) = op.get("write16").and_then(Value::as_array) {
            let units: Vec<u16> = units.iter().map(|unit| int(unit) as u16).collect();
            terminal.write_utf16(&units);
        } else if let Some(size) = op.get("resize").and_then(Value::as_array) {
            terminal.resize(int(&size[0]), int(&size[1]));
        } else if let Some(offset) = op.get("mark").and_then(Value::as_i64) {
            markers.push(terminal.register_marker(offset));
        } else if let Some(index) = op.get("disposeMarker").and_then(Value::as_u64) {
            if let Some(Some(id)) = markers.get(index as usize) {
                terminal.dispose_marker(*id);
            }
        }
        if op.get("snap").and_then(Value::as_bool) == Some(true) {
            steps.push(snapshot(&terminal, &markers));
        }
    }
    steps.push(snapshot(&terminal, &markers));
    steps
}

fn first_difference(expected: &Value, actual: &Value) -> Option<String> {
    for key in [
        "type",
        "length",
        "baseY",
        "viewportY",
        "cursorX",
        "cursorY",
        "markers",
        "serialized",
    ] {
        if expected[key] != actual[key] {
            return Some(format!(
                "{key}: expected {} got {}",
                expected[key], actual[key]
            ));
        }
    }
    let expected_rows = expected["rows"].as_array().cloned().unwrap_or_default();
    let actual_rows = actual["rows"].as_array().cloned().unwrap_or_default();
    for (i, (want, got)) in expected_rows.iter().zip(actual_rows.iter()).enumerate() {
        if want != got {
            return Some(format!("row {i}: expected {want} got {got}"));
        }
    }
    None
}

#[test]
fn screen_corpus_replays_exactly() {
    let corpus: Value = serde_json::from_str(include_str!("screen_corpus.json")).expect("corpus");
    let cases = corpus["cases"].as_array().expect("cases");
    assert_eq!(cases.len(), 76);
    let mut failures = Vec::new();
    let mut snapshots = 0;
    for case in cases {
        let name = case["name"].as_str().unwrap_or("?");
        let expected = case["steps"].as_array().expect("steps");
        let actual = run(case);
        assert_eq!(expected.len(), actual.len(), "{name}: step count");
        for (step, (want, got)) in expected.iter().zip(actual.iter()).enumerate() {
            snapshots += 1;
            if let Some(difference) = first_difference(want, got) {
                failures.push(format!("{name} step {step}: {difference}"));
                break;
            }
        }
    }
    assert_eq!(snapshots, 85);
    assert!(
        failures.is_empty(),
        "{} of {} cases differ:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}

#[test]
fn a_marker_follows_its_line_until_trimmed() {
    let mut terminal = Terminal::new(10, 3, 2);
    terminal.write("a\r\n");
    let marker = terminal.register_marker(0).expect("normal buffer");
    assert_eq!(terminal.marker(marker), (1, false));
    terminal.write("b\r\nc\r\n");
    assert_eq!(terminal.marker(marker), (1, false));
    terminal.write("d\r\ne\r\nf\r\n");
    assert_eq!(terminal.marker(marker), (-1, true));
    let kept = terminal.register_marker(0).expect("normal buffer");
    terminal.dispose_marker(kept);
    assert_eq!(terminal.marker(kept), (-1, true));
    terminal.write("\u{1b}[?1049h");
    assert_eq!(terminal.register_marker(0), None);
}

/// Host replies replayed against @xterm/headless 6 (record/replies.mjs, Node 24.22.3).
#[test]
fn host_replies_match_the_original() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("replies_corpus.json")).unwrap();
    for case in corpus["cases"].as_array().unwrap() {
        let mut terminal = super::Terminal::new(10, 4, 0);
        terminal.enable_replies();
        let writes: Vec<String> = match &case["write"] {
            serde_json::Value::String(text) => vec![text.clone()],
            other => other.as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_string()).collect(),
        };
        let mut replies = Vec::new();
        for write in &writes {
            terminal.write(write);
            replies.extend(terminal.take_replies());
        }
        let want: Vec<String> = case["replies"].as_array().unwrap().iter().map(|r| r.as_str().unwrap().to_string()).collect();
        assert_eq!(replies, want, "{:?}", case["write"]);
    }
    let mut silent = super::Terminal::new(10, 4, 0);
    silent.write("\x1b[6n");
    assert!(silent.take_replies().is_empty(), "replies stay off unless enabled");
}
