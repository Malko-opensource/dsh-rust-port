//! A port of the subset of @xterm/headless 6.0.0 and @xterm/addon-serialize 0.14.0 that terminal.ts drives:
//! `write(string)`, `resize`, `buffer.active` (type, length, baseY, viewportY, cursor, `getLine(i)` with
//! `translateToString` and `isWrapped`), `registerMarker` and `serialize()`. Replayed against
//! `screen_corpus.json`, recorded from the real packages under Node 24.22.3.
//!
//! Known differences: a lone surrogate code point in a cell reads as U+FFFD (Rust strings cannot hold it); slots
//! past a line list's length hold no line where xterm keeps a stale second reference; counted loops stop early
//! where further repeats change nothing, and `REP` repeats at most 1,000,000 times; host replies are produced only
//! when enabled (`enable_replies`), and only device attributes, device status and cursor position reports (not
//! DECRQM, DECRQSS or window reports).
pub mod buffer;
pub mod charsets;
pub mod input;
pub mod line;
pub mod list;
pub mod parser;
pub mod serialize;
pub mod unicode;

use buffer::Buffer;
use input::Core;
use line::BufferLine;

/// `Terminal` from @xterm/headless with a loaded `SerializeAddon`.
#[derive(Clone, Debug)]
pub struct Terminal {
    core: Core,
    next_marker_id: u64,
}

/// `buffer.active` (`BufferApiView`).
#[derive(Clone, Copy, Debug)]
pub struct BufferView<'a> {
    buffer: &'a Buffer,
    alternate: bool,
}

impl<'a> BufferView<'a> {
    /// `type`: "normal" or "alternate".
    pub fn kind(&self) -> &'static str {
        if self.alternate {
            "alternate"
        } else {
            "normal"
        }
    }

    pub fn is_alternate(&self) -> bool {
        self.alternate
    }

    pub fn length(&self) -> i64 {
        self.buffer.lines.len()
    }

    pub fn base_y(&self) -> i64 {
        self.buffer.ybase
    }

    pub fn viewport_y(&self) -> i64 {
        self.buffer.ydisp
    }

    pub fn cursor_x(&self) -> i64 {
        self.buffer.x
    }

    pub fn cursor_y(&self) -> i64 {
        self.buffer.y
    }

    /// `getLine(y)`.
    pub fn line(&self, y: i64) -> Option<&'a BufferLine> {
        self.buffer.lines.get(y)
    }
}

impl Terminal {
    /// `new Terminal({ cols, rows, scrollback, allowProposedApi: true })`.
    pub fn new(cols: i64, rows: i64, scrollback: i64) -> Terminal {
        Terminal {
            core: Core::new(cols, rows, scrollback),
            next_marker_id: 1,
        }
    }

    pub fn cols(&self) -> i64 {
        self.core.cols
    }

    pub fn rows(&self) -> i64 {
        self.core.rows
    }

    /// `write(data)`; parsing completes before this returns (the write callback point).
    pub fn write(&mut self, data: &str) {
        let units: Vec<u16> = data.encode_utf16().collect();
        self.core.write_utf16(&units);
    }

    /// `write` of a JavaScript string given as UTF-16 units, unpaired surrogates included.
    pub fn write_utf16(&mut self, data: &[u16]) {
        self.core.write_utf16(data);
    }

    /// `resize(cols, rows)`: nothing for the current size; otherwise clamped to at least 2 x 1.
    pub fn resize(&mut self, cols: i64, rows: i64) {
        if cols == self.core.cols && rows == self.core.rows {
            return;
        }
        self.core.resize(cols, rows);
    }

    pub fn active(&self) -> BufferView<'_> {
        BufferView {
            buffer: self.core.buffers.active(),
            alternate: self.core.buffers.alt_active,
        }
    }

    /// `registerMarker(offset)`: none while the alternate buffer is active.
    pub fn register_marker(&mut self, cursor_y_offset: i64) -> Option<u64> {
        if self.core.buffers.alt_active {
            return None;
        }
        let id = self.next_marker_id;
        self.next_marker_id += 1;
        let buffer = &mut self.core.buffers.normal;
        let line = buffer.ybase + buffer.y + cursor_y_offset;
        buffer.lines.add_marker(id, line);
        Some(id)
    }

    /// (`marker.line`, `marker.isDisposed`).
    pub fn marker(&self, id: u64) -> (i64, bool) {
        self.core.buffers.marker(id)
    }

    pub fn dispose_marker(&mut self, id: u64) {
        self.core.buffers.dispose_marker(id);
    }

    /// Collect the host replies a write produces (`onData`): device attributes, device status and cursor
    /// position reports. Off by default (terminal.ts does not listen; terminal-bash does).
    pub fn enable_replies(&mut self) {
        self.core.replies.get_or_insert_with(Vec::new);
    }

    /// The replies produced since the last call, in order.
    pub fn take_replies(&mut self) -> Vec<String> {
        self.core.replies.as_mut().map(std::mem::take).unwrap_or_default()
    }

    /// `SerializeAddon.serialize()`.
    pub fn serialize(&self) -> String {
        serialize::serialize(&self.core)
    }
}

#[cfg(test)]
mod tests;
