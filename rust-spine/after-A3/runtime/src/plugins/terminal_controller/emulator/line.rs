//! Cell storage of @xterm/headless 6.0.0: `AttributeData`, `ExtendedAttrs`, `CellData` (src/common/buffer/
//! AttributeData.ts, CellData.ts) and `BufferLine` (BufferLine.ts) with the same bit layout. Each cell is three u32
//! words (content, fg, bg). Like the typed array it ports, a line reads 0 outside its cells and ignores writes there,
//! and its combined-string and extended-attribute maps keep entries the cell words no longer point at.
use std::collections::HashMap;

pub const CODEPOINT_MASK: u32 = 0x1F_FFFF;
pub const IS_COMBINED_MASK: u32 = 0x20_0000;
pub const HAS_CONTENT_MASK: u32 = 0x3F_FFFF;
pub const WIDTH_MASK: u32 = 0xC0_0000;
pub const WIDTH_SHIFT: u32 = 22;

pub const PCOLOR_MASK: u32 = 0xFF;
pub const RGB_MASK: u32 = 0xFF_FFFF;
pub const CM_MASK: u32 = 0x300_0000;
pub const CM_P16: u32 = 0x100_0000;
pub const CM_P256: u32 = 0x200_0000;
pub const CM_RGB: u32 = 0x300_0000;

pub const FG_INVERSE: u32 = 0x400_0000;
pub const FG_BOLD: u32 = 0x800_0000;
pub const FG_UNDERLINE: u32 = 0x1000_0000;
pub const FG_BLINK: u32 = 0x2000_0000;
pub const FG_INVISIBLE: u32 = 0x4000_0000;
pub const FG_STRIKETHROUGH: u32 = 0x8000_0000;

pub const BG_ITALIC: u32 = 0x400_0000;
pub const BG_DIM: u32 = 0x800_0000;
pub const BG_HAS_EXTENDED: u32 = 0x1000_0000;
pub const BG_PROTECTED: u32 = 0x2000_0000;
pub const BG_OVERLINE: u32 = 0x4000_0000;

const EXT_UNDERLINE_STYLE: u32 = 0x1C00_0000;
pub const UNDERLINE_NONE: u32 = 0;
pub const UNDERLINE_SINGLE: u32 = 1;
pub const UNDERLINE_DOUBLE: u32 = 2;
const UNDERLINE_DASHED: u32 = 5;

/// `NULL_CELL_CODE` with `NULL_CELL_WIDTH`: an empty, one-column cell.
pub const NULL_CONTENT: u32 = 1 << WIDTH_SHIFT;

/// `ExtendedAttrs`. Handlers always clone before changing one, so a value copy keeps xterm's sharing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExtendedAttrs {
    ext: u32,
    pub url_id: u32,
}

impl ExtendedAttrs {
    /// A hyperlink shows as dashed underline whatever the stored style.
    pub fn underline_style(&self) -> u32 {
        if self.url_id != 0 {
            return UNDERLINE_DASHED;
        }
        (self.ext & EXT_UNDERLINE_STYLE) >> 26
    }

    pub fn set_underline_style(&mut self, value: u32) {
        self.ext &= !EXT_UNDERLINE_STYLE;
        self.ext |= (value << 26) & EXT_UNDERLINE_STYLE;
    }

    pub fn underline_color(&self) -> u32 {
        self.ext & (CM_MASK | RGB_MASK)
    }

    pub fn set_underline_color(&mut self, value: u32) {
        self.ext &= !(CM_MASK | RGB_MASK);
        self.ext |= value & (CM_MASK | RGB_MASK);
    }

    pub fn is_empty(&self) -> bool {
        self.underline_style() == UNDERLINE_NONE && self.url_id == 0
    }
}

/// `AttributeData`: the flag readers return the masked bits, as xterm's do, because the serializer compares them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AttributeData {
    pub fg: u32,
    pub bg: u32,
    pub extended: ExtendedAttrs,
}

