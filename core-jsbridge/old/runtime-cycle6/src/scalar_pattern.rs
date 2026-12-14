//! ECMAScript RegExp operations on the UTF-16 representation used by generated functions.
use regex::bytes::{Regex, RegexBuilder};
use std::ops::Range;

pub struct Pattern {
    regex: Regex,
    starts: &'static [u32],
    unicode: bool,
}

impl Pattern {
    pub fn new(expression: &str, starts: &'static [u32], unicode: bool) -> Self {
        let regex = RegexBuilder::new(expression)
            .unicode(false)
            .build()
            .expect("invalid generated scalar pattern");
        Self {
            regex,
            starts,
            unicode,
        }
    }

    fn symbol(&self, text: &[u16], index: usize) -> (u8, usize) {
        let first = text[index];
        let (point, width) = match (self.unicode, first, text.get(index + 1).copied()) {
            (true, 0xd800..=0xdbff, Some(low @ 0xdc00..=0xdfff)) => (
                0x10000 + ((u32::from(first) - 0xd800) << 10) + u32::from(low) - 0xdc00,
                2,
            ),
            _ => (u32::from(first), 1),
        };
        (self.label(point), width)
    }

    fn label(&self, point: u32) -> u8 {
        (self.starts.partition_point(|start| *start <= point) - 1) as u8
    }

    fn encode(&self, text: &[u16], mut boundary: impl FnMut(usize)) -> Vec<u8> {
        let mut symbols = Vec::with_capacity(text.len());
        let mut position = 0;
        while position < text.len() {
            boundary(position);
            let (symbol, width) = self.symbol(text, position);
            symbols.push(symbol);
            position += width;
        }
        boundary(position);
        symbols
    }

    pub fn test(&self, text: &[u16]) -> bool {
        let symbols = self.encode(text, |_| {});
        self.regex.is_match(&symbols)
    }

    pub fn test_str(&self, text: &str) -> bool {
        let symbols: Vec<_> = if self.unicode {
            text.chars().map(|c| self.label(u32::from(c))).collect()
        } else {
            text.encode_utf16()
                .map(|c| self.label(u32::from(c)))
                .collect()
        };
        self.regex.is_match(&symbols)
    }

    /// A missing match differs from an unmatched optional capture. Return
    /// the original UTF-16 units (including any unpaired surrogate).
    pub fn capture<'a>(&self, text: &'a [u16], group: usize) -> Option<Option<&'a [u16]>> {
        let mut offsets = Vec::new();
        let symbols = self.encode(text, |position| offsets.push(position));
        self.regex.captures(&symbols).map(|captures| {
            captures
                .get(group)
                .map(|m| &text[offsets[m.start()]..offsets[m.end()]])
        })
    }

    pub fn search(&self, text: &[u16]) -> f64 {
        let mut offsets = Vec::new();
        let symbols = self.encode(text, |position| offsets.push(position));
        self.regex
            .find(&symbols)
            .map_or(-1.0, |m| offsets[m.start()] as f64)
    }

    pub fn replace(&self, text: &[u16], replacement: &[u16], global: bool) -> Vec<u16> {
        let mut offsets = Vec::new();
        let symbols = self.encode(text, |position| offsets.push(position));
        let mut out = Vec::new();
        let (mut search, mut copied) = (0, 0);
        while let Some(captures) = self.regex.captures_at(&symbols, search) {
            let matched = captures.get(0).expect("capture zero");
            let span = offsets[matched.start()]..offsets[matched.end()];
            out.extend_from_slice(&text[copied..span.start]);
            copied = span.end;
            substitute(
                &mut out,
                text,
                span,
                replacement,
                captures.len() - 1,
                |index| {
                    captures
                        .get(index)
                        .map(|m| offsets[m.start()]..offsets[m.end()])
                },
            );
            if !global || matched.is_empty() && matched.end() == symbols.len() {
                break;
            }
            search = matched.end() + usize::from(matched.is_empty());
        }
        out.extend_from_slice(&text[copied..]);
        out
    }
}

