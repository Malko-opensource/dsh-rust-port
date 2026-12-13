//! `Buffer`, `BufferSet` and the reflow helpers of @xterm/headless 6.0.0 (src/common/buffer/Buffer.ts, BufferSet.ts,
//! BufferReflow.ts). Reflow runs on the normal buffer only (it alone has scrollback); the alternate buffer keeps its
//! old line width when the terminal narrows, as in xterm.
use std::collections::{HashMap, HashSet};

use super::charsets::Charset;
use super::line::{AttributeData, BufferLine, CellData};
use super::list::{CircularList, MarkerEntry};

const MAX_BUFFER_SIZE: i64 = 4_294_967_295;
const TAB_STOP_WIDTH: i64 = 8;

#[derive(Clone, Debug)]
pub struct Buffer {
    pub lines: CircularList,
    pub ydisp: i64,
    pub ybase: i64,
    pub y: i64,
    pub x: i64,
    pub scroll_top: i64,
    pub scroll_bottom: i64,
    pub tabs: HashSet<i64>,
    pub saved_x: i64,
    pub saved_y: i64,
    pub saved_fg: u32,
    pub saved_bg: u32,
    pub saved_charset: Option<Charset>,
    has_scrollback: bool,
    cols: i64,
    rows: i64,
    scrollback: i64,
}

fn null_cell() -> CellData {
    CellData::null(&AttributeData::default())
}

impl Buffer {
    pub fn new(has_scrollback: bool, cols: i64, rows: i64, scrollback: i64) -> Buffer {
        let mut buffer = Buffer {
            lines: CircularList::new(1),
            ydisp: 0,
            ybase: 0,
            y: 0,
            x: 0,
            scroll_top: 0,
            scroll_bottom: rows - 1,
            tabs: HashSet::new(),
            saved_x: 0,
            saved_y: 0,
            saved_fg: 0,
            saved_bg: 0,
            saved_charset: None,
            has_scrollback,
            cols,
            rows,
            scrollback,
        };
        buffer.lines = CircularList::new(buffer.correct_length(rows));
        buffer.setup_tab_stops(None);
        buffer
    }

    fn correct_length(&self, rows: i64) -> i64 {
        if !self.has_scrollback {
            return rows;
        }
        (rows + self.scrollback).min(MAX_BUFFER_SIZE)
    }

    /// `getBlankLine`, in the Buffer service's current width.
    pub fn blank_line(attr: &AttributeData, cols: i64, is_wrapped: bool) -> BufferLine {
        BufferLine::new(cols.max(0) as usize, &CellData::null(attr), is_wrapped)
    }

    pub fn fill_viewport_rows(&mut self, attr: Option<&AttributeData>, cols: i64) {
        if self.lines.is_empty() {
            let attr = attr.copied().unwrap_or_default();
            for _ in 0..self.rows {
                self.lines.push(Buffer::blank_line(&attr, cols, false));
            }
        }
    }

    /// `clear`: a fresh line list; markers still listening to the old one are returned (frozen, not disposed).
    pub fn clear(&mut self) -> Vec<MarkerEntry> {
        self.ydisp = 0;
        self.ybase = 0;
        self.y = 0;
        self.x = 0;
        let fresh = CircularList::new(self.correct_length(self.rows));
        let old = std::mem::replace(&mut self.lines, fresh);
        self.scroll_top = 0;
        self.scroll_bottom = self.rows - 1;
        self.setup_tab_stops(None);
        old.markers
    }

