//! `JSON.stringify` over `serde_json::Value` with ECMAScript number formatting.
//!
//! Timeline keeps every JavaScript number as an `f64` inside `Value`; serde would print `1.0` and
//! `-0.0` where JavaScript prints `1` and `0`.

use serde_json::Value;

use crate::scalar_ops::number_text;

/// A JSON number from an `f64` (`null` for NaN and infinities, as `JSON.stringify` writes them).
pub fn js_number_value(n: f64) -> Value {
    if n.is_finite() && n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 {
        Value::from(n as i64)
    } else {
        serde_json::Number::from_f64(n).map_or(Value::Null, Value::Number)
    }
}

/// `JSON.stringify(value)`.
pub fn stringify(value: &Value) -> String {
    let mut out = String::new();
    write(value, None, 0, &mut out);
    out
}

/// `JSON.stringify(value, null, 2)`.
pub fn stringify_pretty(value: &Value) -> String {
    let mut out = String::new();
    write(value, Some(2), 0, &mut out);
    out
}

fn string(text: &str, out: &mut String) {
    out.push_str(&serde_json::to_string(text).expect("string serializes"));
}

fn newline(indent: Option<usize>, depth: usize, out: &mut String) {
    if let Some(width) = indent {
        out.push('\n');
        out.push_str(&" ".repeat(width * depth));
    }
}

fn write(value: &Value, indent: Option<usize>, depth: usize, out: &mut String) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => match n.as_f64() {
            Some(f) if f.is_finite() => out.push_str(&number_text(f)),
            _ => out.push_str("null"),
        },
        Value::String(s) => string(s, out),
        Value::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                newline(indent, depth + 1, out);
                write(item, indent, depth + 1, out);
            }
            newline(indent, depth, out);
            out.push(']');
        }
        Value::Object(map) => {
            if map.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push('{');
            for (i, (key, item)) in map.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                newline(indent, depth + 1, out);
                string(key, out);
                out.push(':');
                if indent.is_some() {
                    out.push(' ');
                }
                write(item, indent, depth + 1, out);
            }
            newline(indent, depth, out);
            out.push('}');
        }
    }
}

/// `String(error)` for the `SyntaxError` V8's `JSON.parse(text)` throws, or `None` when `text`
/// is JSON. Positions, lines and columns count UTF-16 units as V8 does. A lone surrogate in the
/// quoted context or token reads as U+FFFD, since a Rust string cannot hold one.
pub fn json_parse_error(text: &str) -> Option<String> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut parser = JsonSyntax { s: &units, at: 0 };
    let failure = match parser.value() {
        Err(failure) => failure,
        Ok(()) => {
            parser.whitespace();
            if parser.at == units.len() {
                return None;
            }
            Failure::Expected("Unexpected non-whitespace character after JSON")
        }
    };
    Some(format!("SyntaxError: {}", parser.message(failure)))
}

/// Why V8's parser stopped, at its cursor.
enum Failure {
    /// A message template with the position suffix.
    Expected(&'static str),
    /// `ReportUnexpectedToken(token)` for the character under the cursor (or the end).
    Token,
}

struct JsonSyntax<'a> {
    s: &'a [u16],
    at: usize,
}

const MAX_CONTEXT: usize = 10;
const MIN_LENGTH_FOR_CONTEXT: usize = MAX_CONTEXT * 2 + 1;