pub fn replace_text(text: &[u16], needle: &[u16], replacement: &[u16], global: bool) -> Vec<u16> {
    let mut out = Vec::new();
    let (mut search, mut copied) = (0, 0);
    loop {
        let at = if needle.is_empty() {
            search
        } else if let Some(offset) = text[search..]
            .windows(needle.len())
            .position(|part| part == needle)
        {
            search + offset
        } else {
            break;
        };
        let end = at + needle.len();
        out.extend_from_slice(&text[copied..at]);
        substitute(&mut out, text, at..end, replacement, 0, |_| None);
        copied = end;
        if !global || needle.is_empty() && end == text.len() {
            break;
        }
        search = end + usize::from(needle.is_empty());
    }
    out.extend_from_slice(&text[copied..]);
    out
}

// ES GetSubstitution. With no named groups, a dollar followed by '<' is literal.
fn substitute(
    out: &mut Vec<u16>,
    text: &[u16],
    matched: Range<usize>,
    replacement: &[u16],
    count: usize,
    group: impl Fn(usize) -> Option<Range<usize>>,
) {
    let digit = |unit: u16| (48..=57).contains(&unit).then(|| usize::from(unit - 48));
    let mut i = 0;
    while i < replacement.len() {
        let c = replacement[i];
        i += 1;
        if c != 36 || i == replacement.len() {
            out.push(c);
            continue;
        }
        let next = replacement[i];
        match next {
            36 => out.push(36),                                  // $$
            38 => out.extend_from_slice(&text[matched.clone()]), // $&
            96 => out.extend_from_slice(&text[..matched.start]), // prefix
            39 => out.extend_from_slice(&text[matched.end..]),   // suffix
            48..=57 => {
                let first = usize::from(next - 48);
                let pair = replacement
                    .get(i + 1)
                    .copied()
                    .and_then(digit)
                    .map(|n| 10 * first + n);
                let index = if let Some(n) = pair.filter(|n| *n != 0 && *n <= count) {
                    i += 1;
                    n
                } else if first != 0 && first <= count {
                    first
                } else {
                    out.push(c);
                    continue;
                };
                if let Some(span) = group(index) {
                    out.extend_from_slice(&text[span]);
                }
            }
            _ => {
                out.push(c);
                continue;
            }
        }
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_each_input_symbol_and_preserves_empty_matches_at_end() {
        let emoji = [0xd83d, 0xde00, 0xd800];
        let unit = Pattern::new(r"[\x00]", &[0], false);
        let point = Pattern::new(r"[\x00]", &[0], true);
        assert_eq!(unit.replace(&emoji, &[1], true), [1, 1, 1]);
        assert_eq!(point.replace(&emoji, &[1], true), [1, 1]);
        let zero = Pattern::new(r"[\x00]*", &[0], true);
        assert_eq!(zero.replace(&emoji, &[1], true), [1, 1]);
        let empty = Pattern::new(r"(?:)", &[0], true);
        assert_eq!(
            empty.replace(&emoji, &[1], true),
            [1, 0xd83d, 0xde00, 1, 0xd800, 1]
        );
    }

    #[test]
    fn substitutions_follow_original_offsets_and_numbered_capture_rules() {
        let units = |s: &str| s.encode_utf16().collect::<Vec<_>>();
        // 'a' and 'b' occupy separate equivalence classes.
        let pattern = Pattern::new(r"([\x01])?([\x02])", &[0, 97, 98, 99], false);
        let replacement = units("$&|$1|$02|$20|$0|$99|$$|$`|$'");
        assert_eq!(
            pattern.replace(&units("XbY"), &replacement, false),
            units("Xb||b|b0|$0|$99|$|X|YY")
        );
        assert_eq!(
            replace_text(&units("aa"), &[], &units("x"), true),
            units("xaxax")
        );
        assert_eq!(
            replace_text(&units("aa"), &units("a"), &units("$$1"), false),
            units("$1a")
        );
    }
}