    pub fn resize(&mut self, new_cols: i64, new_rows: i64) {
        let null = null_cell();
        let new_max = self.correct_length(new_rows);
        if new_max > self.lines.max_length() {
            self.lines.set_max_length(new_max);
        }
        if self.lines.len() > 0 {
            if self.cols < new_cols {
                for i in 0..self.lines.len() {
                    if let Some(line) = self.lines.get_mut(i) {
                        line.resize(new_cols, &null);
                    }
                }
            }
            let mut add_to_y = 0;
            if self.rows < new_rows {
                for _ in self.rows..new_rows {
                    if self.lines.len() < new_rows + self.ybase {
                        if self.ybase > 0 && self.lines.len() <= self.ybase + self.y + add_to_y + 1
                        {
                            self.ybase -= 1;
                            add_to_y += 1;
                            if self.ydisp > 0 {
                                self.ydisp -= 1;
                            }
                        } else {
                            self.lines.push(BufferLine::new(
                                new_cols.max(0) as usize,
                                &null,
                                false,
                            ));
                        }
                    }
                }
            } else {
                let mut row = self.rows;
                while row > new_rows {
                    if self.lines.len() > new_rows + self.ybase {
                        if self.lines.len() > self.ybase + self.y + 1 {
                            self.lines.pop();
                        } else {
                            self.ybase += 1;
                            self.ydisp += 1;
                        }
                    }
                    row -= 1;
                }
            }
            if new_max < self.lines.max_length() {
                let amount = self.lines.len() - new_max;
                if amount > 0 {
                    self.lines.trim_start(amount);
                    self.ybase = (self.ybase - amount).max(0);
                    self.ydisp = (self.ydisp - amount).max(0);
                    self.saved_y = (self.saved_y - amount).max(0);
                }
                self.lines.set_max_length(new_max);
            }
            self.x = self.x.min(new_cols - 1);
            self.y = self.y.min(new_rows - 1);
            if add_to_y != 0 {
                self.y += add_to_y;
            }
            self.saved_x = self.saved_x.min(new_cols - 1);
            self.scroll_top = 0;
        }
        self.scroll_bottom = new_rows - 1;
        if self.has_scrollback {
            self.reflow(new_cols, new_rows);
            if self.cols > new_cols {
                for i in 0..self.lines.len() {
                    if let Some(line) = self.lines.get_mut(i) {
                        line.resize(new_cols, &null);
                    }
                }
            }
        }
        self.cols = new_cols;
        self.rows = new_rows;
    }

    fn reflow(&mut self, new_cols: i64, new_rows: i64) {
        if self.cols == new_cols {
            return;
        }
        if new_cols > self.cols {
            self.reflow_larger(new_cols, new_rows);
        } else {
            self.reflow_smaller(new_cols, new_rows);
        }
    }

    fn reflow_larger(&mut self, new_cols: i64, new_rows: i64) {
        let to_remove = lines_to_remove(&mut self.lines, self.cols, new_cols, self.ybase + self.y);
        if !to_remove.is_empty() {
            let (layout, removed) = new_layout(&mut self.lines, &to_remove);
            let mut taken = self.lines.take_all();
            for (k, &index) in layout.iter().enumerate() {
                let line = taken.get_mut(index as usize).and_then(Option::take);
                self.lines.set(k as i64, line);
            }
            self.lines.set_len(layout.len() as i64);
            self.reflow_larger_adjust_viewport(new_cols, new_rows, removed);
        }
    }

    fn reflow_larger_adjust_viewport(&mut self, new_cols: i64, new_rows: i64, count_removed: i64) {
        let null = null_cell();
        for _ in 0..count_removed {
            if self.ybase == 0 {
                if self.y > 0 {
                    self.y -= 1;
                }
                if self.lines.len() < new_rows {
                    self.lines
                        .push(BufferLine::new(new_cols.max(0) as usize, &null, false));
                }
            } else {
                if self.ydisp == self.ybase {
                    self.ydisp -= 1;
                }
                self.ybase -= 1;
            }
        }
        self.saved_y = (self.saved_y - count_removed).max(0);
    }