impl JsonSyntax<'_> {
    fn peek(&self) -> Option<u16> {
        self.s.get(self.at).copied()
    }

    fn whitespace(&mut self) {
        while matches!(self.peek(), Some(0x20 | 0x09 | 0x0a | 0x0d)) {
            self.at += 1;
        }
    }

    fn is(&self, c: u8) -> bool {
        self.peek() == Some(c as u16)
    }

    fn digit(&self) -> bool {
        matches!(self.peek(), Some(c) if (b'0' as u16..=b'9' as u16).contains(&c))
    }

    fn digits(&mut self) {
        while self.digit() {
            self.at += 1;
        }
    }

    /// `ParseJsonValue`, iteratively, as V8 parses.
    fn value(&mut self) -> Result<(), Failure> {
        // Each open container: whether it is an object.
        let mut stack: Vec<bool> = Vec::new();
        loop {
            self.whitespace();
            match self.peek().map(|c| c as u32) {
                Some(0x7b) => {
                    self.at += 1;
                    self.whitespace();
                    if self.is(b'}') {
                        self.at += 1;
                    } else {
                        self.property("Expected property name or '}'")?;
                        stack.push(true);
                        continue;
                    }
                }
                Some(0x5b) => {
                    self.at += 1;
                    self.whitespace();
                    if self.is(b']') {
                        self.at += 1;
                    } else {
                        stack.push(false);
                        continue;
                    }
                }
                Some(0x22) => self.string()?,
                Some(0x2d | 0x30..=0x39) => self.number()?,
                Some(0x74) => self.literal("true")?,
                Some(0x66) => self.literal("false")?,
                Some(0x6e) => self.literal("null")?,
                _ => return Err(Failure::Token),
            }
            // After a value: close containers or start the next member or element.
            loop {
                let Some(&object) = stack.last() else {
                    return Ok(());
                };
                self.whitespace();
                if self.is(b',') {
                    self.at += 1;
                    if object {
                        self.whitespace();
                        self.property("Expected double-quoted property name")?;
                    }
                    break;
                }
                let (close, message) = if object {
                    (b'}', "Expected ',' or '}' after property value")
                } else {
                    (b']', "Expected ',' or ']' after array element")
                };
                if !self.is(close) {
                    return Err(Failure::Expected(message));
                }
                self.at += 1;
                stack.pop();
            }
        }
    }

    /// A property name and its colon (`ExpectNext(STRING, ...)`, then `ExpectNext(COLON, ...)`).
    fn property(&mut self, missing: &'static str) -> Result<(), Failure> {
        if !self.is(b'"') {
            return Err(Failure::Expected(missing));
        }
        self.string()?;
        self.whitespace();
        if !self.is(b':') {
            return Err(Failure::Expected("Expected ':' after property name"));
        }
        self.at += 1;
        Ok(())
    }

    /// `ScanJsonString` from the opening quote.
    fn string(&mut self) -> Result<(), Failure> {
        self.at += 1;
        loop {
            let Some(c) = self.peek() else {
                return Err(Failure::Expected("Unterminated string"));
            };
            match c {
                0x22 => {
                    self.at += 1;
                    return Ok(());
                }
                0x5c => {
                    self.at += 1;
                    match self.peek() {
                        None => return Err(Failure::Token),
                        Some(0x22 | 0x5c | 0x2f | 0x62 | 0x66 | 0x6e | 0x72 | 0x74) => self.at += 1,
                        Some(0x75) => {
                            self.at += 1;
                            for _ in 0..4 {
                                match self.peek() {
                                    Some(h)
                                        if char::from_u32(h as u32)
                                            .is_some_and(|h| h.is_ascii_hexdigit()) =>
                                    {
                                        self.at += 1
                                    }
                                    _ => return Err(Failure::Expected("Bad Unicode escape")),
                                }
                            }
                        }
                        // A unit past Latin-1 is reported as an unexpected token.
                        Some(c) if c > 0xff => return Err(Failure::Token),
                        Some(_) => return Err(Failure::Expected("Bad escaped character")),
                    }
                }
                c if c < 0x20 => {
                    return Err(Failure::Expected("Bad control character in string literal"))
                }
                _ => self.at += 1,
            }
        }
    }

    /// `ParseJsonNumber`.
    fn number(&mut self) -> Result<(), Failure> {
        if self.is(b'-') {
            self.at += 1;
        }
        if self.is(b'0') {
            self.at += 1;
            if self.digit() {
                return Err(Failure::Token);
            }
        } else {
            if !self.digit() {
                return Err(Failure::Expected("No number after minus sign"));
            }
            self.digits();
        }
        if self.is(b'.') {
            self.at += 1;
            if !self.digit() {
                return Err(Failure::Expected("Unterminated fractional number"));
            }
            self.digits();
        }
        if self.is(b'e') || self.is(b'E') {
            self.at += 1;
            if self.is(b'-') || self.is(b'+') {
                self.at += 1;
            }
            if !self.digit() {
                return Err(Failure::Expected("Exponent part is missing a number"));
            }
            self.digits();
        }
        Ok(())
    }

    /// `ScanLiteral`: the first character already matched.
    fn literal(&mut self, word: &str) -> Result<(), Failure> {
        for expected in word.bytes() {
            if !self.is(expected) {
                return Err(Failure::Token);
            }
            self.at += 1;
        }
        Ok(())
    }

    /// `ReportUnexpectedToken` with V8's message templates.
    fn message(&self, failure: Failure) -> String {
        let at = self.at;
        let position = || {
            let (mut line, mut start, mut i) = (1, 0, 0);
            while i < at {
                if self.s[i] == 0x0d && i + 1 < at && self.s[i + 1] == 0x0a {
                    i += 1;
                }
                if matches!(self.s[i], 0x0a | 0x0d) {
                    line += 1;
                    start = i + 1;
                }
                i += 1;
            }
            format!("at position {at} (line {line} column {})", 1 + at - start)
        };
        let text = |from: usize, to: usize| String::from_utf16_lossy(&self.s[from..to]);
        let template = match failure {
            Failure::Expected(template) if template.ends_with("after JSON") => {
                return format!("{template} {}", position())
            }
            Failure::Expected(template) => return format!("{template} in JSON {}", position()),
            Failure::Token => template_for(self.peek()),
        };
        match template {
            Token::End => "Unexpected end of JSON input".into(),
            Token::Number => format!("Unexpected number in JSON {}", position()),
            Token::String => format!("Unexpected string in JSON {}", position()),
            Token::Other(unit) => {
                let whole = text(0, self.s.len());
                if ["[object Object]", "undefined", "Infinity", "NaN"].contains(&whole.as_str()) {
                    return format!("\"{whole}\" is not valid JSON");
                }
                let token = String::from_utf16_lossy(&[unit]);
                let length = self.s.len();
                if length < MIN_LENGTH_FOR_CONTEXT {
                    format!("Unexpected token '{token}', \"{whole}\" is not valid JSON")
                } else if at < MAX_CONTEXT {
                    format!(
                        "Unexpected token '{token}', \"{}\"... is not valid JSON",
                        text(0, at + MAX_CONTEXT)
                    )
                } else if at < length - MAX_CONTEXT {
                    format!(
                        "Unexpected token '{token}', ...\"{}\"... is not valid JSON",
                        text(at - MAX_CONTEXT, at + MAX_CONTEXT)
                    )
                } else {
                    format!(
                        "Unexpected token '{token}', ...\"{}\" is not valid JSON",
                        text(at - MAX_CONTEXT, length)
                    )
                }
            }
        }
    }
}

enum Token {
    End,
    Number,
    String,
    Other(u16),
}

/// `one_char_json_tokens` for the character under the cursor.
fn template_for(unit: Option<u16>) -> Token {
    match unit {
        None => Token::End,
        Some(0x2d | 0x30..=0x39) => Token::Number,
        Some(0x22) => Token::String,
        Some(unit) => Token::Other(unit),
    }
}
