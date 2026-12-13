//! Normalize Session titles with the original UTF-16 and UTF-8 boundary rules.
use crate::{js_text::space, wire::WireText};

fn remove_osc(input: &[u16]) -> Vec<u16> {
    let mut result = Vec::with_capacity(input.len());
    let mut cursor = 0;
    while cursor < input.len() {
        if input[cursor..].starts_with(&[0x1b, 0x5d]) {
            cursor += 2;
        } else if input[cursor] == 0x9d {
            cursor += 1;
        } else {
            result.push(input[cursor]);
            cursor += 1;
            continue;
        }
        while cursor < input.len() {
            if input[cursor] == 7 {
                cursor += 1;
                break;
            }
            if input[cursor..].starts_with(&[0x1b, 0x5c]) {
                cursor += 2;
                break;
            }
            cursor += 1;
        }
    }
    result
}

fn remove_csi(input: &[u16]) -> Vec<u16> {
    let mut result = Vec::with_capacity(input.len());
    let mut cursor = 0;
    while cursor < input.len() {
        let mut end = if input[cursor..].starts_with(&[0x1b, 0x5b]) {
            cursor + 2
        } else if input[cursor] == 0x9b {
            cursor + 1
        } else {
            result.push(input[cursor]);
            cursor += 1;
            continue;
        };
        while input
            .get(end)
            .is_some_and(|unit| (0x30..=0x3f).contains(unit))
        {
            end += 1;
        }
        while input
            .get(end)
            .is_some_and(|unit| (0x20..=0x2f).contains(unit))
        {
            end += 1;
        }
        if input
            .get(end)
            .is_some_and(|unit| (0x40..=0x7e).contains(unit))
        {
            cursor = end + 1;
        } else {
            result.push(input[cursor]);
            cursor += 1;
        }
    }
    result
}

fn clean(input: &[u16]) -> Vec<u16> {
    let escaped = remove_csi(&remove_osc(input));
    let mut result = Vec::with_capacity(escaped.len());
    let mut pending_space = false;
    let mut input = escaped.as_slice();
    while let Some((&unit, tail)) = input.split_first() {
        input = tail;
        if unit == 0x1b
            && input
                .first()
                .is_some_and(|unit| (0x40..=0x5f).contains(unit))
        {
            input = &input[1..];
            continue;
        }
        if matches!(unit, 0x0000..=0x0008 | 0x000b | 0x000c | 0x000e..=0x001f | 0x007f..=0x009f
            | 0x200b | 0x200e | 0x200f | 0x202a..=0x202e | 0x2060..=0x2064 | 0x2066..=0x206f | 0xfeff)
        {
            continue;
        }
        if space(&unit) {
            pending_space = !result.is_empty();
        } else {
            if pending_space {
                result.push(u16::from(b' '));
                pending_space = false;
            }
            result.push(unit);
        }
    }
    result
}

/// `assertPositiveInteger`: `Error: <name> must be a positive integer` unless `value` is one.
pub(crate) fn positive_integer(name: &str, value: f64) -> Result<f64, String> {
    if !value.is_finite() || value.trunc() != value || value <= 0.0 {
        return Err(format!("{name} must be a positive integer"));
    }
    Ok(value)
}

/// UTF-8 length of one code point as `Buffer.byteLength` counts it (a lone surrogate is U+FFFD).
fn utf8_width(units: &[u16], at: usize) -> (usize, f64) {
    let unit = units[at];
    let pair = (0xd800..=0xdbff).contains(&unit)
        && units
            .get(at + 1)
            .is_some_and(|&next| (0xdc00..=0xdfff).contains(&next));
    if pair {
        (2, 4.0)
    } else if unit < 0x80 {
        (1, 1.0)
    } else if unit < 0x800 {
        (1, 2.0)
    } else {
        (1, 3.0)
    }
}

/// The longest leading code-point prefix of `units` within `max_bytes` UTF-8 bytes.
fn truncate_units(units: &[u16], max_bytes: f64) -> &[u16] {
    let mut used = 0.0;
    let mut end = 0;
    while end < units.len() {
        let (step, bytes) = utf8_width(units, end);
        if used + bytes > max_bytes {
            break;
        }
        used += bytes;
        end += step;
    }
    &units[..end]
}

/// `truncateTitleUtf8`: truncate to a positive UTF-8 byte budget without splitting a code point.
pub(crate) fn truncate_title_utf8(input: &[u16], max_bytes: f64) -> Result<Vec<u16>, String> {
    positive_integer("maxBytes", max_bytes)?;
    Ok(truncate_units(input, max_bytes).to_vec())
}

/// `normalizeSessionTitle`: one terminal-safe line within a positive UTF-8 byte budget.
pub(crate) fn normalize_session_title(input: &[u16], max_bytes: f64) -> Result<Vec<u16>, String> {
    let mut title = truncate_title_utf8(&clean(input), max_bytes)?;
    if title.last() == Some(&u16::from(b' ')) {
        title.pop();
    }
    Ok(title)
}

/// `fallbackSessionTitle`: the first `max_words` normalized words within `max_bytes`.
pub(crate) fn fallback_session_title(
    input: &[u16],
    max_words: f64,
    max_bytes: f64,
) -> Result<Vec<u16>, String> {
    positive_integer("maxWords", max_words)?;
    let cleaned = clean(input);
    let words: Vec<&[u16]> = cleaned
        .split(|&unit| unit == u16::from(b' '))
        .filter(|word| !word.is_empty())
        .take(max_words.min(usize::MAX as f64) as usize)
        .collect();
    let joined = words.join(&u16::from(b' '));
    let mut title = truncate_title_utf8(&joined, max_bytes)?;
    if title.last() == Some(&u16::from(b' ')) {
        title.pop();
    }
    Ok(title)
}

pub(crate) fn normalize_title(input: &WireText, max_bytes: usize) -> Result<WireText, String> {
    normalize_session_title(&input.0, max_bytes as f64).map(WireText)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(
        not(windows),
        ignore = "Session title formatting is verified on Windows"
    )]
    fn strips_controls_collapses_spacing_and_counts_utf8_without_splitting_pairs() {
        let text = WireText::from(
            " \u{001b}]invisible\u{001b}\\\u{001b}[31m hello\u{200e}\n  🦀  \u{001b}]tail",
        );
        assert_eq!(normalize_title(&text, 9).unwrap(), WireText::from("hello"));
        assert_eq!(
            normalize_title(&text, 10).unwrap(),
            WireText::from("hello 🦀")
        );
        // A lone surrogate costs three UTF-8 bytes in JavaScript and is
        // retained as a code unit when it fits.
        let lone = WireText(vec![0xd800, u16::from(b'a')]);
        assert_eq!(normalize_title(&lone, 3).unwrap(), WireText(vec![0xd800]));
    }
}
