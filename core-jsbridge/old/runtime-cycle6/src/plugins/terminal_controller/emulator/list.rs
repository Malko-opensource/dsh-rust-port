//! `CircularList` of @xterm/headless 6.0.0 (src/common/CircularList.ts) together with the markers that listen to it
//! (`Buffer.addMarker`, src/common/buffer/Marker.ts). Indices are cyclic over the backing slots exactly as in xterm,
//! including reads past `length`, which see whatever slot is there. Where xterm leaves a second reference to a moved
//! line in a slot past `length`, this list leaves the slot empty: only such stale reads can tell the two apart.
use super::line::BufferLine;

/// A live marker: `Marker.line`. Disposed markers are dropped, so an unknown id reads as disposed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarkerEntry {
    pub id: u64,
    pub line: i64,
}

#[derive(Clone, Debug)]
pub struct CircularList {
    array: Vec<Option<BufferLine>>,
    start: i64,
    length: i64,
    max_length: i64,
    /// Live markers in registration order (`Buffer.markers`).
    pub markers: Vec<MarkerEntry>,
}

impl CircularList {
    pub fn new(max_length: i64) -> CircularList {
        let max_length = max_length.max(1);
        CircularList {
            array: vec![None; max_length as usize],
            start: 0,
            length: 0,
            max_length,
            markers: Vec::new(),
        }
    }

    pub fn max_length(&self) -> i64 {
        self.max_length
    }

    /// The `maxLength` setter: keeps the first `min(new, length)` lines and leaves `length` as it was.
    pub fn set_max_length(&mut self, new_max: i64) {
        if self.max_length == new_max {
            return;
        }
        let new_max = new_max.max(1);
        let mut array: Vec<Option<BufferLine>> = vec![None; new_max as usize];
        for i in 0..new_max.min(self.length) {
            let at = self.cyclic(i);
            array[i as usize] = at.and_then(|at| self.array[at].take());
        }
        self.array = array;
        self.max_length = new_max;
        self.start = 0;
    }

    pub fn len(&self) -> i64 {
        self.length
    }

    pub fn is_empty(&self) -> bool {
        self.length == 0
    }

    /// The `length` setter: growing clears raw (not cyclic) slots, as xterm does.
    pub fn set_len(&mut self, new_length: i64) {
        if new_length > self.length {
            for i in self.length..new_length {
                if let Some(slot) = self.array.get_mut(i as usize) {
                    *slot = None;
                }
            }
        }
        self.length = new_length;
    }

    fn cyclic(&self, index: i64) -> Option<usize> {
        let at = self.start + index;
        if at < 0 {
            return None;
        }
        Some((at % self.max_length) as usize)
    }

    pub fn get(&self, index: i64) -> Option<&BufferLine> {
        self.cyclic(index).and_then(|at| self.array[at].as_ref())
    }

    pub fn get_mut(&mut self, index: i64) -> Option<&mut BufferLine> {
        match self.cyclic(index) {
            Some(at) => self.array[at].as_mut(),
            None => None,
        }
    }

    pub fn set(&mut self, index: i64, value: Option<BufferLine>) {
        if let Some(at) = self.cyclic(index) {
            self.array[at] = value;
        }
    }

    fn take(&mut self, index: i64) -> Option<BufferLine> {
        self.cyclic(index).and_then(|at| self.array[at].take())
    }

    pub fn push(&mut self, value: BufferLine) {
        let at = self.cyclic(self.length);
        if let Some(at) = at {
            self.array[at] = Some(value);
        }
        if self.length == self.max_length {
            self.start = (self.start + 1) % self.max_length;
            self.on_trim(1);
        } else {
            self.length += 1;
        }
    }

    /// `recycle`: rotate the oldest line to the end and return it for reuse.
    pub fn recycle(&mut self) -> Option<&mut BufferLine> {
        debug_assert!(
            self.length == self.max_length,
            "Can only recycle when the buffer is full"
        );
        self.start = (self.start + 1) % self.max_length;
        self.on_trim(1);
        self.get_mut(self.length - 1)
    }

