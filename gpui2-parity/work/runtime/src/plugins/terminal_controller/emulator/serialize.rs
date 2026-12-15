//! `SerializeAddon.serialize()` of @xterm/addon-serialize 0.14.0 (src/SerializeAddon.ts, `StringSerializeHandler`)
//! with no options: the whole normal buffer, then the alternate screen when it is active, then the modes.
use super::buffer::Buffer;
use super::input::{Core, MouseProtocol};
use super::line::{AttributeData, CellData};

fn equal_fg(a: &AttributeData, b: &AttributeData) -> bool {
    a.fg_color_mode() == b.fg_color_mode() && a.fg_color() == b.fg_color()
}

fn equal_bg(a: &AttributeData, b: &AttributeData) -> bool {
    a.bg_color_mode() == b.bg_color_mode() && a.bg_color() == b.bg_color()
}

fn equal_flags(a: &AttributeData, b: &AttributeData) -> bool {
    a.is_inverse() == b.is_inverse()
        && a.is_bold() == b.is_bold()
        && a.is_underline() == b.is_underline()
        && a.is_overline() == b.is_overline()
        && a.is_blink() == b.is_blink()
        && a.is_invisible() == b.is_invisible()
        && a.is_italic() == b.is_italic()
        && a.is_dim() == b.is_dim()
        && a.is_strikethrough() == b.is_strikethrough()
}

fn diff_style(cell: &AttributeData, old: &AttributeData) -> Vec<i64> {
    let mut sgr = Vec::new();
    let fg_changed = !equal_fg(cell, old);
    let bg_changed = !equal_bg(cell, old);
    let flags_changed = !equal_flags(cell, old);
    if !(fg_changed || bg_changed || flags_changed) {
        return sgr;
    }
    if cell.is_attribute_default() {
        if !old.is_attribute_default() {
            sgr.push(0);
        }
        return sgr;
    }
    if fg_changed {
        let color = cell.fg_color();
        if cell.is_fg_rgb() {
            sgr.extend([
                38,
                2,
                (color >> 16) & 0xFF,
                (color >> 8) & 0xFF,
                color & 0xFF,
            ]);
        } else if cell.is_fg_palette() {
            if color >= 16 {
                sgr.extend([38, 5, color]);
            } else {
                sgr.push(if color & 8 != 0 {
                    90 + (color & 7)
                } else {
                    30 + (color & 7)
                });
            }
        } else {
            sgr.push(39);
        }
    }
    if bg_changed {
        let color = cell.bg_color();
        if cell.is_bg_rgb() {
            sgr.extend([
                48,
                2,
                (color >> 16) & 0xFF,
                (color >> 8) & 0xFF,
                color & 0xFF,
            ]);
        } else if cell.is_bg_palette() {
            if color >= 16 {
                sgr.extend([48, 5, color]);
            } else {
                sgr.push(if color & 8 != 0 {
                    100 + (color & 7)
                } else {
                    40 + (color & 7)
                });
            }
        } else {
            sgr.push(49);
        }
    }
    if flags_changed {
        let toggle = |sgr: &mut Vec<i64>, now: u32, before: u32, on: i64, off: i64| {
            if now != before {
                sgr.push(if now != 0 { on } else { off });
            }
        };
        toggle(&mut sgr, cell.is_inverse(), old.is_inverse(), 7, 27);
        toggle(&mut sgr, cell.is_bold(), old.is_bold(), 1, 22);
        toggle(&mut sgr, cell.is_underline(), old.is_underline(), 4, 24);
        toggle(&mut sgr, cell.is_overline(), old.is_overline(), 53, 55);
        toggle(&mut sgr, cell.is_blink(), old.is_blink(), 5, 25);
        toggle(&mut sgr, cell.is_invisible(), old.is_invisible(), 8, 28);
        toggle(&mut sgr, cell.is_italic(), old.is_italic(), 3, 23);
        toggle(&mut sgr, cell.is_dim(), old.is_dim(), 2, 22);
        toggle(
            &mut sgr,
            cell.is_strikethrough(),
            old.is_strikethrough(),
            9,
            29,
        );
    }
    sgr
}

fn sgr_text(sgr: &[i64]) -> String {
    let parts: Vec<String> = sgr.iter().map(i64::to_string).collect();
    format!("\u{1b}[{}m", parts.join(";"))
}

struct Handler<'a> {
    buffer: &'a Buffer,
    rows: i64,
    all_rows: Vec<String>,
    separators: Vec<String>,
    current_row: String,
    null_cell_count: i64,
    cursor_style: CellData,
    cursor_style_row: i64,
    cursor_style_col: i64,
    background_cell: CellData,
    first_row: i64,
    last_cursor_row: i64,
    last_cursor_col: i64,
    last_content_cursor_row: i64,
    last_content_cursor_col: i64,
}

