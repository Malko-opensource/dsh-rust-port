use super::contract::{Update, ADD, BEGIN, DELETE, END, EOF, MOVE, UPDATE};
use super::{line_number, trim, whitespace, wire, PatchHunk, PatchOperation};
use crate::wire::{MaybeMissing, WireText};
use std::fmt;

#[derive(Debug)]
pub struct PatchParseError {
    pub line_number: usize,
    pub reason: WireText,
}

impl PatchParseError {
    pub const NAME: &'static str = "PatchParseError";

    pub fn message(&self) -> WireText {
        let mut message = format!("Invalid patch at line {}: ", self.line_number)
            .encode_utf16()
            .collect::<Vec<_>>();
        message.extend_from_slice(&self.reason.0);
        WireText(message)
    }
}

impl fmt::Display for PatchParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", String::from_utf16_lossy(&self.message().0))
    }
}
impl std::error::Error for PatchParseError {}

fn error(line: usize, message: &str) -> PatchParseError {
    PatchParseError {
        line_number: line,
        reason: WireText(message.encode_utf16().collect()),
    }
}
fn quoted(line: usize, prefix: &str, value: &[u16], suffix: &str) -> PatchParseError {
    let mut e = error(line, prefix);
    e.reason.0.extend_from_slice(value);
    e.reason.0.extend(suffix.encode_utf16());
    e
}
fn ascii(text: &[u16], expected: &str) -> bool {
    text.iter().copied().eq(expected.bytes().map(u16::from))
}

fn strip_ascii_prefix<'a>(text: &'a [u16], prefix: &str) -> Option<&'a [u16]> {
    let head = text.get(..prefix.len())?;
    ascii(head, prefix).then(|| &text[prefix.len()..])
}

struct Line<'a> {
    text: &'a [u16],
    number: usize,
}

fn patch_lines(patch: &[u16]) -> Result<Vec<Line<'_>>, PatchParseError> {
    let offset = patch
        .iter()
        .take_while(|u| whitespace(**u))
        .filter(|u| **u == 10)
        .count();
    let mut lines: Vec<_> = trim(patch, true)
        .split(|u| *u == 10)
        .enumerate()
        .map(|(i, text)| Line {
            text,
            number: offset + i + 1,
        })
        .collect();
    let last = lines.len() - 1;
    for line in &mut lines[..last] {
        line.text = line.text.strip_suffix(&[13]).unwrap_or(line.text);
    }
    if lines.len() >= 4
        && ["<<EOF", "<<'EOF'", "<<\"EOF\""]
            .iter()
            .any(|s| ascii(lines[0].text, s))
        && ascii(
            &lines[last].text[lines[last].text.len().saturating_sub(3)..],
            "EOF",
        )
    {
        lines.pop();
        lines.remove(0);
    }
    let last = lines.len() - 1;
    if trim(lines[0].text, true) != BEGIN {
        return Err(quoted(lines[0].number, "Expected '", BEGIN, "'"));
    }
    if trim(lines[last].text, true) != END {
        return Err(quoted(lines[last].number, "Expected '", END, "'"));
    }
    // The upstream streaming stage strips a second CR before each LF.
    for line in &mut lines[..last] {
        line.text = line.text.strip_suffix(&[13]).unwrap_or(line.text);
    }
    Ok(lines)
}

fn empty(hunk: &PatchHunk) -> bool {
    hunk.f_oldLines.is_empty() && hunk.f_newLines.is_empty()
}
fn empty_error(line: usize) -> PatchParseError {
    error(
        line,
        "Update hunk must contain context, added, or removed lines",
    )
}

fn finish(operation: Option<&PatchOperation>, line: usize) -> Result<(), PatchParseError> {
    if let Some(PatchOperation::V2(update)) = operation {
        match update.f_hunks.last() {
            None => {
                return Err(quoted(
                    update.f_lineNumber.get() as usize,
                    "Update for '",
                    &update.f_path.0,
                    "' requires at least one hunk",
                ))
            }
            Some(hunk) if empty(hunk) => return Err(empty_error(line)),
            _ => {}
        }
    }
    Ok(())
}

