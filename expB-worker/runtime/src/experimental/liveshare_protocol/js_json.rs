//! JavaScript `JSON` semantics at the wire boundary.
//!
//! [`stringify`] writes what `JSON.stringify(JSON.parse(text))` writes for a parsed value: every
//! number becomes an IEEE double first (`9007199254740993` → `9007199254740992`) and is printed
//! with ECMAScript `Number#toString` (`1e21` → `1e+21`, `2.0` → `2`).
//!
//! [`top_level_members`] reads the top-level members of a JSON object without recursion, so a frame
//! whose ignored fields nest deeper than serde's recursion limit still yields its envelope.

use serde_json::{Map, Value};

use super::number_text;

/// `JSON.stringify(value)` for a value `JSON.parse` produced.
pub fn stringify(value: &Value) -> String {
    let mut out = String::new();
    write(value, &mut out);
    out
}

fn write(value: &Value, out: &mut String) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => {
            let f = n.as_f64().unwrap_or(f64::NAN);
            if f.is_finite() {
                out.push_str(&number_text(f));
            } else {
                out.push_str("null");
            }
        }
        Value::String(s) => out.push_str(&Value::String(s.clone()).to_string()),
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write(item, out);
            }
            out.push(']');
        }
        Value::Object(map) => {
            out.push('{');
            for (i, (key, item)) in map.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&Value::String(key.clone()).to_string());
                out.push(':');
                write(item, out);
            }
            out.push('}');
        }
    }
}

/// Nesting [`parse`] reads. V8's `JSON.parse` is iterative, but the original's later recursive
/// steps (zod's `z.json()`, `JSON.stringify`) overflow the stack a few thousand levels down;
/// deeper text is refused here rather than risking the Rust stack in the same steps.
pub const MAX_DEPTH: usize = 10_000;

/// `JSON.parse(text)` into a value without recursion, past serde's 128-level limit (up to
/// [`MAX_DEPTH`] levels). A repeated key keeps its first position and its last value. `None` when
/// `text` is not JSON.
pub fn parse(text: &str) -> Option<Value> {
    if let Ok(value) = serde_json::from_str::<Value>(text) {
        return Some(value);
    }
    let b = text.as_bytes();
    // Open containers: the array or object so far, and the pending key of an object.
    let mut stack: Vec<(Value, Option<String>)> = Vec::new();
    let mut at = ws(b, 0);
    loop {
        // Read one value at `at`.
        let mut value = match *b.get(at)? {
            open @ (b'{' | b'[') => {
                at = ws(b, at + 1);
                let close = if open == b'{' { b'}' } else { b']' };
                if b.get(at) == Some(&close) {
                    at += 1;
                    if open == b'{' {
                        Value::Object(Map::new())
                    } else {
                        Value::Array(Vec::new())
                    }
                } else {
                    if stack.len() >= MAX_DEPTH {
                        return None;
                    }
                    if open == b'{' {
                        let (end, key) = member_key(b, at)?;
                        at = end;
                        stack.push((Value::Object(Map::new()), Some(key)));
                    } else {
                        stack.push((Value::Array(Vec::new()), None));
                    }
                    continue;
                }
            }
            b'"' => {
                let (end, text) = string(b, at)?;
                at = end;
                Value::String(text)
            }
            b't' if b[at..].starts_with(b"true") => {
                at += 4;
                Value::Bool(true)
            }
            b'f' if b[at..].starts_with(b"false") => {
                at += 5;
                Value::Bool(false)
            }
            b'n' if b[at..].starts_with(b"null") => {
                at += 4;
                Value::Null
            }
            _ => {
                let end = number(b, at)?;
                let parsed =
                    serde_json::from_str::<Value>(std::str::from_utf8(&b[at..end]).ok()?).ok()?;
                at = end;
                parsed
            }
        };
        // Place the value, then close containers or move to the next member or element.
        loop {
            let Some((container, key)) = stack.last_mut() else {
                return (ws(b, at) == b.len()).then_some(value);
            };
            match container {
                Value::Object(map) => {
                    map.insert(key.take()?, value);
                }
                Value::Array(items) => items.push(value),
                _ => return None,
            }
            at = ws(b, at);
            let object = container.is_object();
            match *b.get(at)? {
                b',' => {
                    at = ws(b, at + 1);
                    if object {
                        let (end, next) = member_key(b, at)?;
                        at = end;
                        *key = Some(next);
                    }
                    break;
                }
                b'}' if object => {}
                b']' if !object => {}
                _ => return None,
            }
            at += 1;
            value = stack.pop()?.0;
        }
    }
}

