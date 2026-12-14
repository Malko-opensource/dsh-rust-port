//! ECMAScript operations used by generated runtime and desktop functions.
pub use crate::js_text::{trim, trim_end, trim_start};

pub fn index(text: &[u16], pattern: &[u16], last: bool) -> f64 {
    if pattern.is_empty() {
        return if last { text.len() as f64 } else { 0.0 };
    }
    let mut windows = text.windows(pattern.len());
    let found = if last {
        windows.rposition(|window| window == pattern)
    } else {
        windows.position(|window| window == pattern)
    };
    found.map_or(-1.0, |at| at as f64)
}

pub fn slice(text: &[u16], start: f64, end: Option<f64>) -> &[u16] {
    let bound = |position: f64| {
        let n = position.trunc();
        if n < 0.0 {
            text.len().saturating_sub((-n) as usize)
        } else {
            // Saturating casts turn NaN into zero and +Infinity into usize::MAX.
            (n as usize).min(text.len())
        }
    };
    let start = bound(start);
    let end = end.map_or(text.len(), bound).max(start);
    &text[start..end]
}

pub fn min(values: &[f64]) -> f64 {
    let mut result = f64::INFINITY;
    for &value in values {
        if value.is_nan() {
            return value;
        }
        if value < result || value == 0.0 && result == 0.0 && value.is_sign_negative() {
            result = value;
        }
    }
    result
}

pub fn max(values: &[f64]) -> f64 {
    let mut result = f64::NEG_INFINITY;
    for &value in values {
        if value.is_nan() {
            return value;
        }
        if value > result || value == 0.0 && result == 0.0 && value.is_sign_positive() {
            result = value;
        }
    }
    result
}

pub fn code_points(mut remaining: &[u16]) -> impl Iterator<Item = &[u16]> {
    std::iter::from_fn(move || {
        let first = *remaining.first()?;
        let paired = (0xd800..=0xdbff).contains(&first)
            && remaining
                .get(1)
                .is_some_and(|next| (0xdc00..=0xdfff).contains(next));
        let (item, rest) = remaining.split_at(if paired { 2 } else { 1 });
        remaining = rest;
        Some(item)
    })
}

/// Use the JSON formatter's shortest round-tripping digits, then place the
/// decimal point using ECMAScript's fixed/scientific notation thresholds.
pub fn number_text(value: f64) -> String {
    if !value.is_finite() {
        return if value.is_nan() {
            "NaN"
        } else if value.is_sign_negative() {
            "-Infinity"
        } else {
            "Infinity"
        }
        .into();
    }
    if value == 0.0 {
        return "0".into();
    }
    let decimal = serde_json::Number::from_f64(value.abs())
        .expect("finite")
        .to_string();
    let (mantissa, exponent) = decimal
        .split_once('e')
        .map_or((decimal.as_str(), 0), |(s, p)| {
            (s, p.parse::<i32>().expect("decimal exponent"))
        });
    let mut point = mantissa.find('.').unwrap_or(mantissa.len()) as i32 + exponent;
    let all = mantissa.replace('.', "");
    let significant = all.trim_start_matches('0');
    point -= (all.len() - significant.len()) as i32;
    let digits = significant.trim_end_matches('0');
    let mut out = if value.is_sign_negative() {
        String::from("-")
    } else {
        String::new()
    };
    if point <= -6 || point > 21 {
        out.push_str(&digits[..1]);
        if digits.len() > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push_str(&format!("e{:+}", point - 1));
    } else if point <= 0 {
        out.push_str("0.");
        out.push_str(&"0".repeat((-point) as usize));
        out.push_str(digits);
    } else if (point as usize) >= digits.len() {
        out.push_str(digits);
        out.push_str(&"0".repeat(point as usize - digits.len()));
    } else {
        out.push_str(&digits[..point as usize]);
        out.push('.');
        out.push_str(&digits[point as usize..]);
    }
    out
}

