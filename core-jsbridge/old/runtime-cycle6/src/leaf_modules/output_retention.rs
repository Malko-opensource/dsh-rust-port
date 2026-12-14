//! Bounded model-facing output (`packages/util/output-retention/src/index.ts`): an item
//! retainer that keeps the first `maxItems` units, a byte-oriented text retainer that keeps a
//! prefix, a suffix or both on UTF-8 boundaries, and the standard omission wording.
//! `truncateWithoutSplittingSurrogatePair` lives in
//! `scalar_functions::port_index_544e5c853a7d`.
//!
//! Budgets are JavaScript numbers. A text strategy whose kind the original's `switch` does not
//! know leaves both caps `undefined`; that is kept as NaN so every comparison against it stays
//! false, as in the original.

use super::js_data::Data;
use super::js_data::{to_number, to_uint8};

/// How much content a retainer omitted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Omitted {
    None,
    Exact(f64),
    Unknown,
}

/// The per-push decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PushDecision {
    pub kept: bool,
    pub truncated: bool,
}

/// What an item retainer kept.
#[derive(Clone, Debug, PartialEq)]
pub struct RetainedItems<T> {
    pub items: Vec<T>,
    pub truncated: bool,
    pub seen: f64,
    pub kept: f64,
    pub omitted: Omitted,
}

/// What a text retainer kept. `text` is UTF-16 code units.
#[derive(Clone, Debug, PartialEq)]
pub struct RetainedText {
    pub text: Vec<u16>,
    pub truncated: bool,
    pub omitted_bytes: Omitted,
}

/// A text retention strategy as the original receives it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TextRetentionStrategy {
    Head {
        max_bytes: f64,
    },
    Tail {
        max_bytes: f64,
    },
    HeadTail {
        head_bytes: f64,
        tail_bytes: f64,
    },
    /// A kind the original's `switch` does not handle: both caps stay `undefined`.
    Unknown,
}

fn is_integer(value: f64) -> bool {
    value.is_finite() && value.trunc() == value
}

/// `assertBudget`: a non-negative integer, else `Error: <name> must be a non-negative integer`.
pub fn assert_budget(value: f64, name: &str) -> Result<(), String> {
    if !is_integer(value) || value < 0.0 {
        return Err(format!("{name} must be a non-negative integer"));
    }
    Ok(())
}

/// JavaScript `Math.min` of two numbers (NaN wins, -0 below +0).
fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a < b || (a == 0.0 && b == 0.0 && a.is_sign_negative()) {
        a
    } else {
        b
    }
}

/// JavaScript `Math.max` of two numbers (NaN wins, +0 above -0).
fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a > b || (a == 0.0 && b == 0.0 && a.is_sign_positive()) {
        a
    } else {
        b
    }
}

/// Keeps the first `maxItems` units of an ordered stream.
#[derive(Clone, Debug)]
pub struct ItemRetainer<T> {
    max_items: f64,
    items: Vec<T>,
    seen: f64,
    omitted_count: f64,
}

impl<T: Clone> ItemRetainer<T> {
    /// `new ItemRetainer({ kind: 'head', maxItems })`.
    pub fn new(max_items: f64) -> Result<Self, String> {
        assert_budget(max_items, "maxItems")?;
        Ok(Self {
            max_items,
            items: Vec::new(),
            seen: 0.0,
            omitted_count: 0.0,
        })
    }

    /// Offers one unit: kept below the cap, otherwise counted as omitted.
    pub fn push(&mut self, item: T) -> PushDecision {
        self.seen += 1.0;
        if (self.items.len() as f64) < self.max_items {
            self.items.push(item);
            return PushDecision {
                kept: true,
                truncated: false,
            };
        }
        self.omitted_count += 1.0;
        PushDecision {
            kept: false,
            truncated: true,
        }
    }

