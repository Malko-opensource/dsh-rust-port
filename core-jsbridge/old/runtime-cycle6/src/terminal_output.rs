//! Streaming, line-oriented output from the managed terminal.
use crate::wire::{MaybeMissing, WireText};
include!("terminal_output_contract.rs");

enum Discard {
    Osc,
    Csi,
}

pub struct TerminalSanitizer {
    max_pending_bytes: f64,
    pending: Vec<u16>,
    discard: Option<Discard>,
    discard_osc_escape: bool,
    trailing_cr: bool,
    tracking_tail: bool,
}


// Return the first complete OSC terminator, including its length. BEL and ST
// can both occur in a chunk. The earlier one belongs to this sequence.
fn osc_end(units: &[u16]) -> Option<(usize, usize)> {
    for (index, &unit) in units.iter().enumerate() {
        if unit == BEL {
            return Some((index, 1));
        }
        if unit == ESC && units.get(index + 1) == Some(&SLASH) {
            return Some((index, 2));
        }
    }
    None
}

impl TerminalSanitizer {
    pub fn new(max_pending_bytes: f64) -> Self {
        Self {
            max_pending_bytes,
            pending: Vec::new(),
            discard: None,
            discard_osc_escape: false,
            trailing_cr: false,
            tracking_tail: false,
        }
    }

    pub fn push(&mut self, chunk: &[u16]) -> SanitizedChunk {
        let start = self.discard_prefix(chunk);
        self.pending.extend_from_slice(&chunk[start..]);
        let input = std::mem::take(&mut self.pending);
        let mut text = Vec::new();
        let mut tail = self.tracking_tail.then(Vec::new);
        let mut prompt = false;
        let mut pos = 0;
        while pos < input.len() {
            let next = input[pos..]
                .iter()
                .position(|&unit| unit == ESC)
                .map_or(input.len(), |n| pos + n);
            let printable = &input[pos..next];
            text.extend_from_slice(printable);
            if let Some(ref mut collected) = tail {
                collected.extend_from_slice(printable);
            }
            pos = next;
            let Some(kind) = input.get(pos + 1) else {
                break;
            };
            match *kind {
                OSC => {
                    let content = &input[pos + 2..];
                    let Some((end, width)) = osc_end(content) else {
                        break;
                    };
                    if content[..end].starts_with(PROMPT_MARKER_PREFIX) {
                        prompt = true;
                        self.tracking_tail = true;
                        tail = Some(Vec::new());
                    }
                    pos += 2 + end + width;
                }
                CSI => {
                    let Some(end) = input[pos + 2..].iter().position(|&unit| final_csi(unit))
                    else {
                        break;
                    };
                    pos += 3 + end;
                }
                _ => pos += 2,
            }
        }
        self.pending.extend_from_slice(&input[pos..]);
        let bytes: usize = char::decode_utf16(self.pending.iter().copied())
            .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER).len_utf8())
            .sum();
        // Mirrors Buffer.byteLength(pending) <= maxPendingBytes, including NaN.
        if !((bytes as f64) <= self.max_pending_bytes) {
            self.discard = Some(if self.pending.get(1) == Some(&OSC) {
                Discard::Osc
            } else {
                Discard::Csi
            });
            self.pending.clear();
        }
        SanitizedChunk {
            f_text: WireText(self.normalize(text)),
            f_prompt: prompt,
            f_promptTail: tail.map_or(MaybeMissing::Missing, |value| {
                MaybeMissing::Present(WireText(value))
            }),
        }
    }

    pub fn flush(&mut self) -> Vec<u16> {
        let mut text = std::mem::take(&mut self.pending);
        if text.first() == Some(&ESC) {
            text.clear();
        }
        self.discard = None;
        self.discard_osc_escape = false;
        self.tracking_tail = false;
        let mut normalized = self.normalize(text);
        if std::mem::take(&mut self.trailing_cr) {
            normalized.push(10);
        }
        normalized
    }

    fn normalize(&mut self, mut text: Vec<u16>) -> Vec<u16> {
        if self.trailing_cr {
            text.insert(0, CR);
        }
        self.trailing_cr = text.last() == Some(&CR);
        if self.trailing_cr {
            text.pop();
        }
        normalize_terminal_text(&text)
    }

    fn discard_prefix(&mut self, chunk: &[u16]) -> usize {
        match self.discard {
            None => return 0,
            Some(Discard::Csi) => {
                if let Some(end) = chunk.iter().position(|&unit| final_csi(unit)) {
                    self.discard = None;
                    return end + 1;
                }
            }
            Some(Discard::Osc) => {
                if std::mem::take(&mut self.discard_osc_escape) && chunk.first() == Some(&SLASH) {
                    self.discard = None;
                    return 1;
                }
                if let Some((at, width)) = osc_end(chunk) {
                    self.discard = None;
                    return at + width;
                }
                self.discard_osc_escape = chunk.last() == Some(&ESC);
            }
        }
        chunk.len()
    }
}
