//! `InputHandler` with the `EscapeSequenceParser` dispatch loop and the services it drives (`BufferService`,
//! `CoreService`, `CharsetService`, the mouse protocol of `CoreMouseService`) from @xterm/headless 6.0.0
//! (src/common/InputHandler.ts, parser/EscapeSequenceParser.ts, services/*.ts, CoreTerminal.ts, headless/Terminal.ts).
//!
//! Only what changes the screen, the cursor, the modes `serialize()` writes, or the parser state is ported. Replies
//! to the host (device attributes, status and mode reports, DECRQSS), titles, colors, bells and window options have
//! no effect on what a headless terminal shows and are not. Counts in loops that xterm runs once per unit (`IL`,
//! `DL`, `SU`, `SD`, `CHT`, `CBT`) stop once further repeats can change nothing; `REP` is capped at 1,000,000
//! repeats where xterm would try to allocate the whole run.
use std::collections::HashMap;

use super::buffer::{Buffer, BufferSet};
use super::charsets::{self, CharsetState};
use super::line::{
    AttributeData, CellData, BG_DIM, BG_ITALIC, BG_OVERLINE, BG_PROTECTED, CM_MASK, CM_P16,
    CM_P256, CM_RGB, FG_BLINK, FG_BOLD, FG_INVERSE, FG_INVISIBLE, FG_STRIKETHROUGH, FG_UNDERLINE,
    PCOLOR_MASK, RGB_MASK, UNDERLINE_DOUBLE, UNDERLINE_NONE, UNDERLINE_SINGLE, WIDTH_SHIFT,
};
use super::parser::{self, OscParser, Params, StringToUtf32, NON_ASCII_PRINTABLE, TRANSITIONS};
use super::unicode;

const MAX_PARSEBUFFER_LENGTH: usize = 131_072;
const MAX_REPEAT: i64 = 1_000_000;
pub const MINIMUM_COLS: i64 = 2;
pub const MINIMUM_ROWS: i64 = 1;

/// `ICoreService.decPrivateModes` (the parts with an effect here or in `serialize()`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecModes {
    pub application_cursor_keys: bool,
    pub application_keypad: bool,
    pub bracketed_paste: bool,
    pub origin: bool,
    pub reverse_wraparound: bool,
    pub send_focus: bool,
    pub synchronized_output: bool,
    pub wraparound: bool,
}

