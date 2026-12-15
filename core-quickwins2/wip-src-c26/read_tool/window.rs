use super::{
    contract, digits, number, FileReadOutcome, FsCode, FsIssue, Line, ReadWindow, Window, WireText,
};
use crate::scalar_functions::port_read_render_35564b8c10dd::{f_lineByteSize, f_truncateLine};
use crate::wire::{MaybeMissing, WireNumber};

/// A decoded chunk is borrowed only for the duration of push(). Retained lines
/// own at most the configured prefix plus the original truncation marker.
pub struct WindowBuilder<'a> {
    request: &'a ReadWindow,
    buffer: Vec<u16>,
    has_text: bool,
    total: f64,
    bytes: f64,
    capped: bool,
    lines: Vec<Line>,
}
impl<'a> WindowBuilder<'a> {
    pub fn new(request: &'a ReadWindow) -> Self {
        Self {
            request,
            buffer: Vec::new(),
            has_text: false,
            total: 0.0,
            bytes: 0.0,
            capped: false,
            lines: Vec::new(),
        }
    }
    fn wanted(&self) -> bool {
        !self.capped
            && self.total + 1.0 >= self.request.f_offset.get()
            && (self.lines.len() as f64) < self.request.f_limit.get()
    }
    fn append(&mut self, part: &[u16]) {
        if !self.wanted() || part.is_empty() {
            return;
        }
        let cap = (self.request.f_maxLineLength.get() + 2.0) as usize;
        let count = cap.saturating_sub(self.buffer.len()).min(part.len());
        self.buffer.extend_from_slice(&part[..count]);
    }
    fn flush(&mut self) {
        let wanted = self.wanted();
        self.total += 1.0;
        if !wanted {
            return;
        }
        if self.buffer.last() == Some(&13) {
            self.buffer.pop();
        }
        let limit = self.request.f_maxLineLength.get();
        let text = if self.buffer.len() as f64 > limit {
            let text = WireText(f_truncateLine(&self.buffer, limit));
            self.buffer.clear();
            text
        } else {
            WireText(std::mem::take(&mut self.buffer))
        };
        let bytes = f_lineByteSize(&text.0, self.lines.len() as f64);
        if self.bytes + bytes > self.request.f_maxBytes.get() {
            self.capped = true;
            return;
        }
        self.bytes += bytes;
        self.lines.push(Line {
            f_number: number(self.total),
            f_text: text,
        });
    }
    pub fn push(&mut self, chunk: &[u16]) {
        let mut start = 0;
        for (index, _) in chunk.iter().enumerate().filter(|(_, c)| **c == 10) {
            self.append(&chunk[start..index]);
            self.flush();
            self.has_text = false;
            start = index + 1;
        }
        self.append(&chunk[start..]);
        self.has_text |= start < chunk.len();
    }
    pub fn finish(mut self, path: &WireText) -> Result<Window, FsIssue> {
        if self.has_text {
            self.flush();
        }
        let offset = self.request.f_offset.get();
        if !self.capped && offset > self.total && !(self.total == 0.0 && offset == 1.0) {
            return Err(FsIssue::new(
                FsCode::V_FS_NOT_FOUND,
                contract::past_end(&digits(offset).0, &path.0, &digits(self.total).0),
            ));
        }
        Ok(Window {
            f_lines: self.lines,
            f_totalLines: number(self.total),
            f_truncatedByBytes: self.capped,
        })
    }
}

pub fn build_window<I, T>(
    chunks: I,
    request: &ReadWindow,
    path: &WireText,
) -> Result<Window, FsIssue>
where
    I: IntoIterator<Item = T>,
    T: AsRef<[u16]>,
{
    let mut builder = WindowBuilder::new(request);
    for chunk in chunks {
        builder.push(chunk.as_ref());
    }
    builder.finish(path)
}

pub(super) fn last_line(lines: &[Line], offset: WireNumber) -> f64 {
    lines
        .last()
        .map_or_else(|| (offset.get() - 1.0).max(0.0), |line| line.f_number.get())
}
pub(super) fn formatted(
    path: &WireText,
    offset: WireNumber,
    lines: &[Line],
    total: WireNumber,
    capped: bool,
) -> WireText {
    let end = last_line(lines, offset);
    let footer = if capped {
        contract::capped(
            &digits(offset.get()).0,
            &digits(end).0,
            &digits(end + 1.0).0,
        )
    } else if end < total.get() {
        contract::more(
            &digits(offset.get()).0,
            &digits(end).0,
            &digits(total.get()).0,
            &digits(end + 1.0).0,
        )
    } else {
        contract::end_of_file(&digits(total.get()).0)
    };
    let body = if lines.is_empty() {
        footer
    } else {
        let mut numbered = Vec::new();
        for (i, line) in lines.iter().enumerate() {
            if i > 0 {
                numbered.push(10);
            }
            numbered.extend(contract::numbered(&digits(line.f_number.get()).0, &line.f_text.0).0);
        }
        contract::with_footer(&numbered, &footer.0)
    };
    contract::envelope(&path.0, &body.0)
}
pub fn format_read_output(path: &WireText, outcome: &FileReadOutcome) -> WireText {
    formatted(
        path,
        outcome.f_offset,
        &outcome.f_lines,
        outcome.f_totalLines,
        matches!(&outcome.f_truncatedByBytes, MaybeMissing::Present(_)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retain_only_a_bounded_prefix_and_count_through_the_end() {
        let request = ReadWindow {
            f_offset: number(1.0),
            f_limit: number(1.0),
            f_maxLineLength: number(7.0),
            f_maxBytes: number(100.0),
        };
        let chunk = vec![b'x' as u16; 131072];
        let mut window = WindowBuilder::new(&request);
        for _ in 0..16 {
            window.push(&chunk);
            assert!(window.buffer.len() <= 9 && window.buffer.capacity() < 128);
        }
        window.push(&[13, 10]);
        window.push(&chunk);
        assert!(window.buffer.is_empty());
        let result = window.finish(&"file".into()).unwrap();
        assert_eq!(result.f_totalLines.get(), 2.0);
        assert_eq!(
            result.f_lines[0].f_text,
            WireText::from("xxxxxxx... (line truncated to 7 chars)")
        );
        assert!(result.f_lines[0].f_text.0.capacity() < 256);
    }
}