    fn reflow_smaller(&mut self, new_cols: i64, new_rows: i64) {
        let null = null_cell();
        let mut to_insert: Vec<(i64, Vec<BufferLine>)> = Vec::new();
        let mut count_to_insert = 0i64;
        let mut row = self.lines.len() - 1;
        while row >= 0 {
            let Some(next) = self.lines.get(row) else {
                row -= 1;
                continue;
            };
            if !next.is_wrapped && next.trimmed_length() <= new_cols {
                row -= 1;
                continue;
            }
            let mut indices = vec![row];
            while self.lines.get(row).is_some_and(|line| line.is_wrapped) && row > 0 {
                row -= 1;
                indices.insert(0, row);
            }
            let absolute_y = self.ybase + self.y;
            if absolute_y >= row && absolute_y < row + indices.len() as i64 {
                row -= 1;
                continue;
            }
            let mut wrapped: Vec<BufferLine> = indices
                .iter()
                .map(|&i| {
                    self.lines
                        .get(i)
                        .cloned()
                        .unwrap_or_else(|| Buffer::blank_line(&AttributeData::default(), 0, false))
                })
                .collect();
            let original_count = wrapped.len() as i64;
            let last_line_length = wrapped[wrapped.len() - 1].trimmed_length();
            let dest_lengths = smaller_new_line_lengths(&wrapped, self.cols, new_cols);
            let lines_to_add = dest_lengths.len() as i64 - original_count;
            let trimmed_lines = if self.ybase == 0 && self.y != self.lines.len() - 1 {
                (self.y - self.lines.max_length() + lines_to_add).max(0)
            } else {
                (self.lines.len() - self.lines.max_length() + lines_to_add).max(0)
            };
            for _ in 0..lines_to_add.max(0) {
                wrapped.push(Buffer::blank_line(
                    &AttributeData::default(),
                    new_cols,
                    true,
                ));
            }
            let mut dest_index = dest_lengths.len() as i64 - 1;
            let mut dest_col = length_at(&dest_lengths, dest_index);
            if dest_col == Some(0) {
                dest_index -= 1;
                dest_col = length_at(&dest_lengths, dest_index);
            }
            let mut src_index = wrapped.len() as i64 - lines_to_add - 1;
            let mut src_col = last_line_length;
            while src_index >= 0 {
                let Some(dest) = dest_col else { break };
                let cells = src_col.min(dest);
                if dest_index < 0 || dest_index >= wrapped.len() as i64 {
                    break;
                }
                copy_between(
                    &mut wrapped,
                    dest_index as usize,
                    src_index as usize,
                    src_col - cells,
                    dest - cells,
                    cells,
                    true,
                );
                let dest_after = dest - cells;
                if dest_after == 0 {
                    dest_index -= 1;
                    dest_col = length_at(&dest_lengths, dest_index);
                } else {
                    dest_col = Some(dest_after);
                }
                src_col -= cells;
                if src_col == 0 {
                    src_index -= 1;
                    src_col =
                        wrapped_line_trimmed_length(&wrapped, src_index.max(0) as usize, self.cols);
                }
            }
            for (i, line) in wrapped.iter_mut().enumerate() {
                if let Some(&length) = dest_lengths.get(i) {
                    if length < new_cols {
                        line.set_cell(length, &null);
                    }
                }
            }
            let added = wrapped.split_off(original_count as usize);
            for (k, line) in wrapped.into_iter().enumerate() {
                self.lines.set(indices[k], Some(line));
            }
            if !added.is_empty() {
                to_insert.push((row + original_count + count_to_insert, added));
                count_to_insert += lines_to_add;
            }
            let mut adjustments = lines_to_add - trimmed_lines;
            while adjustments > 0 {
                adjustments -= 1;
                if self.ybase == 0 {
                    if self.y < new_rows - 1 {
                        self.y += 1;
                        self.lines.pop();
                    } else {
                        self.ybase += 1;
                        self.ydisp += 1;
                    }
                } else if self.ybase
                    < self
                        .lines
                        .max_length()
                        .min(self.lines.len() + count_to_insert)
                        - new_rows
                {
                    if self.ybase == self.ydisp {
                        self.ydisp += 1;
                    }
                    self.ybase += 1;
                }
            }
            self.saved_y = (self.saved_y + lines_to_add).min(self.ybase + new_rows - 1);
            row -= 1;
        }
        if !to_insert.is_empty() {
            let original_length = self.lines.len();
            let mut original = self.lines.take_all();
            let mut original_index = original_length - 1;
            let max = self.lines.max_length();
            self.lines
                .set_len(max.min(original_length + count_to_insert));
            let mut pending = to_insert.into_iter();
            let mut next = pending.next();
            let mut inserted = 0i64;
            let mut events: Vec<(i64, i64)> = Vec::new();
            let mut i = (max - 1).min(original_length + count_to_insert - 1);
            while i >= 0 {
                let insert_here = next
                    .as_ref()
                    .is_some_and(|(start, _)| *start > original_index + inserted);
                if insert_here {
                    let (_, lines) = next.take().unwrap_or_default();
                    let amount = lines.len() as i64;
                    for line in lines.into_iter().rev() {
                        self.lines.set(i, Some(line));
                        i -= 1;
                    }
                    i += 1;
                    events.push((original_index + 1, amount));
                    inserted += amount;
                    next = pending.next();
                } else {
                    let line = if original_index >= 0 {
                        original
                            .get_mut(original_index as usize)
                            .and_then(Option::take)
                    } else {
                        None
                    };
                    self.lines.set(i, line);
                    original_index -= 1;
                }
                i -= 1;
            }
            let mut emitted = 0;
            for (index, amount) in events.into_iter().rev() {
                self.lines.on_insert(index + emitted, amount);
                emitted += amount;
            }
            let trim = (original_length + count_to_insert - max).max(0);
            if trim > 0 {
                self.lines.on_trim(trim);
            }
        }
    }

