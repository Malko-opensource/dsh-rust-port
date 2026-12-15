//! Output side of a managed terminal session.
use crate::terminal_output::{TerminalSanitizer, CONTROLLED_PROMPT};
use crate::wire::{MaybeMissing, WireNumber, WireText};
use std::collections::VecDeque;

include!("terminal_session_output_contract.rs");

fn is_high(unit: u16) -> bool {
    (0xd800..=0xdbff).contains(&unit)
}
fn is_low(unit: u16) -> bool {
    (0xdc00..=0xdfff).contains(&unit)
}
fn paired(first: u16, second: u16) -> bool {
    is_high(first) && is_low(second)
}
fn unit_bytes(unit: u16) -> usize {
    match unit {
        0..=0x7f => 1,
        0x80..=0x7ff => 2,
        _ => 3,
    }
}
fn utf8_len(text: &[u16]) -> usize {
    char::decode_utf16(text.iter().copied())
        .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER).len_utf8())
        .sum()
}

fn utf8_tail(text: &[u16], max: f64) -> (&[u16], bool) {
    if utf8_len(text) as f64 <= max {
        return (text, false);
    }
    let mut start = text.len();
    let mut bytes = 0;
    while start > 0 {
        let (units, size) = if start >= 2 && paired(text[start - 2], text[start - 1]) {
            (2, 4)
        } else {
            (1, unit_bytes(text[start - 1]))
        };
        if (bytes + size) as f64 > max {
            break;
        }
        start -= units;
        bytes += size;
    }
    (&text[start..], true)
}

struct BoundedTextBuffer {
    text: VecDeque<u16>,
    bytes: usize,
    newlines: usize,
    dropped: bool,
    max_bytes: f64,
    max_lines: Option<f64>,
}

impl BoundedTextBuffer {
    fn new(max_bytes: f64, max_lines: Option<f64>) -> Self {
        Self {
            text: VecDeque::new(),
            bytes: 0,
            newlines: 0,
            dropped: false,
            max_bytes,
            max_lines,
        }
    }

    fn append(&mut self, text: &[u16]) {
        let Some(&first) = text.first() else {
            return;
        };
        self.bytes += utf8_len(text);
        if self.text.back().is_some_and(|&last| paired(last, first)) {
            self.bytes -= 2;
        }
        self.newlines += text.iter().filter(|&&u| u == 10).count();
        self.text.extend(text.iter().copied());
        while self.bytes as f64 > self.max_bytes
            || self
                .max_lines
                .is_some_and(|limit| self.newlines as f64 >= limit)
        {
            let Some(first) = self.text.pop_front() else {
                break;
            };
            if self
                .text
                .front()
                .is_some_and(|&second| paired(first, second))
            {
                self.text.pop_front();
                self.bytes -= 4;
            } else {
                self.bytes -= unit_bytes(first);
                if first == 10 {
                    self.newlines -= 1;
                }
            }
            self.dropped = true;
        }
        if self.text.capacity() > CHUNK_UNITS && self.text.len() <= self.text.capacity() / 2 {
            self.text.shrink_to_fit();
        }
    }

    fn snapshot(&self) -> Vec<u16> {
        self.text.iter().copied().collect()
    }

    fn consume(&mut self) -> SendRead {
        self.bytes = 0;
        self.newlines = 0;
        SendRead {
            f_delta: WireText(std::mem::take(&mut self.text).into()),
            f_truncated: std::mem::take(&mut self.dropped),
        }
    }
}

/// Pending output belongs to the send operation so its caller can read it even after settlement.
pub struct SendOutput {
    pending: BoundedTextBuffer,
    finished: bool,
}

impl SendOutput {
    pub fn new(max_bytes: f64) -> Self {
        Self {
            pending: BoundedTextBuffer::new(max_bytes, None),
            finished: false,
        }
    }
    pub fn read_output(&mut self) -> SendRead {
        self.pending.consume()
    }
    pub fn settle(&mut self, session: &TerminalSessionOutput) -> Option<(WireText, bool)> {
        if std::mem::replace(&mut self.finished, true) {
            return None;
        }
        Some((
            WireText(self.pending.snapshot()),
            self.pending.dropped || session.scrollback.dropped,
        ))
    }
    pub fn fail(&mut self) {
        self.finished = true;
    }
}

#[derive(Default)]
struct StreamDecoder {
    pending: Vec<u8>,
    seen_first_scalar: bool,
}

impl StreamDecoder {
    fn decode(&mut self, bytes: &[u8], end: bool) -> Vec<u16> {
        let mut buffered;
        let mut input = if self.pending.is_empty() {
            bytes
        } else {
            buffered = std::mem::take(&mut self.pending);
            buffered.extend_from_slice(bytes);
            &buffered
        };
        let mut text = Vec::new();
        while !input.is_empty() {
            match std::str::from_utf8(input) {
                Ok(valid) => {
                    text.extend(valid.encode_utf16());
                    break;
                }
                Err(err) => {
                    let (valid, rest) = input.split_at(err.valid_up_to());
                    text.extend(
                        std::str::from_utf8(valid)
                            .expect("validated UTF-8 prefix")
                            .encode_utf16(),
                    );
                    if let Some(invalid) = err.error_len() {
                        text.push(0xfffd);
                        input = &rest[invalid..];
                    } else {
                        if end {
                            text.push(0xfffd);
                        } else {
                            self.pending.extend_from_slice(rest);
                        }
                        break;
                    }
                }
            }
        }
        if !self.seen_first_scalar && !text.is_empty() {
            self.seen_first_scalar = true;
            if text.first() == Some(&0xfeff) {
                text.remove(0);
            }
        }
        if end {
            self.seen_first_scalar = false;
        }
        text
    }
}

