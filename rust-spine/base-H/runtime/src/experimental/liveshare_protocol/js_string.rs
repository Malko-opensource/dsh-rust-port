//! JavaScript strings (UTF-16 code units, lone surrogates included) held in a Rust `String`.
//!
//! A Rust string cannot hold a lone surrogate, but `JSON.parse` keeps a `\udXXX` escape and
//! `String.prototype.slice` can cut a surrogate pair. Text that carries one holds each lone unit
//! U+D800+k as the noncharacter U+FDD0 followed by the private-use character U+F0000+k, and a
//! literal U+FDD0 as U+FDD0 U+FDD0. Any other text is unchanged, so ordinary strings need no
//! conversion. [`units`] gives the JavaScript units back (the same `Vec<u16>` that
//! [`crate::js_text`] works with), [`len`] and [`slice`] count them, and
//! [`super::js_json::stringify`] writes a lone unit as the `\udXXX` escape `JSON.stringify`
//! writes, so a digest of that text matches the original's.
//!
//! Only text that went through [`hold`] (the JSON parser here, a cut made with [`slice`], or
//! [`super::js_json::JsJson::from_plain`]) is read this way. Plain Rust text stays apart by type:
//! held JSON is a [`super::js_json::JsJson`], and plain values are written with
//! [`super::js_json::stringify_plain`] and [`quote_plain_into`], which never decode a marker.

/// The marker that opens a held unit.
pub const MARK: char = '\u{FDD0}';
const LONE_BASE: u32 = 0xF0000;

/// The held form of a sequence of UTF-16 units.
pub fn hold(units: &[u16]) -> String {
    let mut out = String::with_capacity(units.len());
    for item in char::decode_utf16(units.iter().copied()) {
        match item {
            Ok(MARK) => {
                out.push(MARK);
                out.push(MARK);
            }
            Ok(c) => out.push(c),
            Err(error) => {
                out.push(MARK);
                let k = u32::from(error.unpaired_surrogate()) - 0xD800;
                out.push(char::from_u32(LONE_BASE + k).expect("plane-15 private use"));
            }
        }
    }
    out
}

/// Visit the JavaScript units of held text in order.
fn each_unit(text: &str, mut visit: impl FnMut(u16)) {
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == MARK {
            match chars.peek().copied() {
                Some(MARK) => {
                    chars.next();
                    visit(MARK as u16);
                    continue;
                }
                Some(next) if (LONE_BASE..LONE_BASE + 0x800).contains(&(next as u32)) => {
                    chars.next();
                    visit((0xD800 + (next as u32 - LONE_BASE)) as u16);
                    continue;
                }
                _ => {}
            }
        }
        let mut buf = [0u16; 2];
        for unit in c.encode_utf16(&mut buf) {
            visit(*unit);
        }
    }
}

/// The JavaScript units of held text.
pub fn units(text: &str) -> Vec<u16> {
    if !text.contains(MARK) {
        return text.encode_utf16().collect();
    }
    let mut out = Vec::with_capacity(text.len());
    each_unit(text, |unit| out.push(unit));
    out
}

/// `String.prototype.length`.
pub fn len(text: &str) -> usize {
    if !text.contains(MARK) {
        return text.encode_utf16().count();
    }
    let mut n = 0;
    each_unit(text, |_| n += 1);
    n
}

/// `String.prototype.slice(0, n)`, held: a cut inside a pair keeps the lone high surrogate.
pub fn slice(text: &str, n: usize) -> String {
    let mut all = units(text);
    if all.len() <= n {
        return text.to_owned();
    }
    all.truncate(n);
    hold(&all)
}

/// The well-formed text (`toWellFormed`): each lone unit becomes U+FFFD, as UTF-8 encoders do.
pub fn well_formed(text: &str) -> String {
    if !text.contains(MARK) {
        return text.to_owned();
    }
    String::from_utf16_lossy(&units(text))
}

