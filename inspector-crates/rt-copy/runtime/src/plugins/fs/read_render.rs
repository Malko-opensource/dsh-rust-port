//! `read-render.ts` of dsh-tool-fs: the bounded line window over decoded text
//! chunks and the model-facing envelope. Lengths and truncation count UTF-16
//! code units like the original; a surrogate pair split by the truncation
//! point becomes U+FFFD when the line leaves as a Rust string (known
//! difference: JavaScript keeps the lone surrogate).
use super::service::{FsError, FsErrorCode};

pub const READ_MAX_LINE_LENGTH: f64 = 2000.0;
pub const READ_MAX_BYTES: f64 = 51200.0;

/// `ReadWindow`.
#[derive(Clone, Copy, Debug)]
pub struct ReadWindow {
    pub offset: f64,
    pub limit: f64,
    pub max_line_length: f64,
    pub max_bytes: f64,
}

/// `FileTextLine`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileTextLine {
    pub number: u64,
    pub text: String,
}

/// `WindowResult`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowResult {
    pub lines: Vec<FileTextLine>,
    pub total_lines: u64,
    pub truncated_by_bytes: bool,
}

struct Accumulator<'a> {
    request: &'a ReadWindow,
    lines: Vec<FileTextLine>,
    total: u64,
    output_bytes: f64,
    truncated: bool,
}

impl Accumulator<'_> {
    fn wants_next(&self) -> bool {
        !self.truncated
            && (self.total + 1) as f64 >= self.request.offset
            && (self.lines.len() as f64) < self.request.limit
    }

    fn consume(&mut self, raw: &[u16]) {
        let wanted = self.wants_next();
        self.total += 1;
        if !wanted {
            return;
        }
        let max = self.request.max_line_length;
        let text: Vec<u16> = if raw.len() as f64 > max {
            let mut out = raw[..max as usize].to_vec();
            out.extend(format!("... (line truncated to {} chars)", max as u64).encode_utf16());
            out
        } else {
            raw.to_vec()
        };
        let text = String::from_utf16_lossy(&text);
        // Buffer.byteLength encodes a lone surrogate as 3 bytes, like U+FFFD.
        let bytes = text.len() as f64 + if self.lines.is_empty() { 0.0 } else { 1.0 };
        if self.output_bytes + bytes > self.request.max_bytes {
            self.truncated = true;
            return;
        }
        self.output_bytes += bytes;
        self.lines.push(FileTextLine {
            number: self.total,
            text,
        });
    }
}

/// `buildWindow(chunks, request, displayPath)`.
pub fn build_window<I>(chunks: I, request: &ReadWindow, display_path: &str) -> Result<WindowResult, FsError>
where
    I: IntoIterator<Item = Result<String, FsError>>,
{
    let mut acc = Accumulator {
        request,
        lines: Vec::new(),
        total: 0,
        output_bytes: 0.0,
        truncated: false,
    };
    let cap = request.max_line_length as usize + 2;
    let mut buffer: Vec<u16> = Vec::new();
    let mut has_text = false;
    for chunk in chunks {
        let chunk: Vec<u16> = chunk?.encode_utf16().collect();
        let mut start = 0usize;
        let append = |acc: &Accumulator<'_>, buffer: &mut Vec<u16>, start: usize, end: usize| {
            let stop = end.min(start + cap.saturating_sub(buffer.len()));
            if stop <= start || !acc.wants_next() {
                return;
            }
            buffer.extend_from_slice(&chunk[start..stop]);
        };
        while let Some(found) = chunk[start..].iter().position(|&u| u == 10) {
            let newline = start + found;
            append(&acc, &mut buffer, start, newline);
            if buffer.last() == Some(&13) {
                buffer.pop();
            }
            acc.consume(&buffer);
            buffer.clear();
            has_text = false;
            start = newline + 1;
        }
        append(&acc, &mut buffer, start, chunk.len());
        if start < chunk.len() {
            has_text = true;
        }
    }
    if has_text {
        if buffer.last() == Some(&13) {
            buffer.pop();
        }
        acc.consume(&buffer);
    }
    let offset = request.offset;
    if !acc.truncated && offset > acc.total as f64 && !(acc.total == 0 && offset == 1.0) {
        return Err(FsError::new(
            format!(
                "offset {} is out of range for \"{display_path}\" ({} lines)",
                offset as u64, acc.total
            ),
            FsErrorCode::NotFound,
        ));
    }
    Ok(WindowResult {
        lines: acc.lines,
        total_lines: acc.total,
        truncated_by_bytes: acc.truncated,
    })
}