    /// `setupTabStops`.
    pub fn setup_tab_stops(&mut self, from: Option<i64>) {
        let mut i = match from {
            Some(i) => {
                if self.tabs.contains(&i) {
                    i
                } else {
                    self.prev_stop(Some(i))
                }
            }
            None => {
                self.tabs.clear();
                0
            }
        };
        while i < self.cols {
            self.tabs.insert(i);
            i += TAB_STOP_WIDTH;
        }
    }

    pub fn prev_stop(&self, x: Option<i64>) -> i64 {
        let mut x = x.unwrap_or(self.x);
        loop {
            x -= 1;
            if self.tabs.contains(&x) || x <= 0 {
                break;
            }
        }
        if x >= self.cols {
            self.cols - 1
        } else {
            x.max(0)
        }
    }

    pub fn next_stop(&self, x: Option<i64>) -> i64 {
        let mut x = x.unwrap_or(self.x);
        loop {
            x += 1;
            if self.tabs.contains(&x) || x >= self.cols {
                break;
            }
        }
        if x >= self.cols {
            self.cols - 1
        } else {
            x.max(0)
        }
    }
}

fn length_at(lengths: &[i64], index: i64) -> Option<i64> {
    if index < 0 {
        return None;
    }
    lengths.get(index as usize).copied()
}

/// Copy cells between two lines of one wrapped group; the same index copies within the line.
fn copy_between(
    lines: &mut [BufferLine],
    dest: usize,
    src: usize,
    src_col: i64,
    dest_col: i64,
    length: i64,
    reverse: bool,
) {
    if src >= lines.len() || dest >= lines.len() {
        return;
    }
    if dest == src {
        lines[dest].copy_cells_from(None, src_col, dest_col, length, reverse);
    } else {
        let source = lines[src].clone();
        lines[dest].copy_cells_from(Some(&source), src_col, dest_col, length, reverse);
    }
}

/// `getWrappedLineTrimmedLength`.
fn wrapped_line_trimmed_length(lines: &[BufferLine], i: usize, cols: i64) -> i64 {
    if i + 1 >= lines.len() {
        return lines.get(i).map_or(0, BufferLine::trimmed_length);
    }
    let ends_in_null = lines[i].has_content(cols - 1) == 0 && lines[i].width(cols - 1) == 1;
    let following_starts_with_wide = lines[i + 1].width(0) == 2;
    if ends_in_null && following_starts_with_wide {
        return cols - 1;
    }
    cols
}