fn new_hunk(line: usize) -> PatchHunk {
    PatchHunk {
        f_lineNumber: line_number(line),
        f_context: MaybeMissing::Missing,
        f_oldLines: Vec::new(),
        f_newLines: Vec::new(),
        f_isEndOfFile: false,
    }
}

fn read_update(op: &mut Update, line: &Line<'_>) -> Result<(), PatchParseError> {
    let text = trim(line.text, false);
    let context = strip_ascii_prefix(text, "@@ ");
    let marker = ascii(text, "@@") || context.is_some();
    if op.f_hunks.last().is_some_and(|hunk| hunk.f_isEndOfFile) {
        if text.is_empty() {
            return Ok(());
        }
        if !marker {
            return Err(error(line.number, "Expected '@@' after '*** End of File'"));
        }
    }
    if op.f_hunks.is_empty() && op.f_moveTo.is_missing() {
        if let Some(path) = text.strip_prefix(MOVE) {
            op.f_moveTo = MaybeMissing::Present(wire(path));
            return Ok(());
        }
    }
    if marker {
        if op.f_hunks.last().is_some_and(empty) {
            return Err(empty_error(line.number));
        }
        let mut hunk = new_hunk(line.number);
        if let Some(context) = context {
            hunk.f_context = MaybeMissing::Present(wire(context));
        }
        op.f_hunks.push(hunk);
    } else if text == EOF {
        if let Some(hunk) = op.f_hunks.last_mut() {
            if empty(hunk) {
                return Err(empty_error(line.number));
            }
            hunk.f_isEndOfFile = true;
        }
    } else {
        let prefix = line.text.first().copied();
        if !matches!(prefix, None | Some(32 | 43 | 45)) {
            return Err(error(
                line.number,
                "Expected a context (' '), added ('+'), removed ('-') line, or '@@'",
            ));
        }
        if op.f_hunks.is_empty() {
            op.f_hunks.push(new_hunk(line.number));
        }
        let hunk = op.f_hunks.last_mut().expect("hunk was created");
        let content = line.text.get(1..).unwrap_or_default();
        if prefix != Some(43) {
            hunk.f_oldLines.push(wire(content));
        }
        if prefix != Some(45) {
            hunk.f_newLines.push(wire(content));
        }
    }
    Ok(())
}

pub fn parse_patch(patch: &[u16]) -> Result<Vec<PatchOperation>, PatchParseError> {
    let lines = patch_lines(patch)?;
    let mut operations = Vec::new();
    let mut ended = false;
    for (index, line) in lines.iter().enumerate().skip(1) {
        let last = index + 1 == lines.len();
        let updating = matches!(operations.last(), Some(PatchOperation::V2(_)));
        let header = trim(line.text, !updating || last);
        if ended && !last {
            if !trim(line.text, true).is_empty() {
                return Err(quoted(line.number, "Unexpected content after '", END, "'"));
            }
        } else if header == END {
            finish(operations.last(), line.number)?;
            ended = true;
        } else if let Some(path) = header.strip_prefix(ADD) {
            finish(operations.last(), line.number)?;
            operations.push(PatchOperation::from_add(
                wire(path),
                line_number(line.number),
                wire(&[]),
            ));
        } else if let Some(path) = header.strip_prefix(DELETE) {
            finish(operations.last(), line.number)?;
            operations.push(PatchOperation::from_delete(
                wire(path),
                line_number(line.number),
            ));
        } else if let Some(path) = header.strip_prefix(UPDATE) {
            finish(operations.last(), line.number)?;
            operations.push(PatchOperation::from_update(
                wire(path),
                line_number(line.number),
                MaybeMissing::Missing,
                Vec::new(),
            ));
        } else if operations.is_empty()
            && strip_ascii_prefix(header, "*** Environment ID:").is_some()
        {
            return Err(error(line.number,"Environment ID headers are unsupported; the caller selects the filesystem provider"));
        } else {
            match operations.last_mut() {
                Some(PatchOperation::V0(add)) if line.text.first()==Some(&43) => {
                    add.f_content.0.extend_from_slice(&line.text[1..]);
                    add.f_content.0.push(10);
                }
                Some(PatchOperation::V2(update)) => read_update(update,line)?,
                _ => return Err(error(line.number,"Expected an Add File, Delete File, or Update File header; added content must start with +")),
            }
        }
    }
    Ok(operations)
}
