//! `screen.ts`: the plain-text projection of a terminal emulator buffer for readers that cannot render control
//! sequences.
use super::emulator::BufferView;
use super::graphemes::graphemes;
use super::types::{TerminalScreenPage, TerminalScreenRequest};

/// `Array.prototype.slice` bounds for non-negative arguments (`ToIntegerOrInfinity`, clamped).
fn slice_bound(value: f64, len: usize) -> usize {
    if value.is_nan() || value <= 0.0 {
        0
    } else if value >= len as f64 {
        len
    } else {
        value.trunc() as usize
    }
}

/// `pageLines`: a newest-relative page whose newest bytes fit `maxBytes`; `truncated` reports dropped lines or a
/// line cut inside the selected range.
pub fn page_lines(lines: &[String], request: TerminalScreenRequest) -> TerminalScreenPage {
    let end = (lines.len() as f64 - request.offset).max(0.0);
    let begin = (end - request.count).max(0.0);
    let selected = &lines[slice_bound(begin, lines.len())
        ..slice_bound(end, lines.len()).max(slice_bound(begin, lines.len()))];
    let mut bytes = 0.0;
    let mut first = selected.len();
    while first > 0 {
        let next =
            selected[first - 1].len() as f64 + if first == selected.len() { 0.0 } else { 1.0 };
        if bytes + next > request.max_bytes {
            break;
        }
        bytes += next;
        first -= 1;
    }
    let mut kept: Vec<String> = selected[first..].to_vec();
    let mut truncated = first > 0;
    if kept.is_empty() && !selected.is_empty() {
        kept.push(tail_within(selected.last().unwrap(), request.max_bytes));
        truncated = true;
    }
    TerminalScreenPage {
        text: kept.join("\n"),
        total_lines: lines.len() as f64,
        line_begin: request.offset,
        line_end: request.offset + kept.len() as f64,
        truncated,
    }
}

/// `tailWithin`: the longest grapheme-aligned suffix within `max_bytes` UTF-8 bytes.
pub fn tail_within(text: &str, max_bytes: f64) -> String {
    let parts = graphemes(text);
    let mut bytes = 0.0;
    let mut start = parts.len();
    while start > 0 {
        let size = parts[start - 1].len() as f64;
        if bytes + size > max_bytes {
            break;
        }
        bytes += size;
        start -= 1;
    }
    parts[start..].concat()
}

/// ECMAScript `WhiteSpace` and `LineTerminator` (what `String.prototype.trimEnd` removes).
fn js_space(c: char) -> bool {
    matches!(
        c,
        '\u{9}'
            | '\u{a}'
            | '\u{b}'
            | '\u{c}'
            | '\u{d}'
            | ' '
            | '\u{a0}'
            | '\u{1680}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
            | '\u{feff}'
    ) || ('\u{2000}'..='\u{200a}').contains(&c)
}

/// `lastContentRow`: the cursor row or a later non-blank row; -1 for an empty buffer.
pub fn last_content_row(buffer: &BufferView<'_>) -> i64 {
    let mut row = buffer.length() - 1;
    let cursor = buffer.base_y() + buffer.cursor_y();
    while row > cursor
        && buffer
            .line(row)
            .is_none_or(|line| line.translate_to_string(true, None, None).is_empty())
    {
        row -= 1;
    }
    row
}

/// `cursorLineStart`: the row where the cursor's wrapped line begins.
pub fn cursor_line_start(buffer: &BufferView<'_>) -> i64 {
    let mut row = buffer.base_y() + buffer.cursor_y();
    while row > 0 && buffer.line(row).is_some_and(|line| line.is_wrapped) {
        row -= 1;
    }
    row
}

/// `renderLines`: wrapped rows joined into logical lines, each with its trailing cell padding trimmed; a range that
/// starts inside a wrapped line begins with that row.
pub fn render_lines(buffer: &BufferView<'_>, from: i64, to: i64) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current: Option<String> = None;
    let mut row = from.max(0);
    while row < to.min(buffer.length()) {
        if let Some(line) = buffer.line(row) {
            let text = line.translate_to_string(false, None, None);
            match current.as_mut() {
                Some(joined) if line.is_wrapped => joined.push_str(&text),
                _ => {
                    if let Some(done) = current.take() {
                        lines.push(done.trim_end_matches(js_space).to_string());
                    }
                    current = Some(text);
                }
            }
        }
        row += 1;
    }
    if let Some(done) = current {
        lines.push(done.trim_end_matches(js_space).to_string());
    }
    lines
}