/// `reflowSmallerGetNewLineLengths`.
fn smaller_new_line_lengths(lines: &[BufferLine], old_cols: i64, new_cols: i64) -> Vec<i64> {
    let mut lengths = Vec::new();
    let needed: i64 = (0..lines.len())
        .map(|i| wrapped_line_trimmed_length(lines, i, old_cols))
        .sum();
    let mut src_col = 0;
    let mut src_line = 0usize;
    let mut available = 0;
    while available < needed {
        if needed - available < new_cols {
            lengths.push(needed - available);
            break;
        }
        src_col += new_cols;
        let old_trimmed = wrapped_line_trimmed_length(lines, src_line, old_cols);
        if src_col > old_trimmed {
            src_col -= old_trimmed;
            src_line += 1;
        }
        let ends_with_wide = lines
            .get(src_line)
            .is_some_and(|line| line.width(src_col - 1) == 2);
        if ends_with_wide {
            src_col -= 1;
        }
        let length = if ends_with_wide {
            new_cols - 1
        } else {
            new_cols
        };
        lengths.push(length);
        available += length;
    }
    lengths
}

/// `reflowLargerGetLinesToRemove`, rewrapping each group in place; returns (index, count) pairs flattened.
fn lines_to_remove(
    lines: &mut CircularList,
    old_cols: i64,
    new_cols: i64,
    buffer_absolute_y: i64,
) -> Vec<i64> {
    let null = null_cell();
    let mut to_remove = Vec::new();
    let mut y = 0;
    while y < lines.len() - 1 {
        let mut i = y + 1;
        if !lines.get(i).is_some_and(|line| line.is_wrapped) {
            y += 1;
            continue;
        }
        let mut indices = vec![y];
        while i < lines.len() && lines.get(i).is_some_and(|line| line.is_wrapped) {
            indices.push(i);
            i += 1;
        }
        if buffer_absolute_y >= y && buffer_absolute_y < i {
            y += indices.len() as i64 - 1;
            y += 1;
            continue;
        }
        let mut wrapped: Vec<BufferLine> = indices
            .iter()
            .filter_map(|&k| lines.get(k).cloned())
            .collect();
        let mut dest_index = 0usize;
        let mut dest_col = wrapped_line_trimmed_length(&wrapped, dest_index, old_cols);
        let mut src_index = 1usize;
        let mut src_col = 0;
        while src_index < wrapped.len() {
            let src_trimmed = wrapped_line_trimmed_length(&wrapped, src_index, old_cols);
            let src_remaining = src_trimmed - src_col;
            let dest_remaining = new_cols - dest_col;
            let cells = src_remaining.min(dest_remaining);
            copy_between(
                &mut wrapped,
                dest_index,
                src_index,
                src_col,
                dest_col,
                cells,
                false,
            );
            dest_col += cells;
            if dest_col == new_cols {
                dest_index += 1;
                dest_col = 0;
            }
            src_col += cells;
            if src_col == src_trimmed {
                src_index += 1;
                src_col = 0;
            }
            if dest_col == 0 && dest_index != 0 && wrapped[dest_index - 1].width(new_cols - 1) == 2
            {
                copy_between(
                    &mut wrapped,
                    dest_index,
                    dest_index - 1,
                    new_cols - 1,
                    dest_col,
                    1,
                    false,
                );
                dest_col += 1;
                wrapped[dest_index - 1].set_cell(new_cols - 1, &null);
            }
        }
        if let Some(line) = wrapped.get_mut(dest_index) {
            line.replace_cells(dest_col, new_cols, &null, false);
        }
        let mut count = 0i64;
        let mut k = wrapped.len() - 1;
        while k > 0 {
            if k > dest_index || wrapped[k].trimmed_length() == 0 {
                count += 1;
            } else {
                break;
            }
            k -= 1;
        }
        if count > 0 {
            to_remove.push(y + wrapped.len() as i64 - count);
            to_remove.push(count);
        }
        let group = wrapped.len() as i64;
        for (k, line) in wrapped.into_iter().enumerate() {
            lines.set(indices[k], Some(line));
        }
        y += group - 1;
        y += 1;
    }
    to_remove
}