/// `formatReadOutput(displayPath, outcome)`.
pub fn format_read_output(display_path: &str, offset: u64, lines: &[FileTextLine], total: u64, truncated_by_bytes: bool) -> String {
    let end = lines.last().map_or(offset.saturating_sub(1), |line| line.number);
    let footer = if truncated_by_bytes {
        format!("(Output capped. Showing lines {offset}-{end}. Use offset={} to continue.)", end + 1)
    } else if end < total {
        format!("(Showing lines {offset}-{end} of {total}. Use offset={} to continue.)", end + 1)
    } else {
        format!("(End of file - total {total} lines)")
    };
    let body = if lines.is_empty() {
        footer
    } else {
        let numbered: Vec<String> = lines.iter().map(|line| format!("{}: {}", line.number, line.text)).collect();
        format!("{}\n\n{footer}", numbered.join("\n"))
    };
    format!("<path>{display_path}</path>\n<type>file</type>\n<content>\n{body}\n</content>")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(text: &[&str], offset: f64, limit: f64, max_line: f64, max_bytes: f64) -> Result<WindowResult, FsError> {
        build_window(
            text.iter().map(|chunk| Ok((*chunk).to_owned())),
            &ReadWindow {
                offset,
                limit,
                max_line_length: max_line,
                max_bytes,
            },
            "/f",
        )
    }

    // Cases mirror packages/fs/tool-fs/tests/read-render.spec.ts.
    #[test]
    fn windows_lines_across_chunks() {
        let result = window(&["a\r\nb", "c\nd"], 1.0, 10.0, 100.0, 1000.0).unwrap();
        assert_eq!(result.total_lines, 3);
        assert_eq!(result.lines[0].text, "a");
        assert_eq!(result.lines[1].text, "bc");
        assert_eq!(result.lines[2].text, "d");
        let result = window(&["xxxxxxxxxx\n"], 1.0, 10.0, 4.0, 1000.0).unwrap();
        assert_eq!(result.lines[0].text, "xxxx... (line truncated to 4 chars)");
        assert_eq!(result.total_lines, 1);
        let error = window(&["a\nb\n"], 4.0, 10.0, 100.0, 1000.0).unwrap_err();
        assert_eq!(error.message, "offset 4 is out of range for \"/f\" (2 lines)");
        assert!(window(&[""], 1.0, 10.0, 100.0, 1000.0).unwrap().lines.is_empty());
        // read-render.spec.ts "caps output at a custom maxBytes".
        let capped = window(&["aaaa\nbbbb\ncccc"], 1.0, 10.0, 2000.0, 9.0).unwrap();
        assert!(capped.truncated_by_bytes);
        let texts: Vec<&str> = capped.lines.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(texts, ["aaaa", "bbbb"]);
        assert_eq!(capped.total_lines, 3);
    }

    fn chunked(text: &str, size: usize) -> Vec<String> {
        let units: Vec<u16> = text.encode_utf16().collect();
        units.chunks(size).map(String::from_utf16_lossy).collect()
    }

    #[test]
    fn read_render_spec_cases() {
        let texts = |r: &WindowResult| r.lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>();
        let r = window(&["abcdefghij"], 1.0, 10.0, 5.0, 1e9).unwrap();
        assert_eq!(texts(&r), ["abcde... (line truncated to 5 chars)"]);
        let r = window(&["abcde\rXYZ\nnext"], 1.0, 10.0, 5.0, 1e9).unwrap();
        assert_eq!(texts(&r)[0], "abcde... (line truncated to 5 chars)");
        let parts = chunked("abcde\r\nnext", 3);
        let refs: Vec<&str> = parts.iter().map(String::as_str).collect();
        let r = window(&refs, 1.0, 10.0, 5.0, 1e9).unwrap();
        assert_eq!(texts(&r), ["abcde", "next"]);
        assert_eq!((r.lines[0].number, r.lines[1].number), (1, 2));
        let parts = chunked("one\ntwo\nthree", 2);
        let refs: Vec<&str> = parts.iter().map(String::as_str).collect();
        let r = window(&refs, 2.0, 1.0, 2000.0, 1e9).unwrap();
        assert_eq!(texts(&r), ["two"]);
        assert_eq!(r.total_lines, 3);
    }

    #[test]
    fn formats_footers() {
        let lines = vec![FileTextLine { number: 1, text: "hi".into() }];
        assert_eq!(
            format_read_output("/p", 1, &lines, 1, false),
            "<path>/p</path>\n<type>file</type>\n<content>\n1: hi\n\n(End of file - total 1 lines)\n</content>"
        );
        assert!(format_read_output("/p", 1, &lines, 5, false).contains("(Showing lines 1-1 of 5. Use offset=2 to continue.)"));
        assert!(format_read_output("/p", 1, &lines, 5, true).contains("(Output capped. Showing lines 1-1. Use offset=2 to continue.)"));
        assert!(format_read_output("/p", 1, &[], 0, false).ends_with("<content>\n(End of file - total 0 lines)\n</content>"));
    }
}