impl Handler<'_> {
    fn cell(&self, row: i64, col: i64) -> Option<CellData> {
        let line = self.buffer.lines.get(row)?;
        if col < 0 || col >= line.len() {
            return None;
        }
        Some(line.load_cell(col))
    }

    fn row_end(&mut self, row: i64, is_last_row: bool) {
        if self.null_cell_count > 0
            && !equal_bg(&self.cursor_style.attrs, &self.background_cell.attrs)
        {
            self.current_row
                .push_str(&format!("\u{1b}[{}X", self.null_cell_count));
        }
        let mut separator = String::new();
        if !is_last_row {
            if row - self.first_row >= self.rows {
                if let Some(cell) = self.cell(self.cursor_style_row, self.cursor_style_col) {
                    self.background_cell = cell;
                }
            }
            let current = self.buffer.lines.get(row);
            let next = self.buffer.lines.get(row + 1);
            if let (Some(current), Some(next)) = (current, next) {
                if !next.is_wrapped {
                    separator = "\r\n".to_string();
                    self.last_cursor_row = row + 1;
                    self.last_cursor_col = 0;
                } else {
                    let length = current.len();
                    let last = current.load_cell(length - 1);
                    let second = current.load_cell(length - 2);
                    let first = next.load_cell(0);
                    let next_double = first.width() > 1;
                    let mut valid = false;
                    let fits = if first.has_chars() && next_double {
                        self.null_cell_count <= 1
                    } else {
                        self.null_cell_count <= 0
                    };
                    if fits {
                        if (last.has_chars() || last.width() == 0)
                            && equal_bg(&last.attrs, &first.attrs)
                        {
                            valid = true;
                        }
                        if next_double
                            && (second.has_chars() || second.width() == 0)
                            && equal_bg(&last.attrs, &first.attrs)
                            && equal_bg(&second.attrs, &first.attrs)
                        {
                            valid = true;
                        }
                    }
                    if !valid {
                        separator = "-".repeat((self.null_cell_count + 1) as usize);
                        separator.push_str("\u{1b}[1D\u{1b}[1X");
                        if self.null_cell_count > 0 {
                            let n = self.null_cell_count;
                            separator.push_str("\u{1b}[A");
                            separator.push_str(&format!("\u{1b}[{}C", length - n));
                            separator.push_str(&format!("\u{1b}[{n}X"));
                            separator.push_str(&format!("\u{1b}[{}D", length - n));
                            separator.push_str("\u{1b}[B");
                        }
                        self.last_content_cursor_row = row + 1;
                        self.last_content_cursor_col = 0;
                        self.last_cursor_row = row + 1;
                        self.last_cursor_col = 0;
                    }
                }
            }
        }
        self.all_rows.push(std::mem::take(&mut self.current_row));
        self.separators.push(separator);
        self.null_cell_count = 0;
    }

    fn next_cell(&mut self, cell: &CellData, row: i64, col: i64) {
        if cell.width() == 0 {
            return;
        }
        let is_empty = !cell.has_chars();
        let sgr = diff_style(&cell.attrs, &self.cursor_style.attrs);
        let style_changed = if is_empty {
            !equal_bg(&self.cursor_style.attrs, &cell.attrs)
        } else {
            !sgr.is_empty()
        };
        if style_changed {
            if self.null_cell_count > 0 {
                if !equal_bg(&self.cursor_style.attrs, &self.background_cell.attrs) {
                    self.current_row
                        .push_str(&format!("\u{1b}[{}X", self.null_cell_count));
                }
                self.current_row
                    .push_str(&format!("\u{1b}[{}C", self.null_cell_count));
                self.null_cell_count = 0;
            }
            self.last_content_cursor_row = row;
            self.last_cursor_row = row;
            self.last_content_cursor_col = col;
            self.last_cursor_col = col;
            self.current_row.push_str(&sgr_text(&sgr));
            if let Some(loaded) = self.cell(row, col) {
                self.cursor_style = loaded;
                self.cursor_style_row = row;
                self.cursor_style_col = col;
            }
        }
        if is_empty {
            self.null_cell_count += i64::from(cell.width());
        } else {
            if self.null_cell_count > 0 {
                if equal_bg(&self.cursor_style.attrs, &self.background_cell.attrs) {
                    self.current_row
                        .push_str(&format!("\u{1b}[{}C", self.null_cell_count));
                } else {
                    self.current_row
                        .push_str(&format!("\u{1b}[{}X", self.null_cell_count));
                    self.current_row
                        .push_str(&format!("\u{1b}[{}C", self.null_cell_count));
                }
                self.null_cell_count = 0;
            }
            self.current_row.push_str(&cell.chars());
            self.last_content_cursor_row = row;
            self.last_cursor_row = row;
            self.last_content_cursor_col = col + i64::from(cell.width());
            self.last_cursor_col = col + i64::from(cell.width());
        }
    }
}

