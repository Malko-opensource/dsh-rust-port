//! `sanitize.ts`: strip terminal control sequences from PTY output, detect the controlled prompt marker
//! (OSC 133;D) and normalize line endings. Indices are byte offsets; every delimiter the scanner looks for is ASCII,
//! so they fall on the same boundaries as the original's UTF-16 indices. Known difference: where the original leaves a
//! lone surrogate in its output (an ESC before a supplementary character), this yields U+FFFD; the replay corpus maps
//! those lone surrogates to U+FFFD.

pub const PROMPT_MARKER_PREFIX: &str = "133;D;";
pub const CONTROLLED_PROMPT: &str = "dsh> ";

/// One sanitized chunk.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SanitizedChunk {
    pub text: String,
    pub prompt: bool,
    pub prompt_tail: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Discard {
    Osc,
    Csi,
}

/// `TerminalSanitizer`.
#[derive(Debug)]
pub struct TerminalSanitizer {
    pending: String,
    discard: Option<Discard>,
    discard_osc_escape: bool,
    trailing_carriage_return: bool,
    tracking_prompt_tail: bool,
    max_pending_bytes: usize,
}

fn find(text: &str, needle: &str, from: usize) -> Option<usize> {
    text.get(from..)?.find(needle).map(|at| at + from)
}

impl TerminalSanitizer {
    pub fn new(max_pending_bytes: usize) -> Self {
        Self {
            pending: String::new(),
            discard: None,
            discard_osc_escape: false,
            trailing_carriage_return: false,
            tracking_prompt_tail: false,
            max_pending_bytes,
        }
    }

    pub fn push(&mut self, chunk: &str) -> SanitizedChunk {
        let kept = self.discard_prefix(chunk);
        self.pending.push_str(&kept);
        let mut text = String::new();
        let mut prompt = false;
        let mut include_prompt_tail = self.tracking_prompt_tail;
        let mut prompt_tail = String::new();
        let mut index = 0;
        let pending = std::mem::take(&mut self.pending);
        let bytes = pending.as_bytes();
        let mut append = |value: &str, tracking: bool, text: &mut String, tail: &mut String| {
            text.push_str(value);
            if tracking {
                tail.push_str(value);
            }
        };
        while index < pending.len() {
            let Some(escape) = find(&pending, "\x1b", index) else {
                append(&pending[index..], self.tracking_prompt_tail, &mut text, &mut prompt_tail);
                index = pending.len();
                break;
            };
            append(&pending[index..escape], self.tracking_prompt_tail, &mut text, &mut prompt_tail);
            if escape + 1 >= pending.len() {
                index = escape;
                break;
            }
            let kind = bytes[escape + 1];
            if kind == b']' {
                let bel = find(&pending, "\x07", escape + 2);
                let terminator = find(&pending, "\x1b\\", escape + 2);
                let end = match (bel, terminator) {
                    (Some(bel), Some(st)) => Some((bel + 1).min(st + 2)),
                    (Some(bel), None) => Some(bel + 1),
                    (None, Some(st)) => Some(st + 2),
                    (None, None) => None,
                };
                let Some(end) = end else {
                    index = escape;
                    break;
                };
                let terminator_bytes = if bytes[end - 1] == 0x07 { 1 } else { 2 };
                let content = &pending[escape + 2..end - terminator_bytes];
                if content.starts_with(PROMPT_MARKER_PREFIX) {
                    prompt = true;
                    self.tracking_prompt_tail = true;
                    include_prompt_tail = true;
                    prompt_tail.clear();
                }
                index = end;
                continue;
            }
            if kind == b'[' {
                let mut end = escape + 2;
                while end < pending.len() {
                    let code = bytes[end];
                    if (0x40..=0x7e).contains(&code) {
                        break;
                    }
                    end += 1;
                }
                if end >= pending.len() {
                    index = escape;
                    break;
                }
                index = end + 1;
                continue;
            }
            // ESC plus the next UTF-16 unit. Before a supplementary character that unit is its high surrogate, and the
            // orphaned low surrogate stays text; a Rust string cannot hold it, so U+FFFD stands in.
            let next = pending[escape + 1..].chars().next().unwrap();
            index = escape + 1 + next.len_utf8();
            if next.len_utf16() == 2 {
                append("\u{fffd}", self.tracking_prompt_tail, &mut text, &mut prompt_tail);
            }
        }
        self.pending = pending[index..].to_string();
        self.enforce_pending_bound();
        SanitizedChunk {
            text: self.normalize_text(&text),
            prompt,
            prompt_tail: include_prompt_tail.then_some(prompt_tail),
        }
    }

    pub fn flush(&mut self) -> String {
        let text = if self.pending.starts_with('\x1b') {
            String::new()
        } else {
            std::mem::take(&mut self.pending)
        };
        self.pending.clear();
        self.discard = None;
        self.discard_osc_escape = false;
        self.tracking_prompt_tail = false;
        let normalized = self.normalize_text(&text);
        if !self.trailing_carriage_return {
            return normalized;
        }
        self.trailing_carriage_return = false;
        format!("{normalized}\n")
    }

    fn normalize_text(&mut self, text: &str) -> String {
        let mut complete = if self.trailing_carriage_return {
            format!("\r{text}")
        } else {
            text.to_string()
        };
        self.trailing_carriage_return = false;
        if complete.ends_with('\r') {
            complete.pop();
            self.trailing_carriage_return = true;
        }
        normalize_terminal_text(&complete)
    }

    fn enforce_pending_bound(&mut self) {
        if self.pending.len() <= self.max_pending_bytes {
            return;
        }
        self.discard = Some(if self.pending.as_bytes().get(1) == Some(&b']') {
            Discard::Osc
        } else {
            Discard::Csi
        });
        self.pending.clear();
    }

    fn discard_prefix(&mut self, chunk: &str) -> String {
        let Some(mode) = self.discard else {
            return chunk.to_string();
        };
        let bytes = chunk.as_bytes();
        if mode == Discard::Csi {
            for (index, &code) in bytes.iter().enumerate() {
                if (0x40..=0x7e).contains(&code) {
                    self.discard = None;
                    return chunk[index + 1..].to_string();
                }
            }
            return String::new();
        }
        if self.discard_osc_escape {
            self.discard_osc_escape = false;
            if chunk.starts_with('\\') {
                self.discard = None;
                return chunk[1..].to_string();
            }
        }
        let mut index = 0;
        while index < bytes.len() {
            if bytes[index] == 0x07 {
                self.discard = None;
                return chunk[index + 1..].to_string();
            }
            if bytes[index] == 0x1b {
                if bytes.get(index + 1) == Some(&b'\\') {
                    self.discard = None;
                    return chunk[index + 2..].to_string();
                }
                if index + 1 == bytes.len() {
                    self.discard_osc_escape = true;
                }
            }
            index += 1;
        }
        String::new()
    }
}

/// `normalizeTerminalText`.
pub fn normalize_terminal_text(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n").replace('\x07', "")
}