impl Default for DecModes {
    fn default() -> DecModes {
        DecModes {
            application_cursor_keys: false,
            application_keypad: false,
            bracketed_paste: false,
            origin: false,
            reverse_wraparound: false,
            send_focus: false,
            synchronized_output: false,
            wraparound: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MouseProtocol {
    #[default]
    None,
    X10,
    Vt200,
    Drag,
    Any,
}

#[derive(Clone, Debug)]
pub struct Core {
    pub cols: i64,
    pub rows: i64,
    scrollback: i64,
    convert_eol: bool,
    pub buffers: BufferSet,
    pub insert_mode: bool,
    pub dec: DecModes,
    pub mouse: MouseProtocol,
    pub cursor_hidden: bool,
    charsets: CharsetState,
    pub cur_attr: AttributeData,
    erase_attr: AttributeData,
    state: u8,
    params: Params,
    collect: u32,
    preceding_join: u32,
    osc: OscParser,
    decoder: StringToUtf32,
    links: HashMap<(String, String), u32>,
    next_link_id: u32,
    pub title: String,
    /// Host replies (`onData` of device reports), collected only when enabled.
    pub replies: Option<Vec<String>>,
}

impl Core {
    pub fn new(cols: i64, rows: i64, scrollback: i64) -> Core {
        let cols = cols.max(MINIMUM_COLS);
        let rows = rows.max(MINIMUM_ROWS);
        let mut params = Params::default();
        params.add_param(0);
        Core {
            cols,
            rows,
            scrollback,
            convert_eol: false,
            buffers: BufferSet::new(cols, rows, scrollback),
            insert_mode: false,
            dec: DecModes::default(),
            mouse: MouseProtocol::None,
            cursor_hidden: false,
            charsets: CharsetState::default(),
            cur_attr: AttributeData::default(),
            erase_attr: AttributeData::default(),
            state: parser::GROUND,
            params,
            collect: 0,
            preceding_join: 0,
            osc: OscParser::default(),
            decoder: StringToUtf32::default(),
            links: HashMap::new(),
            next_link_id: 1,
            title: String::new(),
            replies: None,
        }
    }

    fn buf(&self) -> &Buffer {
        self.buffers.active()
    }

    fn buf_mut(&mut self) -> &mut Buffer {
        self.buffers.active_mut()
    }

    /// `InputHandler.parse` of one `write` string, given as UTF-16 units.
    pub fn write_utf16(&mut self, data: &[u16]) {
        let mut decoded = Vec::new();
        if data.len() > MAX_PARSEBUFFER_LENGTH {
            for chunk in data.chunks(MAX_PARSEBUFFER_LENGTH) {
                self.decoder.decode(chunk, &mut decoded);
                self.parse(&decoded);
            }
        } else {
            self.decoder.decode(data, &mut decoded);
            self.parse(&decoded);
        }
    }

    /// `CoreTerminal.resize` after the headless same-size check.
    pub fn resize(&mut self, cols: i64, rows: i64) {
        let cols = cols.max(MINIMUM_COLS);
        let rows = rows.max(MINIMUM_ROWS);
        self.cols = cols;
        self.rows = rows;
        self.buffers.resize(cols, rows);
    }

    fn parser_reset(&mut self) {
        self.state = parser::GROUND;
        self.osc.reset();
        self.params.reset();
        self.params.add_param(0);
        self.collect = 0;
        self.preceding_join = 0;
    }

    fn clear_params(&mut self) {
        self.params.reset();
        self.params.add_param(0);
        self.collect = 0;
    }

    /// `EscapeSequenceParser.parse` (no handler here is asynchronous).
    fn parse(&mut self, data: &[u32]) {
        let length = data.len();
        let mut i = 0;
        while i < length {
            let mut code = data[i];
            let index = (usize::from(self.state) << 8)
                | (if code < NON_ASCII_PRINTABLE {
                    code
                } else {
                    NON_ASCII_PRINTABLE
                }) as usize;
            let mut transition = TRANSITIONS[index];
            match transition >> 4 {
                parser::PRINT => {
                    let mut j = i + 1;
                    loop {
                        if j >= length {
                            break;
                        }
                        code = data[j];
                        if code < 0x20 || (code > 0x7e && code < NON_ASCII_PRINTABLE) {
                            break;
                        }
                        j += 1;
                    }
                    self.print(&data[i..j]);
                    i = j - 1;
                }
                parser::EXECUTE => {
                    self.execute(code);
                    self.preceding_join = 0;
                }
                parser::CSI_DISPATCH => {
                    self.csi_dispatch(self.collect.wrapping_shl(8) | code);
                    self.preceding_join = 0;
                }
                parser::PARAM => {
                    loop {
                        match code {
                            0x3b => self.params.add_param(0),
                            0x3a => self.params.add_sub_param(-1),
                            _ => self.params.add_digit(code as i32 - 48),
                        }
                        i += 1;
                        if i < length {
                            code = data[i];
                            if code > 0x2f && code < 0x3c {
                                continue;
                            }
                        }
                        break;
                    }
                    i -= 1;
                }
                parser::COLLECT => {
                    self.collect = self.collect.wrapping_shl(8) | code;
                }
                parser::ESC_DISPATCH => {
                    self.esc_dispatch(self.collect.wrapping_shl(8) | code);
                    self.preceding_join = 0;
                }
                parser::CLEAR => self.clear_params(),
                parser::DCS_PUT => {
                    let mut j = i + 1;
                    loop {
                        if j >= length {
                            break;
                        }
                        code = data[j];
                        if code == 0x18
                            || code == 0x1a
                            || code == 0x1b
                            || (code > 0x7f && code < NON_ASCII_PRINTABLE)
                        {
                            break;
                        }
                        j += 1;
                    }
                    i = j - 1;
                }
                parser::DCS_UNHOOK => {
                    if code == 0x1b {
                        transition |= parser::ESCAPE;
                    }
                    self.clear_params();
                    self.preceding_join = 0;
                }
                parser::OSC_START => self.osc.start(),
                parser::OSC_PUT => {
                    let mut j = i + 1;
                    loop {
                        if j >= length {
                            break;
                        }
                        code = data[j];
                        if code < 0x20 || (code > 0x7f && code < NON_ASCII_PRINTABLE) {
                            break;
                        }
                        j += 1;
                    }
                    self.osc.put(&data[i..j]);
                    i = j - 1;
                }
                parser::OSC_END => {
                    if let Some((id, payload)) = self.osc.end(code != 0x18 && code != 0x1a) {
                        self.osc_dispatch(id, &String::from_utf16_lossy(&payload));
                    }
                    if code == 0x1b {
                        transition |= parser::ESCAPE;
                    }
                    self.clear_params();
                    self.preceding_join = 0;
                }
                _ => {}
            }
            self.state = transition & 15;
            i += 1;
        }
    }

    fn execute(&mut self, code: u32) {
        match code {
            0x0a | 0x0b | 0x0c => self.line_feed(),
            0x0d => self.buf_mut().x = 0,
            0x08 => self.backspace(),
            0x09 => self.tab(),
            0x0e => self.charsets.set_glevel(1),
            0x0f => self.charsets.set_glevel(0),
            0x84 => self.index(),
            0x85 => self.next_line(),
            0x88 => self.tab_set(),
            _ => {}
        }
    }

    fn reply(&mut self, data: String) {
        if let Some(replies) = self.replies.as_mut() {
            replies.push(data);
        }
    }

    fn csi_dispatch(&mut self, ident: u32) {
        const Q: u32 = b'?' as u32;
        const SP: u32 = b' ' as u32;
        let id = |prefix: u32, final_byte: u8| (prefix << 8) | u32::from(final_byte);
        match ident {
            x if x == u32::from(b'@') => self.insert_chars(),
            x if x == id(SP, b'@') => self.scroll_left(),
            x if x == u32::from(b'A') => self.cursor_up(),
            x if x == id(SP, b'A') => self.scroll_right(),
            x if x == u32::from(b'B') => self.cursor_down(),
            x if x == u32::from(b'C') => self.move_cursor(self.params.or_one(0), 0),
            x if x == u32::from(b'D') => self.move_cursor(-self.params.or_one(0), 0),
            x if x == u32::from(b'E') => {
                self.cursor_down();
                self.buf_mut().x = 0;
            }
            x if x == u32::from(b'F') => {
                self.cursor_up();
                self.buf_mut().x = 0;
            }
            x if x == u32::from(b'G') || x == u32::from(b'`') => {
                let y = self.buf().y;
                self.set_cursor(self.params.or_one(0) - 1, y);
            }
            x if x == u32::from(b'H') || x == u32::from(b'f') => self.cursor_position(),
            x if x == u32::from(b'I') => self.cursor_forward_tab(),
            x if x == u32::from(b'J') => self.erase_in_display(false),
            x if x == id(Q, b'J') => self.erase_in_display(true),
            x if x == u32::from(b'K') => self.erase_in_line(false),
            x if x == id(Q, b'K') => self.erase_in_line(true),
            x if x == u32::from(b'L') => self.insert_lines(),
            x if x == u32::from(b'M') => self.delete_lines(),
            x if x == u32::from(b'P') => self.delete_chars(),
            x if x == u32::from(b'S') => self.scroll_up(),
            x if x == u32::from(b'T') => self.scroll_down(),
            x if x == u32::from(b'X') => self.erase_chars(),
            x if x == u32::from(b'Z') => self.cursor_backward_tab(),
            x if x == u32::from(b'a') => self.move_cursor(self.params.or_one(0), 0),
            x if x == u32::from(b'b') => self.repeat_preceding_character(),
            x if x == u32::from(b'd') => {
                let x = self.buf().x;
                self.set_cursor(x, self.params.or_one(0) - 1);
            }
            x if x == u32::from(b'e') => self.move_cursor(0, self.params.or_one(0)),
            x if x == u32::from(b'g') => self.tab_clear(),
            x if x == u32::from(b'h') => self.set_mode(true),
            x if x == id(Q, b'h') => self.set_mode_private(),
            x if x == u32::from(b'l') => self.set_mode(false),
            x if x == id(Q, b'l') => self.reset_mode_private(),
            x if x == u32::from(b'm') => self.char_attributes(),
            x if x == id(u32::from(b'!'), b'p') => self.soft_reset(),
            x if x == u32::from(b'r') => self.set_scroll_region(),
            x if x == u32::from(b's') => self.save_cursor(),
            x if x == u32::from(b'u') => self.restore_cursor(),
            x if x == id(u32::from(b'\''), b'}') => self.insert_columns(),
            x if x == id(u32::from(b'\''), b'~') => self.delete_columns(),
            x if x == id(u32::from(b'"'), b'q') => self.select_protected(),
            // Device reports (`sendDeviceAttributesPrimary/Secondary`, `deviceStatus`, `deviceStatusPrivate`) for the
            // default `termName` 'xterm'.
            x if x == u32::from(b'c') => {
                if self.params.at(0) <= 0 {
                    self.reply("\x1b[?1;2c".into());
                }
            }
            x if x == id(u32::from(b'>'), b'c') => {
                if self.params.at(0) <= 0 {
                    self.reply("\x1b[>0;276;0c".into());
                }
            }
            x if x == u32::from(b'n') => match self.params.at(0) {
                5 => self.reply("\x1b[0n".into()),
                6 => {
                    let (x, y) = (self.buf().x + 1, self.buf().y + 1);
                    self.reply(format!("\x1b[{y};{x}R"));
                }
                _ => {}
            },
            x if x == id(Q, b'n') => {
                if self.params.at(0) == 6 {
                    let (x, y) = (self.buf().x + 1, self.buf().y + 1);
                    self.reply(format!("\x1b[?{y};{x}R"));
                }
            }
            _ => {}
        }
    }

    fn esc_dispatch(&mut self, ident: u32) {
        let intermediate = (ident >> 8) as u8;
        let final_byte = (ident & 0xFF) as u8;
        if ident >> 16 != 0 {
            return;
        }
        match (intermediate, final_byte) {
            (0, b'7') => self.save_cursor(),
            (0, b'8') => self.restore_cursor(),
            (0, b'D') => self.index(),
            (0, b'E') => self.next_line(),
            (0, b'H') => self.tab_set(),
            (0, b'M') => self.reverse_index(),
            (0, b'=') => self.dec.application_keypad = true,
            (0, b'>') => self.dec.application_keypad = false,
            (0, b'c') => self.full_reset(),
            (0, b'n') | (0, b'}') => self.charsets.set_glevel(2),
            (0, b'o') | (0, b'|') => self.charsets.set_glevel(3),
            (0, b'~') => self.charsets.set_glevel(1),
            (b'%', b'@') | (b'%', b'G') => self.select_default_charset(),
            (b'#', b'8') => self.screen_alignment_pattern(),
            (b'(' | b')' | b'*' | b'+' | b'-' | b'.' | b'/', flag)
                if charsets::FLAGS.contains(&flag) =>
            {
                self.select_charset(intermediate, flag)
            }
            _ => {}
        }
    }

    fn osc_dispatch(&mut self, id: i64, data: &str) {
        match id {
            0 | 2 => self.title = data.to_string(),
            8 => self.set_hyperlink(data),
            _ => {}
        }
    }

    fn print(&mut self, data: &[u32]) {
        if data.is_empty() {
            return;
        }
        let charset = self.charsets.charset;
        let cols = self.cols;
        let wraparound = self.dec.wraparound;
        let insert_mode = self.insert_mode;
        let cur = self.cur_attr;
        let null_cur = CellData::null(&cur);
        let mut row = self.buf().ybase + self.buf().y;
        {
            let x = self.buf().x;
            let line = self.buf_mut().lines.get_mut(row);
            if let Some(line) = line {
                if x != 0 && line.width(x - 1) == 2 {
                    line.set_cell_from_codepoint(x - 1, 0, 1, &cur);
                }
            }
        }
        let mut preceding = self.preceding_join;
        for &original in data {
            let mut code = original;
            if code < 127 {
                if let Some(charset) = charset {
                    if let Some(mapped) = charset.map(code) {
                        code = mapped;
                    }
                }
            }
            let info = unicode::char_properties(code, preceding);
            let mut ch_width = i64::from(unicode::extract_width(info));
            let should_join = unicode::extract_should_join(info);
            let old_width = if should_join {
                i64::from(unicode::extract_width(preceding))
            } else {
                0
            };
            preceding = info;
            if self.buf().x + ch_width - old_width > cols {
                if wraparound {
                    let old_row = row;
                    let mut old_col = self.buf().x - old_width;
                    let rows = self.rows;
                    self.buf_mut().x = old_width;
                    self.buf_mut().y += 1;
                    let scrolled = self.buf().y == self.buf().scroll_bottom + 1;
                    if scrolled {
                        self.buf_mut().y -= 1;
                        let erase = self.erase_attr_data();
                        self.scroll(&erase, true);
                    } else {
                        if self.buf().y >= rows {
                            self.buf_mut().y = rows - 1;
                        }
                        let target = self.buf().ybase + self.buf().y;
                        if let Some(line) = self.buf_mut().lines.get_mut(target) {
                            line.is_wrapped = true;
                        }
                    }
                    row = self.buf().ybase + self.buf().y;
                    // The scroll moved the old row object one index up; with one row and no scrollback it was recycled as
                    // the new row itself.
                    let old_row = if scrolled { (row - 1).max(0) } else { old_row };
                    let lines = &mut self.buf_mut().lines;
                    if old_width > 0 {
                        if old_row == row {
                            if let Some(line) = lines.get_mut(row) {
                                line.copy_cells_from(None, old_col, 0, old_width, false);
                            }
                        } else {
                            let source = lines.get(old_row).cloned();
                            if let (Some(source), Some(line)) = (source, lines.get_mut(row)) {
                                line.copy_cells_from(Some(&source), old_col, 0, old_width, false);
                            }
                        }
                    }
                    if let Some(line) = lines.get_mut(old_row) {
                        while old_col < cols {
                            line.set_cell_from_codepoint(old_col, 0, 1, &cur);
                            old_col += 1;
                        }
                    }
                } else {
                    self.buf_mut().x = cols - 1;
                    if ch_width == 2 {
                        continue;
                    }
                }
            }
            let x = self.buf().x;
            let Some(line) = self.buffers.active_mut().lines.get_mut(row) else {
                continue;
            };
            if should_join && x != 0 {
                let offset = if line.width(x - 1) != 0 { 1 } else { 2 };
                line.add_codepoint_to_cell(x - offset, code, ch_width as u32);
                let mut x = x;
                for _ in 0..(ch_width - old_width).max(0) {
                    line.set_cell_from_codepoint(x, 0, 0, &cur);
                    x += 1;
                }
                self.buf_mut().x = x;
                continue;
            }
            if insert_mode {
                line.insert_cells(x, ch_width - old_width, &null_cur);
                if line.width(cols - 1) == 2 {
                    line.set_cell_from_codepoint(cols - 1, 0, 1, &cur);
                }
            }
            line.set_cell_from_codepoint(x, code, ch_width as u32, &cur);
            let mut x = x + 1;
            if ch_width > 0 {
                ch_width -= 1;
                while ch_width != 0 {
                    line.set_cell_from_codepoint(x, 0, 0, &cur);
                    x += 1;
                    ch_width -= 1;
                }
            }
            self.buf_mut().x = x;
        }
        self.preceding_join = preceding;
        let x = self.buf().x;
        if x < cols {
            if let Some(line) = self.buf_mut().lines.get_mut(row) {
                if line.width(x) == 0 && line.has_content(x) == 0 {
                    line.set_cell_from_codepoint(x, 0, 1, &cur);
                }
            }
        }
    }

    /// `BufferService.scroll`.
    fn scroll(&mut self, erase: &AttributeData, is_wrapped: bool) {
        let cols = self.cols;
        let buffer = self.buf_mut();
        let new_line = Buffer::blank_line(erase, cols, is_wrapped);
        let top_row = buffer.ybase + buffer.scroll_top;
        let bottom_row = buffer.ybase + buffer.scroll_bottom;
        if buffer.scroll_top == 0 {
            let will_trim = buffer.lines.is_full();
            if bottom_row == buffer.lines.len() - 1 {
                if will_trim {
                    if let Some(line) = buffer.lines.recycle() {
                        line.copy_from(&new_line);
                    }
                } else {
                    buffer.lines.push(new_line);
                }
            } else {
                buffer.lines.splice(bottom_row + 1, 0, vec![new_line]);
            }
            if !will_trim {
                buffer.ybase += 1;
                buffer.ydisp += 1;
            }
        } else {
            let height = bottom_row - top_row + 1;
            buffer.lines.shift_elements(top_row + 1, height - 1, -1);
            buffer.lines.set(bottom_row, Some(new_line));
        }
        buffer.ydisp = buffer.ybase;
    }

    fn erase_attr_data(&mut self) -> AttributeData {
        self.erase_attr.bg &= !(CM_MASK | 0xFF_FFFF);
        self.erase_attr.bg |= self.cur_attr.bg & !0xFC00_0000;
        self.erase_attr
    }

    fn line_feed(&mut self) {
        if self.convert_eol {
            self.buf_mut().x = 0;
        }
        self.buf_mut().y += 1;
        let rows = self.rows;
        if self.buf().y == self.buf().scroll_bottom + 1 {
            self.buf_mut().y -= 1;
            let erase = self.erase_attr_data();
            self.scroll(&erase, false);
        } else if self.buf().y >= rows {
            self.buf_mut().y = rows - 1;
        } else {
            let row = self.buf().ybase + self.buf().y;
            if let Some(line) = self.buf_mut().lines.get_mut(row) {
                line.is_wrapped = false;
            }
        }
        if self.buf().x >= self.cols {
            self.buf_mut().x -= 1;
        }
    }

    fn backspace(&mut self) {
        if !self.dec.reverse_wraparound {
            self.restrict_cursor(None);
            if self.buf().x > 0 {
                self.buf_mut().x -= 1;
            }
            return;
        }
        self.restrict_cursor(Some(self.cols));
        let cols = self.cols;
        let buffer = self.buf_mut();
        if buffer.x > 0 {
            buffer.x -= 1;
        } else {
            let row = buffer.ybase + buffer.y;
            let wrapped = buffer.lines.get(row).is_some_and(|line| line.is_wrapped);
            if buffer.x == 0
                && buffer.y > buffer.scroll_top
                && buffer.y <= buffer.scroll_bottom
                && wrapped
            {
                if let Some(line) = buffer.lines.get_mut(row) {
                    line.is_wrapped = false;
                }
                buffer.y -= 1;
                buffer.x = cols - 1;
                let row = buffer.ybase + buffer.y;
                if let Some(line) = buffer.lines.get(row) {
                    if line.has_width(buffer.x) != 0 && line.has_content(buffer.x) == 0 {
                        buffer.x -= 1;
                    }
                }
            }
        }
        self.restrict_cursor(None);
    }

    fn tab(&mut self) {
        if self.buf().x >= self.cols {
            return;
        }
        let x = self.buf().next_stop(None);
        self.buf_mut().x = x;
    }

    fn restrict_cursor(&mut self, max_col: Option<i64>) {
        let max_col = max_col.unwrap_or(self.cols - 1);
        let rows = self.rows;
        let origin = self.dec.origin;
        let buffer = self.buf_mut();
        buffer.x = max_col.min(buffer.x.max(0));
        buffer.y = if origin {
            buffer.scroll_bottom.min(buffer.scroll_top.max(buffer.y))
        } else {
            (rows - 1).min(buffer.y.max(0))
        };
    }

    fn set_cursor(&mut self, x: i64, y: i64) {
        let origin = self.dec.origin;
        let buffer = self.buf_mut();
        buffer.x = x;
        buffer.y = if origin { buffer.scroll_top + y } else { y };
        self.restrict_cursor(None);
    }

    fn move_cursor(&mut self, dx: i64, dy: i64) {
        self.restrict_cursor(None);
        let (x, y) = (self.buf().x, self.buf().y);
        self.set_cursor(x + dx, y + dy);
    }

    fn cursor_up(&mut self) {
        let diff = self.buf().y - self.buf().scroll_top;
        let n = self.params.or_one(0);
        if diff >= 0 {
            self.move_cursor(0, -diff.min(n));
        } else {
            self.move_cursor(0, -n);
        }
    }

    fn cursor_down(&mut self) {
        let diff = self.buf().scroll_bottom - self.buf().y;
        let n = self.params.or_one(0);
        if diff >= 0 {
            self.move_cursor(0, diff.min(n));
        } else {
            self.move_cursor(0, n);
        }
    }

    fn cursor_position(&mut self) {
        let x = if self.params.length >= 2 {
            self.params.or_one(1) - 1
        } else {
            0
        };
        self.set_cursor(x, self.params.or_one(0) - 1);
    }

    fn tab_clear(&mut self) {
        match self.params.at(0) {
            0 => {
                let x = self.buf().x;
                self.buf_mut().tabs.remove(&x);
            }
            3 => self.buf_mut().tabs.clear(),
            _ => {}
        }
    }

    fn cursor_forward_tab(&mut self) {
        if self.buf().x >= self.cols {
            return;
        }
        let n = self.params.or_one(0).min(self.cols + 1);
        for _ in 0..n {
            let x = self.buf().next_stop(None);
            self.buf_mut().x = x;
        }
    }

    fn cursor_backward_tab(&mut self) {
        if self.buf().x >= self.cols {
            return;
        }
        let n = self.params.or_one(0).min(self.cols + 1);
        for _ in 0..n {
            let x = self.buf().prev_stop(None);
            self.buf_mut().x = x;
        }
    }

    fn select_protected(&mut self) {
        match self.params.at(0) {
            1 => self.cur_attr.bg |= BG_PROTECTED,
            0 | 2 => self.cur_attr.bg &= !BG_PROTECTED,
            _ => {}
        }
    }

    fn erase_in_buffer_line(
        &mut self,
        y: i64,
        start: i64,
        end: i64,
        clear_wrap: bool,
        respect_protect: bool,
    ) {
        let fill = CellData::null(&self.erase_attr_data());
        let buffer = self.buf_mut();
        let row = buffer.ybase + y;
        if let Some(line) = buffer.lines.get_mut(row) {
            line.replace_cells(start, end, &fill, respect_protect);
            if clear_wrap {
                line.is_wrapped = false;
            }
        }
    }

    fn reset_buffer_line(&mut self, y: i64, respect_protect: bool) {
        let fill = CellData::null(&self.erase_attr_data());
        let buffer = self.buf_mut();
        let row = buffer.ybase + y;
        if let Some(line) = buffer.lines.get_mut(row) {
            line.fill(&fill, respect_protect);
            buffer.lines.clear_markers(row);
            if let Some(line) = buffer.lines.get_mut(row) {
                line.is_wrapped = false;
            }
        }
    }

    fn erase_in_display(&mut self, respect_protect: bool) {
        self.restrict_cursor(Some(self.cols));
        let rows = self.rows;
        let cols = self.cols;
        match self.params.at(0) {
            0 => {
                let (x, y) = (self.buf().x, self.buf().y);
                self.erase_in_buffer_line(y, x, cols, x == 0, respect_protect);
                for j in y + 1..rows {
                    self.reset_buffer_line(j, respect_protect);
                }
            }
            1 => {
                let (x, y) = (self.buf().x, self.buf().y);
                self.erase_in_buffer_line(y, 0, x + 1, true, respect_protect);
                if x + 1 >= cols {
                    if let Some(line) = self.buf_mut().lines.get_mut(y + 1) {
                        line.is_wrapped = false;
                    }
                }
                let mut j = y;
                while j > 0 {
                    j -= 1;
                    self.reset_buffer_line(j, respect_protect);
                }
            }
            2 => {
                let mut j = rows;
                while j > 0 {
                    j -= 1;
                    self.reset_buffer_line(j, respect_protect);
                }
            }
            3 => {
                let buffer = self.buf_mut();
                let scrollback = buffer.lines.len() - rows;
                if scrollback > 0 {
                    buffer.lines.trim_start(scrollback);
                    buffer.ybase = (buffer.ybase - scrollback).max(0);
                    buffer.ydisp = (buffer.ydisp - scrollback).max(0);
                }
            }
            _ => {}
        }
    }

    fn erase_in_line(&mut self, respect_protect: bool) {
        self.restrict_cursor(Some(self.cols));
        let (x, y) = (self.buf().x, self.buf().y);
        let cols = self.cols;
        match self.params.at(0) {
            0 => self.erase_in_buffer_line(y, x, cols, x == 0, respect_protect),
            1 => self.erase_in_buffer_line(y, 0, x + 1, false, respect_protect),
            2 => self.erase_in_buffer_line(y, 0, cols, true, respect_protect),
            _ => {}
        }
    }

    fn insert_lines(&mut self) {
        self.restrict_cursor(None);
        let n = self.params.or_one(0);
        let rows = self.rows;
        let cols = self.cols;
        let erase = self.erase_attr_data();
        let buffer = self.buf_mut();
        if buffer.y > buffer.scroll_bottom || buffer.y < buffer.scroll_top {
            return;
        }
        let row = buffer.ybase + buffer.y;
        let bottom_offset = rows - 1 - buffer.scroll_bottom;
        let bottom_absolute = rows - 1 + buffer.ybase - bottom_offset + 1;
        for _ in 0..n.min((bottom_absolute - row).max(0) + 1) {
            buffer.lines.splice(bottom_absolute - 1, 1, Vec::new());
            buffer
                .lines
                .splice(row, 0, vec![Buffer::blank_line(&erase, cols, false)]);
        }
        buffer.x = 0;
    }

    fn delete_lines(&mut self) {
        self.restrict_cursor(None);
        let n = self.params.or_one(0);
        let rows = self.rows;
        let cols = self.cols;
        let erase = self.erase_attr_data();
        let buffer = self.buf_mut();
        if buffer.y > buffer.scroll_bottom || buffer.y < buffer.scroll_top {
            return;
        }
        let row = buffer.ybase + buffer.y;
        let j = rows - 1 + buffer.ybase - (rows - 1 - buffer.scroll_bottom);
        for _ in 0..n.min((j - row).max(0) + 1) {
            buffer.lines.splice(row, 1, Vec::new());
            buffer
                .lines
                .splice(j, 0, vec![Buffer::blank_line(&erase, cols, false)]);
        }
        buffer.x = 0;
    }

    fn insert_chars(&mut self) {
        self.restrict_cursor(None);
        let n = self.params.or_one(0);
        let fill = CellData::null(&self.erase_attr_data());
        let buffer = self.buf_mut();
        let (x, row) = (buffer.x, buffer.ybase + buffer.y);
        if let Some(line) = buffer.lines.get_mut(row) {
            line.insert_cells(x, n, &fill);
        }
    }

    fn delete_chars(&mut self) {
        self.restrict_cursor(None);
        let n = self.params.or_one(0);
        let fill = CellData::null(&self.erase_attr_data());
        let buffer = self.buf_mut();
        let (x, row) = (buffer.x, buffer.ybase + buffer.y);
        if let Some(line) = buffer.lines.get_mut(row) {
            line.delete_cells(x, n, &fill);
        }
    }

    fn scroll_up(&mut self) {
        let n = self.params.or_one(0);
        let cols = self.cols;
        let erase = self.erase_attr_data();
        let buffer = self.buf_mut();
        let height = (buffer.scroll_bottom - buffer.scroll_top).max(0) + 1;
        for _ in 0..n.min(height + 1) {
            let top = buffer.ybase + buffer.scroll_top;
            buffer.lines.splice(top, 1, Vec::new());
            let bottom = buffer.ybase + buffer.scroll_bottom;
            buffer
                .lines
                .splice(bottom, 0, vec![Buffer::blank_line(&erase, cols, false)]);
        }
    }

    fn scroll_down(&mut self) {
        let n = self.params.or_one(0);
        let cols = self.cols;
        let buffer = self.buf_mut();
        let height = (buffer.scroll_bottom - buffer.scroll_top).max(0) + 1;
        for _ in 0..n.min(height + 1) {
            let bottom = buffer.ybase + buffer.scroll_bottom;
            buffer.lines.splice(bottom, 1, Vec::new());
            let top = buffer.ybase + buffer.scroll_top;
            buffer.lines.splice(
                top,
                0,
                vec![Buffer::blank_line(&AttributeData::default(), cols, false)],
            );
        }
    }

    /// `scrollLeft`, `scrollRight`, `insertColumns`, `deleteColumns`: one cell operation on every region line.
    fn region_columns(&mut self, at_cursor: bool, insert: bool) {
        let n = self.params.or_one(0);
        let fill = CellData::null(&self.erase_attr_data());
        let buffer = self.buf_mut();
        if buffer.y > buffer.scroll_bottom || buffer.y < buffer.scroll_top {
            return;
        }
        let pos = if at_cursor { buffer.x } else { 0 };
        for y in buffer.scroll_top..=buffer.scroll_bottom {
            let row = buffer.ybase + y;
            if let Some(line) = buffer.lines.get_mut(row) {
                if insert {
                    line.insert_cells(pos, n, &fill);
                } else {
                    line.delete_cells(pos, n, &fill);
                }
                line.is_wrapped = false;
            }
        }
    }

    fn scroll_left(&mut self) {
        self.region_columns(false, false);
    }

    fn scroll_right(&mut self) {
        self.region_columns(false, true);
    }

    fn insert_columns(&mut self) {
        self.region_columns(true, true);
    }

    fn delete_columns(&mut self) {
        self.region_columns(true, false);
    }

    fn erase_chars(&mut self) {
        self.restrict_cursor(None);
        let n = self.params.or_one(0);
        let fill = CellData::null(&self.erase_attr_data());
        let buffer = self.buf_mut();
        let (x, row) = (buffer.x, buffer.ybase + buffer.y);
        if let Some(line) = buffer.lines.get_mut(row) {
            line.replace_cells(x, x + n, &fill, false);
        }
    }

    fn repeat_preceding_character(&mut self) {
        let join = self.preceding_join;
        if join == 0 {
            return;
        }
        let length = self.params.or_one(0).min(MAX_REPEAT);
        let width = i64::from(unicode::extract_width(join));
        let buffer = self.buf();
        let x = buffer.x - width;
        let text = buffer
            .lines
            .get(buffer.ybase + buffer.y)
            .map(|line| line.string_at(x))
            .unwrap_or_default();
        let codes: Vec<u32> = text.chars().map(u32::from).collect();
        let mut data = Vec::with_capacity(codes.len() * length as usize);
        for _ in 0..length {
            data.extend_from_slice(&codes);
        }
        self.print(&data);
    }

    fn set_mode(&mut self, on: bool) {
        for i in 0..self.params.length {
            match self.params.at(i) {
                4 => self.insert_mode = on,
                20 => self.convert_eol = on,
                _ => {}
            }
        }
    }

    fn set_mode_private(&mut self) {
        for i in 0..self.params.length {
            match self.params.at(i) {
                1 => self.dec.application_cursor_keys = true,
                2 => {
                    for g in 0..4 {
                        self.charsets.set_gcharset(g, None);
                    }
                }
                6 => {
                    self.dec.origin = true;
                    self.set_cursor(0, 0);
                }
                7 => self.dec.wraparound = true,
                45 => self.dec.reverse_wraparound = true,
                66 => self.dec.application_keypad = true,
                9 => self.mouse = MouseProtocol::X10,
                1000 => self.mouse = MouseProtocol::Vt200,
                1002 => self.mouse = MouseProtocol::Drag,
                1003 => self.mouse = MouseProtocol::Any,
                1004 => self.dec.send_focus = true,
                25 => self.cursor_hidden = false,
                1048 => self.save_cursor(),
                1049 | 47 | 1047 => {
                    if self.params.at(i) == 1049 {
                        self.save_cursor();
                    }
                    let erase = self.erase_attr_data();
                    let cols = self.cols;
                    self.buffers.activate_alt(&erase, cols);
                }
                2004 => self.dec.bracketed_paste = true,
                2026 => self.dec.synchronized_output = true,
                _ => {}
            }
        }
    }

    fn reset_mode_private(&mut self) {
        for i in 0..self.params.length {
            match self.params.at(i) {
                1 => self.dec.application_cursor_keys = false,
                6 => {
                    self.dec.origin = false;
                    self.set_cursor(0, 0);
                }
                7 => self.dec.wraparound = false,
                45 => self.dec.reverse_wraparound = false,
                66 => self.dec.application_keypad = false,
                9 | 1000 | 1002 | 1003 => self.mouse = MouseProtocol::None,
                1004 => self.dec.send_focus = false,
                25 => self.cursor_hidden = true,
                1048 => self.restore_cursor(),
                1049 | 47 | 1047 => {
                    self.buffers.activate_normal();
                    if self.params.at(i) == 1049 {
                        self.restore_cursor();
                    }
                }
                2004 => self.dec.bracketed_paste = false,
                2026 => self.dec.synchronized_output = false,
                _ => {}
            }
        }
    }

    fn update_attr_color(color: u32, mode: i64, c1: i64, c2: i64, c3: i64) -> u32 {
        let mut color = color;
        if mode == 2 {
            color |= CM_RGB;
            color &= !RGB_MASK;
            color |= ((c1 as u32 & 255) << 16) | ((c2 as u32 & 255) << 8) | (c3 as u32 & 255);
        } else if mode == 5 {
            color &= !(CM_MASK | PCOLOR_MASK);
            color |= CM_P256 | (c1 as u32 & 0xff);
        }
        color
    }

    /// `_extractColor`; returns how many parameters it consumed after the first.
    fn extract_color(&mut self, pos: usize) -> usize {
        let mut accu: Vec<i64> = vec![0, 0, -1, 0, 0, 0];
        let put = |accu: &mut Vec<i64>, at: usize, value: i64| {
            if at >= accu.len() {
                accu.resize(at + 1, 0);
            }
            accu[at] = value;
        };
        let mut c_space = 0usize;
        let mut advance = 0usize;
        loop {
            put(&mut accu, advance + c_space, self.params.at(pos + advance));
            if self.params.has_sub_params(pos + advance) {
                let sub: Vec<i32> = self.params.sub_params(pos + advance).to_vec();
                let mut i = 0usize;
                loop {
                    if accu[1] == 5 {
                        c_space = 1;
                    }
                    put(
                        &mut accu,
                        advance + i + 1 + c_space,
                        sub.get(i).copied().map_or(0, i64::from),
                    );
                    i += 1;
                    if !(i < sub.len() && i + advance + 1 + c_space < accu.len()) {
                        break;
                    }
                }
                break;
            }
            if (accu[1] == 5 && advance + c_space >= 2) || (accu[1] == 2 && advance + c_space >= 5)
            {
                break;
            }
            if accu[1] != 0 {
                c_space = 1;
            }
            advance += 1;
            if !(advance + pos < self.params.length && advance + c_space < accu.len()) {
                break;
            }
        }
        for value in accu.iter_mut().skip(2) {
            if *value == -1 {
                *value = 0;
            }
        }
        let attr = &mut self.cur_attr;
        match accu[0] {
            38 => attr.fg = Core::update_attr_color(attr.fg, accu[1], accu[3], accu[4], accu[5]),
            48 => attr.bg = Core::update_attr_color(attr.bg, accu[1], accu[3], accu[4], accu[5]),
            58 => {
                let color = Core::update_attr_color(
                    attr.extended.underline_color(),
                    accu[1],
                    accu[3],
                    accu[4],
                    accu[5],
                );
                attr.extended.set_underline_color(color);
            }
            _ => {}
        }
        advance
    }

    fn process_underline(&mut self, style: i64) {
        let attr = &mut self.cur_attr;
        let style = if style == -1 || style > 5 { 1 } else { style };
        attr.extended.set_underline_style(style as u32);
        attr.fg |= FG_UNDERLINE;
        if style == 0 {
            attr.fg &= !FG_UNDERLINE;
        }
        attr.update_extended();
    }

    fn process_sgr0(&mut self) {
        let attr = &mut self.cur_attr;
        attr.fg = 0;
        attr.bg = 0;
        attr.extended.set_underline_style(UNDERLINE_NONE);
        let color = attr.extended.underline_color() & !(CM_MASK | RGB_MASK);
        attr.extended.set_underline_color(color);
        attr.update_extended();
    }

    fn char_attributes(&mut self) {
        if self.params.length == 1 && self.params.at(0) == 0 {
            self.process_sgr0();
            return;
        }
        let length = self.params.length;
        let mut i = 0;
        while i < length {
            let p = self.params.at(i);
            let attr = &mut self.cur_attr;
            match p {
                30..=37 => {
                    attr.fg &= !(CM_MASK | PCOLOR_MASK);
                    attr.fg |= CM_P16 | (p - 30) as u32;
                }
                40..=47 => {
                    attr.bg &= !(CM_MASK | PCOLOR_MASK);
                    attr.bg |= CM_P16 | (p - 40) as u32;
                }
                90..=97 => {
                    attr.fg &= !(CM_MASK | PCOLOR_MASK);
                    attr.fg |= CM_P16 | (p - 90) as u32 | 8;
                }
                100..=107 => {
                    attr.bg &= !(CM_MASK | PCOLOR_MASK);
                    attr.bg |= CM_P16 | (p - 100) as u32 | 8;
                }
                0 => self.process_sgr0(),
                1 => attr.fg |= FG_BOLD,
                3 => attr.bg |= BG_ITALIC,
                4 => {
                    attr.fg |= FG_UNDERLINE;
                    let style = if self.params.has_sub_params(i) {
                        self.params
                            .sub_params(i)
                            .first()
                            .copied()
                            .map_or(0, i64::from)
                    } else {
                        i64::from(UNDERLINE_SINGLE)
                    };
                    self.process_underline(style);
                }
                5 => attr.fg |= FG_BLINK,
                7 => attr.fg |= FG_INVERSE,
                8 => attr.fg |= FG_INVISIBLE,
                9 => attr.fg |= FG_STRIKETHROUGH,
                2 => attr.bg |= BG_DIM,
                21 => self.process_underline(i64::from(UNDERLINE_DOUBLE)),
                22 => {
                    attr.fg &= !FG_BOLD;
                    attr.bg &= !BG_DIM;
                }
                23 => attr.bg &= !BG_ITALIC,
                24 => {
                    attr.fg &= !FG_UNDERLINE;
                    self.process_underline(i64::from(UNDERLINE_NONE));
                }
                25 => attr.fg &= !FG_BLINK,
                27 => attr.fg &= !FG_INVERSE,
                28 => attr.fg &= !FG_INVISIBLE,
                29 => attr.fg &= !FG_STRIKETHROUGH,
                39 => attr.fg &= !(CM_MASK | RGB_MASK),
                49 => attr.bg &= !(CM_MASK | RGB_MASK),
                38 | 48 | 58 => i += self.extract_color(i),
                53 => attr.bg |= BG_OVERLINE,
                55 => attr.bg &= !BG_OVERLINE,
                59 => {
                    attr.extended.set_underline_color(u32::MAX);
                    attr.update_extended();
                }
                _ => {}
            }
            i += 1;
        }
    }

    fn soft_reset(&mut self) {
        self.cursor_hidden = false;
        let rows = self.rows;
        self.cur_attr = AttributeData::default();
        self.insert_mode = false;
        self.dec = DecModes::default();
        self.charsets.reset();
        let charset = self.charsets.charset;
        let buffer = self.buf_mut();
        buffer.scroll_top = 0;
        buffer.scroll_bottom = rows - 1;
        buffer.saved_x = 0;
        buffer.saved_y = buffer.ybase;
        buffer.saved_fg = 0;
        buffer.saved_bg = 0;
        buffer.saved_charset = charset;
        self.dec.origin = false;
    }

    fn set_scroll_region(&mut self) {
        let rows = self.rows;
        let top = self.params.or_one(0);
        let mut bottom = if self.params.length < 2 {
            rows
        } else {
            self.params.at(1)
        };
        if bottom > rows || bottom == 0 {
            bottom = rows;
        }
        if bottom > top {
            let buffer = self.buf_mut();
            buffer.scroll_top = top - 1;
            buffer.scroll_bottom = bottom - 1;
            self.set_cursor(0, 0);
        }
    }

    fn save_cursor(&mut self) {
        let (fg, bg) = (self.cur_attr.fg, self.cur_attr.bg);
        let charset = self.charsets.charset;
        let buffer = self.buf_mut();
        buffer.saved_x = buffer.x;
        buffer.saved_y = buffer.ybase + buffer.y;
        buffer.saved_fg = fg;
        buffer.saved_bg = bg;
        buffer.saved_charset = charset;
    }

    fn restore_cursor(&mut self) {
        let buffer = self.buf_mut();
        buffer.x = buffer.saved_x;
        buffer.y = (buffer.saved_y - buffer.ybase).max(0);
        let (fg, bg, charset) = (buffer.saved_fg, buffer.saved_bg, buffer.saved_charset);
        self.cur_attr.fg = fg;
        self.cur_attr.bg = bg;
        self.charsets.charset = None;
        if charset.is_some() {
            self.charsets.charset = charset;
        }
        self.restrict_cursor(None);
    }

    fn set_hyperlink(&mut self, data: &str) {
        let Some(at) = data.find(';') else { return };
        let id = js_trim(&data[..at]);
        let uri = &data[at + 1..];
        if !uri.is_empty() {
            if self.cur_attr.extended.url_id != 0 {
                self.finish_hyperlink();
            }
            let link_id = id
                .split(':')
                .find_map(|part| part.strip_prefix("id="))
                .filter(|value| !value.is_empty());
            let url_id = match link_id {
                Some(link_id) => {
                    let key = (link_id.to_string(), uri.to_string());
                    match self.links.get(&key) {
                        Some(&known) => known,
                        None => {
                            let fresh = self.next_link_id;
                            self.next_link_id += 1;
                            self.links.insert(key, fresh);
                            fresh
                        }
                    }
                }
                None => {
                    let fresh = self.next_link_id;
                    self.next_link_id += 1;
                    fresh
                }
            };
            self.cur_attr.extended.url_id = url_id;
            self.cur_attr.update_extended();
            return;
        }
        if !js_trim(id).is_empty() {
            return;
        }
        self.finish_hyperlink();
    }

    fn finish_hyperlink(&mut self) {
        self.cur_attr.extended.url_id = 0;
        self.cur_attr.update_extended();
    }

    fn next_line(&mut self) {
        self.buf_mut().x = 0;
        self.index();
    }

    fn select_default_charset(&mut self) {
        self.charsets.set_glevel(0);
        self.charsets.set_gcharset(0, None);
    }

    fn select_charset(&mut self, intermediate: u8, flag: u8) {
        let g = match intermediate {
            b'(' => 0,
            b')' | b'-' => 1,
            b'*' | b'.' => 2,
            b'+' => 3,
            _ => return,
        };
        self.charsets.set_gcharset(g, charsets::charset(flag));
    }

    fn index(&mut self) {
        self.restrict_cursor(None);
        self.buf_mut().y += 1;
        let rows = self.rows;
        if self.buf().y == self.buf().scroll_bottom + 1 {
            self.buf_mut().y -= 1;
            let erase = self.erase_attr_data();
            self.scroll(&erase, false);
        } else if self.buf().y >= rows {
            self.buf_mut().y = rows - 1;
        }
        self.restrict_cursor(None);
    }

    fn tab_set(&mut self) {
        let x = self.buf().x;
        self.buf_mut().tabs.insert(x);
    }

    fn reverse_index(&mut self) {
        self.restrict_cursor(None);
        let cols = self.cols;
        let erase = self.erase_attr_data();
        let buffer = self.buf_mut();
        if buffer.y == buffer.scroll_top {
            let height = buffer.scroll_bottom - buffer.scroll_top;
            let row = buffer.ybase + buffer.y;
            buffer.lines.shift_elements(row, height, 1);
            buffer
                .lines
                .set(row, Some(Buffer::blank_line(&erase, cols, false)));
        } else {
            buffer.y -= 1;
            self.restrict_cursor(None);
        }
    }

    /// `ESC c`: the parser resets, then the headless `Terminal.reset`.
    fn full_reset(&mut self) {
        self.parser_reset();
        self.cur_attr = AttributeData::default();
        self.erase_attr = AttributeData::default();
        self.buffers.reset(self.cols, self.rows, self.scrollback);
        self.charsets.reset();
        self.insert_mode = false;
        self.dec = DecModes::default();
        self.mouse = MouseProtocol::None;
    }

    fn screen_alignment_pattern(&mut self) {
        let cell = CellData {
            content: (1 << WIDTH_SHIFT) | u32::from(b'E'),
            attrs: AttributeData {
                fg: self.cur_attr.fg,
                bg: self.cur_attr.bg,
                extended: Default::default(),
            },
            combined: String::new(),
        };
        self.set_cursor(0, 0);
        let rows = self.rows;
        let buffer = self.buf_mut();
        for offset in 0..rows {
            let row = buffer.ybase + buffer.y + offset;
            if let Some(line) = buffer.lines.get_mut(row) {
                line.fill(&cell, false);
                line.is_wrapped = false;
            }
        }
        self.set_cursor(0, 0);
    }
}

/// `String.prototype.trim` (ECMAScript white space and line terminators).
fn js_trim(text: &str) -> &str {
    text.trim_matches(|c: char| {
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
    })
}