/// `reflowLargerCreateNewLayout`: the kept indices, firing a delete per removed run.
fn new_layout(lines: &mut CircularList, to_remove: &[i64]) -> (Vec<i64>, i64) {
    let mut layout = Vec::new();
    let mut next_index = 0usize;
    let mut next_start = to_remove.first().copied();
    let mut removed = 0;
    let mut i = 0;
    while i < lines.len() {
        if next_start == Some(i) {
            next_index += 1;
            let count = to_remove.get(next_index).copied().unwrap_or(0);
            lines.on_delete(i - removed, count);
            i += count - 1;
            removed += count;
            next_index += 1;
            next_start = to_remove.get(next_index).copied();
        } else {
            layout.push(i);
        }
        i += 1;
    }
    (layout, removed)
}

/// `BufferSet` with the marker table: markers whose list was replaced (`reset`, `clear`) stay readable, frozen.
#[derive(Clone, Debug)]
pub struct BufferSet {
    pub normal: Buffer,
    pub alt: Buffer,
    pub alt_active: bool,
    retired: HashMap<u64, i64>,
}

impl BufferSet {
    pub fn new(cols: i64, rows: i64, scrollback: i64) -> BufferSet {
        let mut set = BufferSet {
            normal: Buffer::new(true, cols, rows, scrollback),
            alt: Buffer::new(false, cols, rows, scrollback),
            alt_active: false,
            retired: HashMap::new(),
        };
        set.normal.fill_viewport_rows(None, cols);
        set.setup_tab_stops(None);
        set
    }

    pub fn reset(&mut self, cols: i64, rows: i64, scrollback: i64) {
        let retired = std::mem::take(&mut self.retired);
        let mut fresh = BufferSet::new(cols, rows, scrollback);
        fresh.retired = retired;
        for marker in self
            .normal
            .lines
            .markers
            .iter()
            .chain(self.alt.lines.markers.iter())
        {
            fresh.retired.insert(marker.id, marker.line);
        }
        *self = fresh;
    }

    pub fn active(&self) -> &Buffer {
        if self.alt_active {
            &self.alt
        } else {
            &self.normal
        }
    }

    pub fn active_mut(&mut self) -> &mut Buffer {
        if self.alt_active {
            &mut self.alt
        } else {
            &mut self.normal
        }
    }

    pub fn activate_normal(&mut self) {
        if !self.alt_active {
            return;
        }
        self.normal.x = self.alt.x;
        self.normal.y = self.alt.y;
        self.alt.lines.markers.clear();
        for marker in self.alt.clear() {
            self.retired.insert(marker.id, marker.line);
        }
        self.alt_active = false;
    }

    pub fn activate_alt(&mut self, fill: &AttributeData, cols: i64) {
        if self.alt_active {
            return;
        }
        self.alt.fill_viewport_rows(Some(fill), cols);
        self.alt.x = self.normal.x;
        self.alt.y = self.normal.y;
        self.alt_active = true;
    }

    pub fn resize(&mut self, cols: i64, rows: i64) {
        self.normal.resize(cols, rows);
        self.alt.resize(cols, rows);
        self.setup_tab_stops(Some(cols));
    }

    pub fn setup_tab_stops(&mut self, from: Option<i64>) {
        self.normal.setup_tab_stops(from);
        self.alt.setup_tab_stops(from);
    }

    /// (line, disposed) of a marker; unknown ids read as disposed at line -1.
    pub fn marker(&self, id: u64) -> (i64, bool) {
        if let Some(line) = self
            .normal
            .lines
            .marker_line(id)
            .or_else(|| self.alt.lines.marker_line(id))
        {
            return (line, false);
        }
        match self.retired.get(&id) {
            Some(&line) => (line, false),
            None => (-1, true),
        }
    }

    pub fn dispose_marker(&mut self, id: u64) {
        if !self.normal.lines.dispose_marker(id) && !self.alt.lines.dispose_marker(id) {
            self.retired.remove(&id);
        }
    }
}
