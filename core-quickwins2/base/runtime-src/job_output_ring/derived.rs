// Generated from the pinned job output ring.
impl OutputRing {
    pub fn append(&mut self, text: WireText, options: AppendOptions, cap: u64) -> bool {
        if text.0.is_empty() {
            return false;
        }
        let bytes = String::from_utf16_lossy(&text.0).len() as u64;
        self.chunks.push_back(RingChunk {
            bytes,
            wire: Chunk { at: self.total, text, options },
        });
        self.total += bytes;
        self.retained_bytes += bytes;
        self.trim(cap);
        true
    }

    pub fn trim(&mut self, cap: u64) {
        while self.retained_bytes > cap && self.chunks.len() > 1 {
            let dropped = self.chunks.pop_front().expect("there is a retained head");
            self.retained_bytes -= dropped.bytes;
        }
        if let Some(single) = self.chunks.front_mut().filter(|chunk| chunk.bytes > cap) {
            let raw = String::from_utf16_lossy(&single.wire.text.0);
            let bytes = raw.as_bytes();
            let mut start = bytes.len() - cap as usize;
            while start < bytes.len() && (bytes[start] & 0xc0) == 0x80 {
                start += 1;
            }
            let tail = &raw[start..];
            single.wire.at += single.bytes - tail.len() as u64;
            single.wire.text = WireText(tail.encode_utf16().collect());
            single.bytes = tail.len() as u64;
            single.wire.options.gap_before = Some(LiteralBool::<true>);
            self.retained_bytes = single.bytes;
        }
        self.earliest = self.chunks.front().map_or(self.total, |head| head.wire.at);
    }

    pub fn read_from(&self, from: u64) -> OutputRead {
        let chunks = self.chunks.iter().filter_map(|chunk| {
            if chunk.wire.at + chunk.bytes <= from {
                return None;
            }
            Some(chunk.wire.clone())
        }).collect();
        OutputRead { chunks, next: self.total, lossy: from < self.earliest }
    }
}