pub fn utf8_byte_length(units: &[u16]) -> f64 {
    char::decode_utf16(units.iter().copied())
        .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER).len_utf8())
        .sum::<usize>() as f64
}

pub fn truth(value: f64) -> bool {
    value != 0.0 && !value.is_nan()
}

pub fn integer(value: f64) -> bool {
    value.is_finite() && value.trunc() == value
}

pub fn safe_integer(value: f64) -> bool {
    integer(value) && value.abs() <= 9_007_199_254_740_991.0
}

fn position(index: f64, length: usize) -> usize {
    (index as usize).min(length)
}

pub fn at_edge(text: &[u16], needle: &[u16], at: f64, end: bool) -> bool {
    let pos = position(at, text.len());
    if end {
        text[..pos].ends_with(needle)
    } else {
        text[pos..].starts_with(needle)
    }
}

pub fn index_from(text: &[u16], needle: &[u16], at: f64, last: bool) -> f64 {
    let pos = if last && at.is_nan() {
        text.len()
    } else {
        position(at, text.len())
    };
    if needle.is_empty() {
        return pos as f64;
    }
    if last {
        index(
            &text[..pos.saturating_add(needle.len()).min(text.len())],
            needle,
            true,
        )
    } else {
        let offset = index(&text[pos..], needle, false);
        if offset < 0.0 {
            -1.0
        } else {
            pos as f64 + offset
        }
    }
}

pub fn substring(text: &[u16], start: f64, end: Option<f64>) -> &[u16] {
    let a = position(start, text.len());
    let b = end.map_or(text.len(), |i| position(i, text.len()));
    &text[a.min(b)..a.max(b)]
}

pub fn char_at(text: &[u16], at: f64) -> &[u16] {
    let index = at.trunc();
    if index < 0.0 {
        return &[];
    }
    let offset = index as usize;
    if offset >= text.len() {
        return &[];
    }
    &text[offset..offset + 1]
}

pub fn char_code_at(text: &[u16], at: f64) -> f64 {
    char_at(text, at)
        .first()
        .map_or(f64::NAN, |c| f64::from(*c))
}

#[cfg(test)]
mod text_coercion_tests {
    use super::{
        number_text, split_units, split_units_limited, trim_end, trim_start, utf8_byte_length,
    };
    #[test]
    fn shortest_digits_and_notation_match_number_to_string() {
        for (value, text) in [
            (-0.0, "0"),
            (1e-7, "1e-7"),
            (1e-6, "0.000001"),
            (1e20, "100000000000000000000"),
            (1e21, "1e+21"),
            (1000000000000000128.0, "1000000000000000100"),
            (f64::from_bits(1), "5e-324"),
            (f64::MAX, "1.7976931348623157e+308"),
            (f64::INFINITY, "Infinity"),
            (f64::NEG_INFINITY, "-Infinity"),
            (f64::NAN, "NaN"),
        ] {
            assert_eq!(number_text(value), text);
        }
    }
    #[test]
    fn count_utf8_bytes_without_replacing_the_retained_utf16() {
        assert_eq!(
            utf8_byte_length(&[0x61, 0x7ff, 0x800, 0xd800, 0xdc00, 0xdc01]),
            13.0
        );
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "Scalar runtime parity is verified on Windows")]
    fn splitting_limits_and_one_sided_trim_preserve_code_units() {
        let input = [0xfeff, 0xd800, b',' as u16, 0x2029];
        let comma = [b',' as u16];
        assert_eq!(trim_start(&input), &input[1..]);
        assert_eq!(trim_end(&input), &input[..3]);
        assert_eq!(
            split_units_limited(&input, &comma, 4_294_967_297.9),
            vec![input[..2].to_vec()]
        );
        assert_eq!(
            split_units_limited(&input, &comma, -1.0),
            vec![input[..2].to_vec(), vec![0x2029]]
        );
        assert!(split_units_limited(&input, &comma, f64::INFINITY).is_empty());
        assert_eq!(
            split_units_limited(&input, &[], 2.0),
            vec![vec![0xfeff], vec![0xd800]]
        );
        assert_eq!(split_units(&[], &comma), vec![Vec::<u16>::new()]);
    }
}