/// `"key"` and its colon at `at`; returns the position of the member's value.
fn member_key(b: &[u8], at: usize) -> Option<(usize, String)> {
    if b.get(at) != Some(&b'"') {
        return None;
    }
    let (end, key) = string(b, at)?;
    let end = ws(b, end);
    if b.get(end) != Some(&b':') {
        return None;
    }
    Some((ws(b, end + 1), key))
}

/// The members of a top-level JSON object, in `JSON.parse` order (a repeated key keeps its first
/// position and its last value). A member serde cannot read within its recursion limit is
/// replaced by an empty value of the same kind. `None` when `text` is not JSON (`JSON.parse`
/// throws) or not an object.
pub fn top_level_members(text: &str) -> Option<Map<String, Value>> {
    let spans = scan(text.as_bytes())?;
    let mut out = Map::new();
    for (key, start, end) in spans {
        let slice = &text[start..end];
        let value = serde_json::from_str::<Value>(slice).unwrap_or_else(|_| {
            if slice.starts_with('[') {
                Value::Array(Vec::new())
            } else {
                Value::Object(Map::new())
            }
        });
        out.insert(key, value);
    }
    Some(out)
}

fn ws(b: &[u8], mut at: usize) -> usize {
    while at < b.len() && matches!(b[at], b' ' | b'\t' | b'\n' | b'\r') {
        at += 1;
    }
    at
}

/// One JSON string starting at `at` (`"`); returns its end and decoded text.
fn string(b: &[u8], mut at: usize) -> Option<(usize, String)> {
    let start = at;
    at += 1;
    loop {
        match *b.get(at)? {
            b'"' => break,
            b'\\' => match *b.get(at + 1)? {
                b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => at += 2,
                b'u' => {
                    if !b.get(at + 2..at + 6)?.iter().all(u8::is_ascii_hexdigit) {
                        return None;
                    }
                    at += 6;
                }
                _ => return None,
            },
            c if c < 0x20 => return None,
            _ => at += 1,
        }
    }
    at += 1;
    // serde rejects lone surrogate escapes that JSON.parse keeps; read those lossily.
    let text = std::str::from_utf8(&b[start..at]).ok()?;
    let decoded = serde_json::from_str::<String>(text).unwrap_or_else(|_| lossy_string(text));
    Some((at, decoded))
}

fn lossy_string(quoted: &str) -> String {
    let units: Vec<u16> = {
        let inner = &quoted[1..quoted.len() - 1];
        let mut units = Vec::new();
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            if c != '\\' {
                let mut buf = [0u16; 2];
                units.extend_from_slice(c.encode_utf16(&mut buf));
                continue;
            }
            match chars.next() {
                Some('u') => {
                    let hex: String = chars.by_ref().take(4).collect();
                    units.push(u16::from_str_radix(&hex, 16).unwrap_or(0xfffd));
                }
                Some('b') => units.push(8),
                Some('f') => units.push(12),
                Some('n') => units.push(10),
                Some('r') => units.push(13),
                Some('t') => units.push(9),
                Some(other) => units.push(other as u16),
                None => {}
            }
        }
        units
    };
    String::from_utf16_lossy(&units)
}