impl AttributeData {
    pub fn is_inverse(&self) -> u32 {
        self.fg & FG_INVERSE
    }
    pub fn is_bold(&self) -> u32 {
        self.fg & FG_BOLD
    }
    pub fn is_underline(&self) -> u32 {
        if self.has_extended_attrs() != 0 && self.extended.underline_style() != UNDERLINE_NONE {
            return 1;
        }
        self.fg & FG_UNDERLINE
    }
    pub fn is_blink(&self) -> u32 {
        self.fg & FG_BLINK
    }
    pub fn is_invisible(&self) -> u32 {
        self.fg & FG_INVISIBLE
    }
    pub fn is_italic(&self) -> u32 {
        self.bg & BG_ITALIC
    }
    pub fn is_dim(&self) -> u32 {
        self.bg & BG_DIM
    }
    pub fn is_strikethrough(&self) -> u32 {
        self.fg & FG_STRIKETHROUGH
    }
    pub fn is_protected(&self) -> u32 {
        self.bg & BG_PROTECTED
    }
    pub fn is_overline(&self) -> u32 {
        self.bg & BG_OVERLINE
    }
    pub fn fg_color_mode(&self) -> u32 {
        self.fg & CM_MASK
    }
    pub fn bg_color_mode(&self) -> u32 {
        self.bg & CM_MASK
    }
    pub fn is_fg_rgb(&self) -> bool {
        self.fg & CM_MASK == CM_RGB
    }
    pub fn is_bg_rgb(&self) -> bool {
        self.bg & CM_MASK == CM_RGB
    }
    pub fn is_fg_palette(&self) -> bool {
        matches!(self.fg & CM_MASK, CM_P16 | CM_P256)
    }
    pub fn is_bg_palette(&self) -> bool {
        matches!(self.bg & CM_MASK, CM_P16 | CM_P256)
    }
    pub fn is_attribute_default(&self) -> bool {
        self.fg == 0 && self.bg == 0
    }
    /// -1 for the default color.
    pub fn fg_color(&self) -> i64 {
        color_of(self.fg)
    }
    pub fn bg_color(&self) -> i64 {
        color_of(self.bg)
    }
    pub fn has_extended_attrs(&self) -> u32 {
        self.bg & BG_HAS_EXTENDED
    }
    pub fn update_extended(&mut self) {
        if self.extended.is_empty() {
            self.bg &= !BG_HAS_EXTENDED;
        } else {
            self.bg |= BG_HAS_EXTENDED;
        }
    }
}

fn color_of(value: u32) -> i64 {
    match value & CM_MASK {
        CM_P16 | CM_P256 => i64::from(value & PCOLOR_MASK),
        CM_RGB => i64::from(value & RGB_MASK),
        _ => -1,
    }
}

/// `CellData`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CellData {
    pub content: u32,
    pub attrs: AttributeData,
    pub combined: String,
}

impl CellData {
    /// `Buffer.getNullCell(attr)`: an empty one-column cell in the given colors.
    pub fn null(attrs: &AttributeData) -> CellData {
        CellData {
            content: NULL_CONTENT,
            attrs: *attrs,
            combined: String::new(),
        }
    }

    pub fn width(&self) -> u32 {
        self.content >> WIDTH_SHIFT
    }

    pub fn chars(&self) -> String {
        if self.content & IS_COMBINED_MASK != 0 {
            return self.combined.clone();
        }
        if self.content & CODEPOINT_MASK != 0 {
            return string_from_code_point(self.content & CODEPOINT_MASK);
        }
        String::new()
    }

    pub fn has_chars(&self) -> bool {
        if self.content & IS_COMBINED_MASK != 0 {
            return !self.combined.is_empty();
        }
        self.content & CODEPOINT_MASK != 0
    }
}

/// `stringFromCodePoint`; a lone surrogate code point becomes U+FFFD, the only place Rust text differs from the
/// JavaScript string.
pub fn string_from_code_point(code_point: u32) -> String {
    char::from_u32(code_point).unwrap_or('\u{FFFD}').to_string()
}

const CELL_SIZE: i64 = 3;
const CONTENT: i64 = 0;
const FG: i64 = 1;
const BG: i64 = 2;