    /// What was kept and omitted so far.
    pub fn finish(&self) -> RetainedItems<T> {
        let truncated = self.omitted_count > 0.0;
        RetainedItems {
            items: self.items.clone(),
            truncated,
            seen: self.seen,
            kept: self.items.len() as f64,
            omitted: if truncated {
                Omitted::Exact(self.omitted_count)
            } else {
                Omitted::None
            },
        }
    }
}

/// UTF-8 bytes of a JavaScript string (`TextEncoder`): lone surrogates become U+FFFD.
pub fn encode_utf8(units: &[u16]) -> Vec<u8> {
    String::from_utf16_lossy(units).into_bytes()
}

/// `TextDecoder('utf-8')` (non-fatal, BOM-stripping) into UTF-16 code units.
pub fn decode_utf8(bytes: &[u8]) -> Vec<u16> {
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes);
    String::from_utf8_lossy(bytes).encode_utf16().collect()
}

/// Drops a trailing incomplete UTF-8 sequence.
fn trim_trailing_partial_utf8(bytes: &[u8]) -> &[u8] {
    let mut i = bytes.len() as isize - 1;
    while i >= 0 && bytes[i as usize] & 0xc0 == 0x80 && bytes.len() as isize - i <= 3 {
        i -= 1;
    }
    if i < 0 {
        return bytes;
    }
    let lead = bytes[i as usize];
    let expected = match lead {
        0..=0x7f => 1,
        0x80..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf7 => 4,
        _ => 0,
    };
    if expected == 0 {
        return bytes;
    }
    if (bytes.len() as isize - i) < expected {
        &bytes[..i as usize]
    } else {
        bytes
    }
}

/// Drops leading continuation bytes.
fn trim_leading_continuation_utf8(bytes: &[u8]) -> &[u8] {
    let start = bytes
        .iter()
        .position(|b| b & 0xc0 != 0x80)
        .unwrap_or(bytes.len());
    &bytes[start..]
}

/// One value offered to [`TextRetainer::push_chunk`], as the original's `push` sees it. Typed
/// callers pass [`Chunk::Bytes`] (a `Uint8Array`, or a string after [`encode_utf8`]); the other
/// variants are the JavaScript values a caller can still pass despite the
/// `Uint8Array | string` type, which the original handles through `.length`, `.subarray` and
/// `Uint8Array.prototype.set`.
#[derive(Clone, Debug, PartialEq)]
pub enum Chunk {
    Bytes(Vec<u8>),
    /// `null` or `undefined` (the name): reading `.length` throws.
    Nullish(&'static str),
    /// A value without `length`, `subarray` or indexed elements (a number, boolean, bigint,
    /// plain object, `Date`, `Map`, `Set`, `RegExp`).
    Lengthless,
    /// A plain array or array-like object: a numeric `length` (any number, as read) and the
    /// elements at `0..ToLength(length)` (a missing one is `undefined`), but no `subarray`.
    Array {
        length: f64,
        items: Vec<Data>,
    },
}

impl Chunk {
    /// `chunk.length` as a number (`undefined` reads as NaN once added).
    fn length(&self) -> f64 {
        match self {
            Chunk::Bytes(bytes) => bytes.len() as f64,
            Chunk::Array { length, .. } => *length,
            Chunk::Nullish(_) | Chunk::Lengthless => f64::NAN,
        }
    }
}

/// A JavaScript exception from the original's code path: its class and message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsFailure {
    pub class: &'static str,
    pub message: String,
}

fn type_error(message: impl Into<String>) -> JsFailure {
    JsFailure {
        class: "TypeError",
        message: message.into(),
    }
}

/// Keeps a byte prefix, a byte suffix, or both, of a text stream.
#[derive(Clone, Debug)]
pub struct TextRetainer {
    prefix_cap: f64,
    suffix_cap: f64,
    prefix_chunks: Vec<Vec<u8>>,
    prefix_held: f64,
    suffix_chunks: std::collections::VecDeque<Chunk>,
    suffix_held: f64,
    total: f64,
}

