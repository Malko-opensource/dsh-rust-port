//! Ordered head/tail retention of text and indivisible images
//! (packages/spill/spill-policy/src/retention.ts). Blocks are content block
//! JSON values of type `text` or `image`; text lengths and cuts count UTF-16
//! code units, as the original's string indexes do.
use serde_json::{json, Value};

/// Retained ends and the exact quantities excluded between them.
#[derive(Clone, Debug, PartialEq)]
pub struct RetainedContent {
    pub head: Vec<Value>,
    pub tail: Vec<Value>,
    pub omitted_bytes: u64,
    pub omitted_images: u64,
}

fn text_block(units: &[u16]) -> Value {
    json!({"type": "text", "text": String::from_utf16_lossy(units)})
}

fn units_of(block: &Value) -> Vec<u16> {
    block["text"].as_str().unwrap_or_default().encode_utf16().collect()
}

fn is_text(block: &Value) -> bool {
    block["type"] == "text"
}

/// `textSlice`: a prefix (or suffix) of `length` units that never splits a
/// surrogate pair.
fn text_slice(text: &[u16], length: usize, tail: bool) -> &[u16] {
    let mut cut = if tail { text.len() - length } else { length };
    let previous = cut.checked_sub(1).and_then(|i| text.get(i)).copied();
    let current = text.get(cut).copied();
    if previous.is_some_and(|u| (0xd800..=0xdbff).contains(&u))
        && current.is_some_and(|u| (0xdc00..=0xdfff).contains(&u))
    {
        if tail {
            cut += 1;
        } else {
            cut -= 1;
        }
    }
    if tail {
        &text[cut..]
    } else {
        &text[..cut]
    }
}

/// `fitText`: the largest contiguous end whose price fits `budget`.
fn fit_text<'a>(text: &'a [u16], budget: u64, tail: bool, price: &dyn Fn(&Value) -> u64) -> &'a [u16] {
    let mut low = 0usize;
    let mut high = text.len();
    while low < high {
        let middle = (low + high).div_ceil(2);
        let candidate = text_slice(text, middle, tail);
        if candidate.is_empty() || price(&text_block(candidate)) <= budget {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    text_slice(text, low, tail)
}

fn bytes(blocks: &[Value]) -> u64 {
    blocks
        .iter()
        .filter(|block| is_text(block))
        .map(|block| block["text"].as_str().unwrap_or_default().len() as u64)
        .sum()
}

fn images(blocks: &[Value]) -> u64 {
    blocks.iter().filter(|block| block["type"] == "image").count() as u64
}

/// `retainContent`: keep contiguous ends, each with half the budget, without
/// moving or partially keeping an image. Text pricing must be monotonic.
pub fn retain_content(content: &[Value], budget: u64, price: &dyn Fn(&Value) -> u64) -> RetainedContent {
    let mut head: Vec<Value> = Vec::new();
    let mut tail: Vec<Value> = Vec::new();
    let mut first = 0usize;
    let mut last = content.len() as isize - 1;
    let mut head_characters = 0usize;
    let mut remaining = budget.div_ceil(2);
    while (first as isize) <= last {
        let block = &content[first];
        let cost = price(block);
        if cost <= remaining {
            head.push(block.clone());
            remaining -= cost;
            first += 1;
            continue;
        }
        if is_text(block) {
            let units = units_of(block);
            let text = fit_text(&units, remaining, false, price);
            head_characters = text.len();
            if !text.is_empty() {
                head.push(text_block(text));
            }
        }
        break;
    }
    remaining = budget / 2;
    while last >= first as isize {
        let original = &content[last as usize];
        let block = if last as usize == first && is_text(original) {
            text_block(&units_of(original)[head_characters..])
        } else {
            original.clone()
        };
        let cost = price(&block);
        if cost <= remaining {
            tail.push(block);
            remaining -= cost;
            last -= 1;
            continue;
        }
        if is_text(&block) {
            let units = units_of(&block);
            let text = fit_text(&units, remaining, true, price);
            if !text.is_empty() {
                tail.push(text_block(text));
            }
        }
        break;
    }
    tail.reverse();
    RetainedContent {
        omitted_bytes: bytes(content) - bytes(&head) - bytes(&tail),
        omitted_images: images(content) - images(&head) - images(&tail),
        head,
        tail,
    }
}