/// `BufferLine`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BufferLine {
    data: Vec<u32>,
    combined: HashMap<i64, String>,
    extended: HashMap<i64, ExtendedAttrs>,
    pub is_wrapped: bool,
}

impl BufferLine {
    pub fn new(cols: usize, fill: &CellData, is_wrapped: bool) -> BufferLine {
        let mut line = BufferLine {
            data: vec![0; cols * 3],
            combined: HashMap::new(),
            extended: HashMap::new(),
            is_wrapped,
        };
        for index in 0..cols as i64 {
            line.set_cell(index, fill);
        }
        line
    }

    pub fn len(&self) -> i64 {
        self.data.len() as i64 / CELL_SIZE
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    fn word(&self, at: i64) -> u32 {
        if at < 0 {
            return 0;
        }
        self.data.get(at as usize).copied().unwrap_or(0)
    }

    fn set_word(&mut self, at: i64, value: u32) {
        if at < 0 {
            return;
        }
        if let Some(slot) = self.data.get_mut(at as usize) {
            *slot = value;
        }
    }

    pub fn content(&self, index: i64) -> u32 {
        self.word(index * CELL_SIZE + CONTENT)
    }

    pub fn width(&self, index: i64) -> u32 {
        self.content(index) >> WIDTH_SHIFT
    }

    pub fn has_width(&self, index: i64) -> u32 {
        self.content(index) & WIDTH_MASK
    }

    pub fn fg(&self, index: i64) -> u32 {
        self.word(index * CELL_SIZE + FG)
    }

    pub fn bg(&self, index: i64) -> u32 {
        self.word(index * CELL_SIZE + BG)
    }

    pub fn has_content(&self, index: i64) -> u32 {
        self.content(index) & HAS_CONTENT_MASK
    }

    pub fn is_protected(&self, index: i64) -> u32 {
        self.bg(index) & BG_PROTECTED
    }

    /// `getString`.
    pub fn string_at(&self, index: i64) -> String {
        let content = self.content(index);
        if content & IS_COMBINED_MASK != 0 {
            return self.combined.get(&index).cloned().unwrap_or_default();
        }
        if content & CODEPOINT_MASK != 0 {
            return string_from_code_point(content & CODEPOINT_MASK);
        }
        String::new()
    }

    /// `loadCell` into a fresh value.
    pub fn load_cell(&self, index: i64) -> CellData {
        let content = self.content(index);
        let fg = self.fg(index);
        let bg = self.bg(index);
        let combined = if content & IS_COMBINED_MASK != 0 {
            self.combined.get(&index).cloned().unwrap_or_default()
        } else {
            String::new()
        };
        let extended = if bg & BG_HAS_EXTENDED != 0 {
            self.extended.get(&index).copied().unwrap_or_default()
        } else {
            ExtendedAttrs::default()
        };
        CellData {
            content,
            attrs: AttributeData { fg, bg, extended },
            combined,
        }
    }

    pub fn set_cell(&mut self, index: i64, cell: &CellData) {
        if cell.content & IS_COMBINED_MASK != 0 {
            self.combined.insert(index, cell.combined.clone());
        }
        if cell.attrs.bg & BG_HAS_EXTENDED != 0 {
            self.extended.insert(index, cell.attrs.extended);
        }
        self.set_word(index * CELL_SIZE + CONTENT, cell.content);
        self.set_word(index * CELL_SIZE + FG, cell.attrs.fg);
        self.set_word(index * CELL_SIZE + BG, cell.attrs.bg);
    }

    pub fn set_cell_from_codepoint(
        &mut self,
        index: i64,
        code_point: u32,
        width: u32,
        attrs: &AttributeData,
    ) {
        if attrs.bg & BG_HAS_EXTENDED != 0 {
            self.extended.insert(index, attrs.extended);
        }
        self.set_word(
            index * CELL_SIZE + CONTENT,
            code_point | (width << WIDTH_SHIFT),
        );
        self.set_word(index * CELL_SIZE + FG, attrs.fg);
        self.set_word(index * CELL_SIZE + BG, attrs.bg);
    }

    /// `addCodepointToCell`: a joining code point extends the cell's text; a nonzero width replaces the cell's width.
    pub fn add_codepoint_to_cell(&mut self, index: i64, code_point: u32, width: u32) {
        let mut content = self.content(index);
        if content & IS_COMBINED_MASK != 0 {
            self.combined
                .entry(index)
                .or_default()
                .push_str(&string_from_code_point(code_point));
        } else if content & CODEPOINT_MASK != 0 {
            let mut text = string_from_code_point(content & CODEPOINT_MASK);
            text.push_str(&string_from_code_point(code_point));
            self.combined.insert(index, text);
            content &= !CODEPOINT_MASK;
            content |= IS_COMBINED_MASK;
        } else {
            content = code_point | (1 << WIDTH_SHIFT);
        }
        if width != 0 {
            content &= !WIDTH_MASK;
            content |= width << WIDTH_SHIFT;
        }
        self.set_word(index * CELL_SIZE + CONTENT, content);
    }

    pub fn insert_cells(&mut self, pos: i64, n: i64, fill: &CellData) {
        let length = self.len();
        if length == 0 {
            return;
        }
        let pos = pos % length;
        if pos != 0 && self.width(pos - 1) == 2 {
            self.set_cell_from_codepoint(pos - 1, 0, 1, &fill.attrs);
        }
        if n < length - pos {
            let mut i = length - pos - n - 1;
            while i >= 0 {
                let cell = self.load_cell(pos + i);
                self.set_cell(pos + n + i, &cell);
                i -= 1;
            }
            for i in 0..n {
                self.set_cell(pos + i, fill);
            }
        } else {
            for i in pos..length {
                self.set_cell(i, fill);
            }
        }
        if self.width(length - 1) == 2 {
            self.set_cell_from_codepoint(length - 1, 0, 1, &fill.attrs);
        }
    }

    pub fn delete_cells(&mut self, pos: i64, n: i64, fill: &CellData) {
        let length = self.len();
        if length == 0 {
            return;
        }
        let pos = pos % length;
        if n < length - pos {
            for i in 0..length - pos - n {
                let cell = self.load_cell(pos + n + i);
                self.set_cell(pos + i, &cell);
            }
            for i in length - n..length {
                self.set_cell(i, fill);
            }
        } else {
            for i in pos..length {
                self.set_cell(i, fill);
            }
        }
        if pos != 0 && self.width(pos - 1) == 2 {
            self.set_cell_from_codepoint(pos - 1, 0, 1, &fill.attrs);
        }
        if self.width(pos) == 0 && self.has_content(pos) == 0 {
            self.set_cell_from_codepoint(pos, 0, 1, &fill.attrs);
        }
    }

    pub fn replace_cells(
        &mut self,
        mut start: i64,
        end: i64,
        fill: &CellData,
        respect_protect: bool,
    ) {
        let length = self.len();
        if respect_protect {
            if start != 0 && self.width(start - 1) == 2 && self.is_protected(start - 1) == 0 {
                self.set_cell_from_codepoint(start - 1, 0, 1, &fill.attrs);
            }
            if end < length && self.width(end - 1) == 2 && self.is_protected(end) == 0 {
                self.set_cell_from_codepoint(end, 0, 1, &fill.attrs);
            }
            while start < end && start < length {
                if self.is_protected(start) == 0 {
                    self.set_cell(start, fill);
                }
                start += 1;
            }
            return;
        }
        if start != 0 && self.width(start - 1) == 2 {
            self.set_cell_from_codepoint(start - 1, 0, 1, &fill.attrs);
        }
        if end < length && self.width(end - 1) == 2 {
            self.set_cell_from_codepoint(end, 0, 1, &fill.attrs);
        }
        while start < end && start < length {
            self.set_cell(start, fill);
            start += 1;
        }
    }

    /// `resize`; the memory-cleanup hint it returns is not ported.
    pub fn resize(&mut self, cols: i64, fill: &CellData) {
        let length = self.len();
        if cols == length {
            return;
        }
        let cols = cols.max(0);
        if cols > length {
            self.data.resize(cols as usize * 3, 0);
            for i in length..cols {
                self.set_cell(i, fill);
            }
        } else {
            self.data.truncate(cols as usize * 3);
            self.combined.retain(|key, _| *key < cols);
            self.extended.retain(|key, _| *key < cols);
        }
    }

    pub fn fill(&mut self, fill: &CellData, respect_protect: bool) {
        let length = self.len();
        if respect_protect {
            for i in 0..length {
                if self.is_protected(i) == 0 {
                    self.set_cell(i, fill);
                }
            }
            return;
        }
        self.combined.clear();
        self.extended.clear();
        for i in 0..length {
            self.set_cell(i, fill);
        }
    }

    /// `copyFrom`.
    pub fn copy_from(&mut self, line: &BufferLine) {
        self.clone_from(line);
    }

    pub fn trimmed_length(&self) -> i64 {
        let mut i = self.len() - 1;
        while i >= 0 {
            let content = self.content(i);
            if content & HAS_CONTENT_MASK != 0 {
                return i + i64::from(content >> WIDTH_SHIFT);
            }
            i -= 1;
        }
        0
    }

    /// `copyCellsFrom`; `src` None copies within this line, reading cells as the loop overwrites them, like xterm.
    pub fn copy_cells_from(
        &mut self,
        src: Option<&BufferLine>,
        src_col: i64,
        dest_col: i64,
        length: i64,
        reverse: bool,
    ) {
        let order: Vec<i64> = if reverse {
            (0..length.max(0)).rev().collect()
        } else {
            (0..length.max(0)).collect()
        };
        for cell in order {
            for i in 0..CELL_SIZE {
                let at = (src_col + cell) * CELL_SIZE + i;
                let value = match src {
                    Some(line) => line.word(at),
                    None => self.word(at),
                };
                self.set_word((dest_col + cell) * CELL_SIZE + i, value);
            }
            let bg_at = (src_col + cell) * CELL_SIZE + BG;
            let bg = match src {
                Some(line) => line.word(bg_at),
                None => self.word(bg_at),
            };
            if bg & BG_HAS_EXTENDED != 0 {
                let ext = match src {
                    Some(line) => line.extended.get(&(src_col + cell)).copied(),
                    None => self.extended.get(&(src_col + cell)).copied(),
                };
                match ext {
                    Some(ext) => {
                        self.extended.insert(dest_col + cell, ext);
                    }
                    None => {
                        self.extended.remove(&(dest_col + cell));
                    }
                }
            }
        }
        let mut keys: Vec<i64> = match src {
            Some(line) => line.combined.keys().copied().collect(),
            None => self.combined.keys().copied().collect(),
        };
        keys.sort_by_key(|key| (*key < 0, *key));
        for key in keys {
            if key >= src_col {
                let text = match src {
                    Some(line) => line.combined.get(&key).cloned(),
                    None => self.combined.get(&key).cloned(),
                };
                if let Some(text) = text {
                    self.combined.insert(key - src_col + dest_col, text);
                }
            }
        }
    }

    /// `translateToString`: empty cells read as a space and every cell advances at least one column.
    pub fn translate_to_string(
        &self,
        trim_right: bool,
        start_col: Option<i64>,
        end_col: Option<i64>,
    ) -> String {
        let mut start = start_col.unwrap_or(0);
        let mut end = end_col.unwrap_or(self.len());
        if trim_right {
            end = end.min(self.trimmed_length());
        }
        let mut result = String::new();
        while start < end {
            let content = self.content(start);
            let cp = content & CODEPOINT_MASK;
            if content & IS_COMBINED_MASK != 0 {
                if let Some(text) = self.combined.get(&start) {
                    result.push_str(text);
                }
            } else if cp != 0 {
                result.push_str(&string_from_code_point(cp));
            } else {
                result.push(' ');
            }
            let width = i64::from(content >> WIDTH_SHIFT);
            start += if width == 0 { 1 } else { width };
        }
        result
    }
}