fn number(b: &[u8], mut at: usize) -> Option<usize> {
    if b.get(at) == Some(&b'-') {
        at += 1;
    }
    match *b.get(at)? {
        b'0' => at += 1,
        b'1'..=b'9' => {
            while b.get(at).is_some_and(u8::is_ascii_digit) {
                at += 1;
            }
        }
        _ => return None,
    }
    if b.get(at) == Some(&b'.') {
        at += 1;
        if !b.get(at).is_some_and(u8::is_ascii_digit) {
            return None;
        }
        while b.get(at).is_some_and(u8::is_ascii_digit) {
            at += 1;
        }
    }
    if matches!(b.get(at), Some(b'e' | b'E')) {
        at += 1;
        if matches!(b.get(at), Some(b'+' | b'-')) {
            at += 1;
        }
        if !b.get(at).is_some_and(u8::is_ascii_digit) {
            return None;
        }
        while b.get(at).is_some_and(u8::is_ascii_digit) {
            at += 1;
        }
    }
    Some(at)
}

/// Skip one value without recursion; returns its end.
fn skip_value(b: &[u8], at: usize) -> Option<usize> {
    // Each open container: whether it is an object, and whether a member/element was read.
    let mut stack: Vec<bool> = Vec::new();
    let mut at = ws(b, at);
    loop {
        // Read one value at `at`.
        match *b.get(at)? {
            b'{' | b'[' => {
                let object = b[at] == b'{';
                at = ws(b, at + 1);
                let close = if object { b'}' } else { b']' };
                if b.get(at) == Some(&close) {
                    at += 1;
                } else {
                    stack.push(object);
                    if object {
                        if b.get(at) != Some(&b'"') {
                            return None;
                        }
                        at = string(b, at)?.0;
                        at = ws(b, at);
                        if b.get(at) != Some(&b':') {
                            return None;
                        }
                        at = ws(b, at + 1);
                    }
                    continue;
                }
            }
            b'"' => at = string(b, at)?.0,
            b't' if b[at..].starts_with(b"true") => at += 4,
            b'f' if b[at..].starts_with(b"false") => at += 5,
            b'n' if b[at..].starts_with(b"null") => at += 4,
            _ => at = number(b, at)?,
        }
        // After a value: close containers or move to the next member/element.
        loop {
            let Some(&object) = stack.last() else {
                return Some(at);
            };
            at = ws(b, at);
            match *b.get(at)? {
                b',' => {
                    at = ws(b, at + 1);
                    if object {
                        if b.get(at) != Some(&b'"') {
                            return None;
                        }
                        at = string(b, at)?.0;
                        at = ws(b, at);
                        if b.get(at) != Some(&b':') {
                            return None;
                        }
                        at = ws(b, at + 1);
                    }
                    break;
                }
                b'}' if object => {
                    stack.pop();
                    at += 1;
                }
                b']' if !object => {
                    stack.pop();
                    at += 1;
                }
                _ => return None,
            }
        }
    }
}

/// Top-level object members as `(key, value start, value end)`, the whole text validated.
fn scan(b: &[u8]) -> Option<Vec<(String, usize, usize)>> {
    let mut at = ws(b, 0);
    if b.get(at) != Some(&b'{') {
        // Validate anyway so non-object JSON and non-JSON both read as "no members".
        return None;
    }
    let mut members: Vec<(String, usize, usize)> = Vec::new();
    at = ws(b, at + 1);
    if b.get(at) == Some(&b'}') {
        at += 1;
    } else {
        loop {
            if b.get(at) != Some(&b'"') {
                return None;
            }
            let (end, key) = string(b, at)?;
            at = ws(b, end);
            if b.get(at) != Some(&b':') {
                return None;
            }
            let start = ws(b, at + 1);
            let value_end = skip_value(b, start)?;
            if let Some(existing) = members.iter_mut().find(|(k, _, _)| *k == key) {
                existing.1 = start;
                existing.2 = value_end;
            } else {
                members.push((key, start, value_end));
            }
            at = ws(b, value_end);
            match *b.get(at)? {
                b',' => at = ws(b, at + 1),
                b'}' => {
                    at += 1;
                    break;
                }
                _ => return None,
            }
        }
    }
    (ws(b, at) == b.len()).then_some(members)
}