impl TextRetainer {
    /// `new TextRetainer(strategy)`; budgets must be non-negative integers.
    pub fn new(strategy: TextRetentionStrategy) -> Result<Self, String> {
        let (prefix_cap, suffix_cap) = match strategy {
            TextRetentionStrategy::Head { max_bytes } => {
                assert_budget(max_bytes, "maxBytes")?;
                (max_bytes, 0.0)
            }
            TextRetentionStrategy::Tail { max_bytes } => {
                assert_budget(max_bytes, "maxBytes")?;
                (0.0, max_bytes)
            }
            TextRetentionStrategy::HeadTail {
                head_bytes,
                tail_bytes,
            } => {
                assert_budget(head_bytes, "headBytes")?;
                assert_budget(tail_bytes, "tailBytes")?;
                (head_bytes, tail_bytes)
            }
            TextRetentionStrategy::Unknown => (f64::NAN, f64::NAN),
        };
        Ok(Self {
            prefix_cap,
            suffix_cap,
            prefix_chunks: Vec::new(),
            prefix_held: 0.0,
            suffix_chunks: std::collections::VecDeque::new(),
            suffix_held: 0.0,
            total: 0.0,
        })
    }

    /// `push(chunk)`, step for step; a string chunk is encoded with [`encode_utf8`] first. A
    /// failure leaves the state the original leaves when it throws at the same point; a
    /// [`Chunk::Bytes`] never fails. The bytes are copied: the original keeps a view of a pushed
    /// `Uint8Array`, so a caller that mutates the buffer before `finish()` changes its result
    /// there. Every production caller pushes a string (session-reference projection.ts:161,
    /// terminal-panel session.ts:144, tool-terminal render.ts:58, tool-fs-search
    /// search-core.ts:299, tool-jobs index.ts:100/106), whose encoding no caller can reach.
    pub fn push(&mut self, chunk: Chunk) -> Result<PushDecision, JsFailure> {
        if let Chunk::Nullish(name) = chunk {
            return Err(type_error(format!(
                "Cannot read properties of {name} (reading 'length')"
            )));
        }
        let before = self.total;
        let length = chunk.length();
        self.total += length;

        let room = self.prefix_cap - self.prefix_held;
        let take = js_max(0.0, js_min(room, length));
        if take > 0.0 {
            match &chunk {
                Chunk::Bytes(bytes) => self.prefix_chunks.push(bytes[..take as usize].to_vec()),
                _ => return Err(type_error("bytes.subarray is not a function")),
            }
            self.prefix_held += take;
        }

        if self.suffix_cap > 0.0 {
            self.suffix_chunks.push_back(chunk);
            self.suffix_held += length;
            while let Some(head) = self.suffix_chunks.front() {
                if self.suffix_held - head.length() >= self.suffix_cap {
                    self.suffix_held -= head.length();
                    self.suffix_chunks.pop_front();
                } else {
                    break;
                }
            }
            if self.suffix_held > self.suffix_cap {
                let excess = self.suffix_held - self.suffix_cap;
                match self.suffix_chunks.front_mut() {
                    Some(Chunk::Bytes(head)) => {
                        head.drain(..excess as usize);
                    }
                    Some(_) => return Err(type_error("head.subarray is not a function")),
                    None => {}
                }
                self.suffix_held -= excess;
            }
        }

        let dropped = self.omitted_at(self.total) > self.omitted_at(before);
        Ok(PushDecision {
            kept: !dropped,
            truncated: self.omitted_at(self.total) > 0.0,
        })
    }

    fn omitted_at(&self, total: f64) -> f64 {
        let prefix_len = js_min(total, self.prefix_cap);
        let suffix_len = js_min(total - prefix_len, self.suffix_cap);
        total - prefix_len - suffix_len
    }