/// `_serializeBufferByScrollback(terminal, buffer, undefined)`.
fn serialize_buffer(buffer: &Buffer, cols: i64, rows: i64, cur_attr: &AttributeData) -> String {
    let end_row = buffer.lines.len() - 1;
    let start_row = 0;
    let mut handler = Handler {
        buffer,
        rows,
        all_rows: Vec::new(),
        separators: Vec::new(),
        current_row: String::new(),
        null_cell_count: 0,
        cursor_style: CellData::default(),
        cursor_style_row: 0,
        cursor_style_col: 0,
        background_cell: CellData::default(),
        first_row: start_row,
        last_cursor_row: start_row,
        last_cursor_col: 0,
        last_content_cursor_row: start_row,
        last_content_cursor_col: 0,
    };
    for row in start_row..=end_row {
        if let Some(line) = buffer.lines.get(row) {
            let end_col = if row == end_row { cols } else { line.len() };
            for col in 0..end_col {
                if col >= line.len() {
                    continue;
                }
                let cell = line.load_cell(col);
                handler.next_cell(&cell, row, col);
            }
        }
        handler.row_end(row, row == end_row);
    }
    let mut row_end = handler.all_rows.len() as i64;
    if buffer.lines.len() - handler.first_row <= rows {
        row_end = handler.last_content_cursor_row + 1 - handler.first_row;
        handler.last_cursor_col = handler.last_content_cursor_col;
        handler.last_cursor_row = handler.last_content_cursor_row;
    }
    let mut content = String::new();
    for i in 0..row_end.max(0) {
        let i = i as usize;
        if let Some(text) = handler.all_rows.get(i) {
            content.push_str(text);
        }
        if (i as i64) + 1 < row_end {
            if let Some(separator) = handler.separators.get(i) {
                content.push_str(separator);
            }
        }
    }
    let real_row = buffer.ybase + buffer.y;
    let real_col = buffer.x;
    if real_row != handler.last_cursor_row || real_col != handler.last_cursor_col {
        let down = real_row - handler.last_cursor_row;
        if down > 0 {
            content.push_str(&format!("\u{1b}[{down}B"));
        } else if down < 0 {
            content.push_str(&format!("\u{1b}[{}A", -down));
        }
        let right = real_col - handler.last_cursor_col;
        if right > 0 {
            content.push_str(&format!("\u{1b}[{right}C"));
        } else if right < 0 {
            content.push_str(&format!("\u{1b}[{}D", -right));
        }
    }
    let sgr = diff_style(cur_attr, &handler.cursor_style.attrs);
    if !sgr.is_empty() {
        content.push_str(&sgr_text(&sgr));
    }
    content
}

fn serialize_modes(core: &Core) -> String {
    let mut content = String::new();
    let dec = &core.dec;
    if dec.application_cursor_keys {
        content.push_str("\u{1b}[?1h");
    }
    if dec.application_keypad {
        content.push_str("\u{1b}[?66h");
    }
    if dec.bracketed_paste {
        content.push_str("\u{1b}[?2004h");
    }
    if core.insert_mode {
        content.push_str("\u{1b}[4h");
    }
    if dec.origin {
        content.push_str("\u{1b}[?6h");
    }
    if dec.reverse_wraparound {
        content.push_str("\u{1b}[?45h");
    }
    if dec.send_focus {
        content.push_str("\u{1b}[?1004h");
    }
    if !dec.wraparound {
        content.push_str("\u{1b}[?7l");
    }
    match core.mouse {
        MouseProtocol::None => {}
        MouseProtocol::X10 => content.push_str("\u{1b}[?9h"),
        MouseProtocol::Vt200 => content.push_str("\u{1b}[?1000h"),
        MouseProtocol::Drag => content.push_str("\u{1b}[?1002h"),
        MouseProtocol::Any => content.push_str("\u{1b}[?1003h"),
    }
    content
}

/// `serialize()`.
pub fn serialize(core: &Core) -> String {
    let mut content = serialize_buffer(&core.buffers.normal, core.cols, core.rows, &core.cur_attr);
    if core.buffers.alt_active {
        content.push_str("\u{1b}[?1049h\u{1b}[H");
        content.push_str(&serialize_buffer(
            &core.buffers.alt,
            core.cols,
            core.rows,
            &core.cur_attr,
        ));
    }
    content.push_str(&serialize_modes(core));
    content
}