pub struct TerminalSessionOutput {
    decoder: StreamDecoder,
    sanitizer: TerminalSanitizer,
    scrollback: BoundedTextBuffer,
    max_read: f64,
    prompt_seen: bool,
    prompt_text_seen: bool,
    prompt_tail: Vec<u16>,
    last_output_at: f64,
}

impl TerminalSessionOutput {
    pub fn new(scrollback_bytes: f64, scrollback_lines: f64, max_read: f64, now: f64) -> Self {
        Self {
            decoder: StreamDecoder::default(),
            sanitizer: TerminalSanitizer::new(max_read),
            scrollback: BoundedTextBuffer::new(scrollback_bytes, Some(scrollback_lines)),
            max_read,
            prompt_seen: false,
            prompt_text_seen: false,
            prompt_tail: vec![],
            last_output_at: now,
        }
    }
    pub fn reset_readiness_evidence(&mut self, now: f64) {
        self.last_output_at = now;
        self.prompt_seen = false;
        self.prompt_text_seen = false;
        self.prompt_tail.clear();
    }
    pub fn prompt_seen(&self) -> bool {
        self.prompt_seen
    }
    pub fn prompt_text_seen(&self) -> bool {
        self.prompt_text_seen
    }
    pub fn prompt_tail(&self) -> &[u16] {
        &self.prompt_tail
    }
    pub fn last_output_at(&self) -> f64 {
        self.last_output_at
    }
    pub fn is_empty(&self) -> bool {
        self.scrollback.text.is_empty()
    }

    pub fn on_bytes(
        &mut self,
        bytes: &[u8],
        now: f64,
        send: Option<&mut SendOutput>,
        queue_emulator: impl FnOnce(&[u16]),
    ) {
        let raw = self.decoder.decode(bytes, false);
        queue_emulator(&raw);
        self.on_decoded(&raw, now, send);
    }
    pub fn on_text(
        &mut self,
        text: &[u16],
        now: f64,
        send: Option<&mut SendOutput>,
        queue_emulator: impl FnOnce(&[u16]),
    ) {
        self.on_bytes(
            String::from_utf16_lossy(text).as_bytes(),
            now,
            send,
            queue_emulator,
        );
    }
    pub fn on_end(&mut self, now: f64, mut send: Option<&mut SendOutput>) {
        let final_text = self.decoder.decode(&[], true);
        self.on_decoded(&final_text, now, send.as_deref_mut());
        let tail = self.sanitizer.flush();
        self.append_output(&tail, now, send);
    }

    fn on_decoded(&mut self, text: &[u16], now: f64, send: Option<&mut SendOutput>) {
        let chunk = self.sanitizer.push(text);
        self.append_output(&chunk.f_text.0, now, send);
        if chunk.f_prompt {
            self.prompt_seen = true;
            self.prompt_tail.clear();
            self.last_output_at = now;
        }
        if self.prompt_seen {
            if let MaybeMissing::Present(tail) = chunk.f_promptTail {
                let remaining =
                    (CONTROLLED_PROMPT.len() + 1).saturating_sub(self.prompt_tail.len());
                if tail.0.len() > remaining {
                    self.prompt_tail.clear();
                    self.prompt_tail.extend_from_slice(CONTROLLED_PROMPT);
                    self.prompt_tail.push(0);
                } else {
                    self.prompt_tail.extend_from_slice(&tail.0);
                }
                self.prompt_text_seen = self.prompt_tail.as_slice() == CONTROLLED_PROMPT;
            }
        }
    }
    fn append_output(&mut self, text: &[u16], now: f64, send: Option<&mut SendOutput>) {
        if text.is_empty() {
            return;
        }
        self.last_output_at = now;
        self.scrollback.append(text);
        if let Some(send) = send {
            if !send.finished {
                send.pending.append(text);
            }
        }
    }

    pub fn read(&self, request: &ReadRequest) -> Result<ReadResult, &'static str> {
        fn number(field: &MaybeMissing<WireNumber>, default: f64) -> f64 {
            match field {
                MaybeMissing::Missing => default,
                MaybeMissing::Present(n) => n.get(),
            }
        }
        fn safe(n: f64) -> bool {
            n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0
        }
        let offset = number(&request.f_offset, DEFAULT_OFFSET);
        let count = number(&request.f_count, DEFAULT_COUNT);
        if !safe(offset) || offset < 0.0 {
            return Err(OFFSET_ERROR);
        }
        if !safe(count) || count <= 0.0 {
            return Err(COUNT_ERROR);
        }
        let text = self.scrollback.snapshot();
        let total = if text.is_empty() {
            0
        } else {
            self.scrollback.newlines + 1
        };
        let mut bounded = (&[][..], false);
        if offset < total as f64 {
            let end = total - offset as usize;
            let start = end.saturating_sub(count as usize);
            let mut breaks = text
                .iter()
                .enumerate()
                .filter_map(|(i, &unit)| (unit == 10).then_some(i));
            let from = if start == 0 {
                0
            } else {
                breaks.nth(start - 1).expect("line start") + 1
            };
            let to = breaks.nth(end - start - 1).unwrap_or(text.len());
            bounded = utf8_tail(&text[from..to], self.max_read);
        }
        let (suffix, clipped) = bounded;
        let returned = if suffix.is_empty() {
            0
        } else {
            1 + suffix.iter().filter(|&&u| u == 10).count()
        };
        Ok(ReadResult {
            f_text: WireText(suffix.to_vec()),
            f_totalLines: WireNumber::from_finite(total as f64).unwrap(),
            f_lineBegin: WireNumber::from_finite(offset).unwrap(),
            f_lineEnd: WireNumber::from_finite(offset + returned as f64).unwrap(),
            f_truncated: self.scrollback.dropped || clipped,
        })
    }
}