/// JavaScript string splitting and joining operate on UTF-16 code units.
pub fn split_units(input: &[u16], delimiter: &[u16]) -> Vec<Vec<u16>> {
    split_units_at_most(input, delimiter, u32::MAX as usize)
}

pub fn split_units_limited(input: &[u16], delimiter: &[u16], limit: f64) -> Vec<Vec<u16>> {
    let limit = limit.trunc().rem_euclid(4_294_967_296.0) as u32;
    split_units_at_most(input, delimiter, limit as usize)
}

fn split_units_at_most(input: &[u16], delimiter: &[u16], limit: usize) -> Vec<Vec<u16>> {
    if delimiter.is_empty() {
        return input.iter().take(limit).map(|unit| vec![*unit]).collect();
    }
    let mut remaining = input;
    let mut parts = Vec::new();
    while parts.len() < limit {
        let Some(offset) = remaining
            .windows(delimiter.len())
            .position(|v| v == delimiter)
        else {
            parts.push(remaining.to_vec());
            break;
        };
        parts.push(remaining[..offset].to_vec());
        remaining = &remaining[offset + delimiter.len()..];
    }
    parts
}

pub fn join_units(parts: &[Vec<u16>], delimiter: &[u16]) -> Vec<u16> {
    let mut joined = Vec::new();
    for (index, part) in parts.iter().enumerate() {
        if index != 0 {
            joined.extend_from_slice(delimiter);
        }
        joined.extend_from_slice(part);
    }
    joined
}

/// ECMAScript StringNumericLiteral for the unshadowed Number function.
pub fn number_from_units(input: &[u16]) -> f64 {
    let input = trim(input);
    if input.is_empty() {
        return 0.0;
    }
    let text = match String::from_utf16(input) {
        Ok(text) => text,
        Err(_) => return f64::NAN,
    };
    match text.as_str() {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    let bytes = text.as_bytes();
    if bytes.len() > 1 && bytes[0] == b'0' {
        let width = match bytes[1] {
            b'x' | b'X' => 4,
            b'o' | b'O' => 3,
            b'b' | b'B' => 1,
            _ => 0,
        };
        if width != 0 {
            return radix_integer(&bytes[2..], width);
        }
    }
    if !bytes
        .iter()
        .all(|b| matches!(b, b'0'..=b'9' | b'.' | b'+' | b'-' | b'e' | b'E'))
    {
        return f64::NAN;
    }
    text.parse().unwrap_or(f64::NAN)
}

// Preserve the leading 53 significand bits plus guard/sticky bits so long
// power-of-two radix integers round once, with ties to even.
fn radix_integer(digits: &[u8], width: usize) -> f64 {
    if digits.is_empty() {
        return f64::NAN;
    }
    let (mut bits, mut leading, mut guard, mut sticky) = (0usize, 0u64, false, false);
    for &digit in digits {
        let Some(value) = char::from(digit).to_digit(1 << width) else {
            return f64::NAN;
        };
        for shift in (0..width).rev() {
            let bit = (value >> shift) & 1;
            if bits == 0 && bit == 0 {
                continue;
            }
            bits += 1;
            match bits {
                1..=53 => leading = (leading << 1) | u64::from(bit),
                54 => guard = bit != 0,
                _ => sticky |= bit != 0,
            }
        }
    }
    if bits <= 53 {
        return leading as f64;
    }
    if bits > 1024 {
        return f64::INFINITY;
    }
    if guard && (sticky || leading & 1 != 0) {
        leading += 1;
    }
    (leading as f64) * 2.0f64.powi((bits - 53) as i32)
}