    pub fn is_full(&self) -> bool {
        self.length == self.max_length
    }

    /// `pop`: only shortens; the slot keeps its line.
    pub fn pop(&mut self) {
        self.length -= 1;
    }

    pub fn splice(&mut self, start: i64, delete_count: i64, items: Vec<BufferLine>) {
        if delete_count != 0 {
            let mut i = start;
            while i < self.length - delete_count {
                let moved = self.take(i + delete_count);
                self.set(i, moved);
                i += 1;
            }
            self.length -= delete_count;
            self.on_delete(start, delete_count);
        }
        let count = items.len() as i64;
        let mut i = self.length - 1;
        while i >= start {
            let moved = self.take(i);
            self.set(i + count, moved);
            i -= 1;
        }
        for (i, item) in items.into_iter().enumerate() {
            self.set(start + i as i64, Some(item));
        }
        if count != 0 {
            self.on_insert(start, count);
        }
        if self.length + count > self.max_length {
            let trim = self.length + count - self.max_length;
            self.start += trim;
            self.length = self.max_length;
            self.on_trim(trim);
        } else {
            self.length += count;
        }
    }

    pub fn trim_start(&mut self, count: i64) {
        let count = count.min(self.length);
        self.start += count;
        self.length -= count;
        self.on_trim(count);
    }

    /// `shiftElements`; out-of-range arguments are ignored where xterm throws.
    pub fn shift_elements(&mut self, start: i64, count: i64, offset: i64) {
        if count <= 0 || start < 0 || start >= self.length || start + offset < 0 {
            return;
        }
        if offset > 0 {
            let mut i = count - 1;
            while i >= 0 {
                let line = self.get(start + i).cloned();
                self.set(start + i + offset, line);
                i -= 1;
            }
            let expand = (start + count + offset) - self.length;
            if expand > 0 {
                self.length += expand;
                while self.length > self.max_length {
                    self.length -= 1;
                    self.start += 1;
                    self.on_trim(1);
                }
            }
        } else {
            for i in 0..count {
                let line = self.get(start + i).cloned();
                self.set(start + i + offset, line);
            }
        }
    }

    pub fn add_marker(&mut self, id: u64, line: i64) {
        self.markers.push(MarkerEntry { id, line });
    }

    pub fn marker_line(&self, id: u64) -> Option<i64> {
        self.markers
            .iter()
            .find(|marker| marker.id == id)
            .map(|marker| marker.line)
    }

    /// Dispose one marker; true when it was live here.
    pub fn dispose_marker(&mut self, id: u64) -> bool {
        let before = self.markers.len();
        self.markers.retain(|marker| marker.id != id);
        before != self.markers.len()
    }

    /// `Buffer.clearMarkers(y)`.
    pub fn clear_markers(&mut self, y: i64) {
        self.markers.retain(|marker| marker.line != y);
    }

    pub fn on_trim(&mut self, amount: i64) {
        for marker in &mut self.markers {
            marker.line -= amount;
        }
        self.markers.retain(|marker| marker.line >= 0);
    }

    pub fn on_insert(&mut self, index: i64, amount: i64) {
        for marker in &mut self.markers {
            if marker.line >= index {
                marker.line += amount;
            }
        }
    }

    pub fn on_delete(&mut self, index: i64, amount: i64) {
        self.markers
            .retain(|marker| !(marker.line >= index && marker.line < index + amount));
        for marker in &mut self.markers {
            if marker.line > index {
                marker.line -= amount;
            }
        }
    }

    /// Remove every line from the slots in index order (for layout rebuilds that then `set` every index).
    pub fn take_all(&mut self) -> Vec<Option<BufferLine>> {
        (0..self.length).map(|i| self.take(i)).collect()
    }
}