    /// `finish()`: decodes the retained prefix and suffix, each trimmed to a UTF-8 boundary at a
    /// real cut. With only [`Chunk::Bytes`] pushed it never fails; otherwise the original's
    /// `concat` (`new Uint8Array(total)`, then `set(chunk, offset)` per chunk) throws where a
    /// chunk without a numeric `length` made the total NaN, or an array element is a bigint.
    pub fn finish(&self) -> Result<RetainedText, JsFailure> {
        let prefix_len = js_min(self.total, self.prefix_cap);
        let suffix_len = js_min(self.total - prefix_len, self.suffix_cap);
        let prefix: Vec<u8> = self.prefix_chunks.concat();
        let all_suffix = concat(self.suffix_chunks.iter())?;
        // `subarray(start)`: NaN counts as 0, a negative start from the end.
        let start = self.suffix_held - suffix_len;
        let start = if start.is_nan() {
            0
        } else if start < 0.0 {
            (all_suffix.len() as f64 + start).max(0.0) as usize
        } else {
            (start as usize).min(all_suffix.len())
        };
        let suffix = &all_suffix[start..];

        let budget_omitted = self.omitted_at(self.total);
        let (kept_prefix, kept_suffix, text) = if budget_omitted > 0.0 {
            let kept_prefix = trim_trailing_partial_utf8(&prefix);
            let kept_suffix = trim_leading_continuation_utf8(suffix);
            let mut text = decode_utf8(kept_prefix);
            text.extend(decode_utf8(kept_suffix));
            (kept_prefix.len(), kept_suffix.len(), text)
        } else {
            let whole: Vec<u8> = prefix.iter().chain(suffix).copied().collect();
            (prefix.len(), suffix.len(), decode_utf8(&whole))
        };
        let omitted = self.total - kept_prefix as f64 - kept_suffix as f64;
        let truncated = omitted > 0.0;
        Ok(RetainedText {
            text,
            truncated,
            omitted_bytes: if truncated {
                Omitted::Exact(omitted)
            } else {
                Omitted::None
            },
        })
    }
}

/// The original's `concat`: a `Uint8Array` of the summed `length`s (NaN gives an empty one),
/// filled by `set(chunk, offset)`, which rejects a chunk past the end ("offset is out of
/// bounds") and stores array elements with `ToNumber` and `ToUint8`.
fn concat<'a>(chunks: impl Iterator<Item = &'a Chunk> + Clone) -> Result<Vec<u8>, JsFailure> {
    let length: f64 = chunks.clone().map(Chunk::length).sum();
    let mut out = vec![0u8; if length.is_nan() { 0 } else { length as usize }];
    let mut offset = 0.0f64;
    for chunk in chunks {
        let at = if offset.is_nan() { 0 } else { offset as usize };
        let source_length = match chunk {
            Chunk::Bytes(bytes) => bytes.len(),
            // `LengthOfArrayLike`: `ToLength` truncates and clamps at 0.
            Chunk::Array { items, .. } => items.len(),
            Chunk::Nullish(_) | Chunk::Lengthless => 0,
        };
        if at + source_length > out.len() {
            return Err(JsFailure {
                class: "RangeError",
                message: "offset is out of bounds".into(),
            });
        }
        match chunk {
            Chunk::Bytes(bytes) => out[at..at + bytes.len()].copy_from_slice(bytes),
            Chunk::Array { items, .. } => {
                for (slot, item) in out[at..].iter_mut().zip(items) {
                    *slot = to_uint8(to_number(item).map_err(type_error)?);
                }
            }
            Chunk::Nullish(_) | Chunk::Lengthless => {}
        }
        offset += chunk.length();
    }
    Ok(out)
}

/// `describeOmitted`: `Omitted <n> <unit>.`, `More <unit> were omitted.` or the empty string.
pub fn describe_omitted(omitted: Omitted, unit: &str) -> String {
    match omitted {
        Omitted::None => String::new(),
        Omitted::Exact(count) => {
            format!("Omitted {} {unit}.", crate::scalar_ops::number_text(count))
        }
        Omitted::Unknown => format!("More {unit} were omitted."),
    }
}

/// `formatRetentionNotice`: the omission clause and the tool's recovery sentence, each left
/// out when empty, joined by one space.
pub fn format_retention_notice(clause: &str, recovery: &str) -> String {
    [clause, recovery]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