/// Held text as JSON source for the parser: a lone unit is written as its `\udXXX` escape, which
/// reads back as the same unit inside a string literal (the only place `JSON.parse` accepts one).
pub fn json_source(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.contains(MARK) {
        return std::borrow::Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    for item in char::decode_utf16(units(text)) {
        match item {
            Ok(c) => out.push(c),
            Err(error) => out.push_str(&format!("\\u{:04x}", error.unpaired_surrogate())),
        }
    }
    std::borrow::Cow::Owned(out)
}

/// Whether held text carries a lone unit (a pair written out in full is not one).
pub fn has_lone(text: &str) -> bool {
    text.contains(MARK) && char::decode_utf16(units(text)).any(|item| item.is_err())
}

/// `JSON.stringify(text)` for held text (`QuoteJSONString`, well-formed): a lone unit is written
/// as its lowercase `\udXXX` escape.
pub fn quote_into(text: &str, out: &mut String) {
    if !text.contains(MARK) {
        return quote_plain_into(text, out);
    }
    out.push('"');
    for item in char::decode_utf16(units(text)) {
        match item {
            Ok(c) => push_quoted(c, out),
            Err(error) => out.push_str(&format!("\\u{:04x}", error.unpaired_surrogate())),
        }
    }
    out.push('"');
}

/// `JSON.stringify(text)` for ordinary Rust text: every character as itself, U+FDD0 included.
pub fn quote_plain_into(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        push_quoted(c, out);
    }
    out.push('"');
}

fn push_quoted(c: char, out: &mut String) {
    match c {
        '"' => out.push_str("\\\""),
        '\\' => out.push_str("\\\\"),
        '\u{8}' => out.push_str("\\b"),
        '\u{c}' => out.push_str("\\f"),
        '\n' => out.push_str("\\n"),
        '\r' => out.push_str("\\r"),
        '\t' => out.push_str("\\t"),
        c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
        c => out.push(c),
    }
}

/// [`quote_into`] as a new string.
pub fn quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    quote_into(text, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_units_round_trip() {
        let cases: Vec<Vec<u16>> = vec![
            vec![],
            "plain".encode_utf16().collect(),
            vec![0x61, 0xD83D],
            vec![0xDE00, 0x61, 0xD800, 0xDBFF, 0xDFFF],
            vec![0xFDD0, 0xD83D, 0xDE00, 0xFDD0],
        ];
        for case in cases {
            let held = hold(&case);
            assert_eq!(units(&held), case);
            assert_eq!(len(&held), case.len());
        }
        assert_eq!(hold(&"x😀".encode_utf16().collect::<Vec<_>>()), "x😀");
    }

    #[test]
    fn a_cut_pair_keeps_its_high_surrogate() {
        let text = format!("{}😀", "a".repeat(399));
        let cut = slice(&text, 400);
        assert_eq!(len(&cut), 400);
        assert_eq!(units(&cut).last(), Some(&0xD83D));
        assert!(has_lone(&cut));
        // Codex a4: a written-out pair beside a held marker is not a lone unit.
        assert!(!has_lone(&hold(&[0xFDD0, 0xD83D, 0xDE00])));
        assert!(quote(&cut).ends_with("a\\ud83d\""));
        assert!(well_formed(&cut).ends_with('\u{FFFD}'));
        assert_eq!(slice(&text, 401), text);
    }

    #[test]
    fn quoting_matches_json_stringify() {
        assert_eq!(
            quote("a\"\\\u{8}\u{c}\n\r\t\u{1}\u{7f}\u{2028}"),
            "\"a\\\"\\\\\\b\\f\\n\\r\\t\\u0001\u{7f}\u{2028}\""
        );
        assert_eq!(quote(&hold(&[0xFDD0])), "\"\u{FDD0}\"");
        assert_eq!(quote(&hold(&[0xD83D, 0xDE00])), "\"😀\"");
    }
}
