//! Port of `packages/storage/storage-json/src/format.ts`: the on-disk JSON unit format of the
//! JSON storage backend. A `single`-layout unit is one pretty-printed document with a unit
//! header; a `per-record` unit keeps one version-stamped document per record.
//!
//! Values are JSON data as JavaScript holds it ([`Data`]): UTF-16 strings (lone surrogates
//! kept), `f64` numbers (`-0`, NaN and infinities kept until `JSON.stringify` writes them), and
//! objects whose entries are in JavaScript enumeration order (array indexes first, ascending,
//! then insertion order). [`json_parse`] and [`json_stringify`] follow `JSON.parse` and
//! `JSON.stringify(value, null, 2)` over that model.

pub use super::js_data::js_string;
pub use super::js_data::{Data, Entries};
use super::js_ops::OBJECT_PROTOTYPE_MEMBERS;
use crate::scalar_ops::number_text;

/// The format's reads of a parsed document.
impl Data {
    /// `typeof value === 'object' && value !== null`.
    fn is_object(&self) -> bool {
        matches!(self, Data::Array(_) | Data::Object(_))
    }

    /// An own data property of an object (`undefined` elsewhere; arrays carry no named keys
    /// the format reads).
    fn own(&self, key: &str) -> Option<&Data> {
        match self {
            Data::Object(entries) => entries
                .iter()
                .find(|(k, _)| k.iter().copied().eq(key.encode_utf16()))
                .map(|(_, v)| v),
            _ => None,
        }
    }

    /// Moves an own data property out (leaving `undefined`), as the parsed document is dropped
    /// after the read.
    fn take_own(&mut self, key: &str) -> Option<Data> {
        match self {
            Data::Object(entries) => entries
                .iter_mut()
                .find(|(k, _)| k.iter().copied().eq(key.encode_utf16()))
                .map(|(_, v)| std::mem::take(v)),
            _ => None,
        }
    }
}

/// In-memory authoritative state of one unit; the file is its projection. `global` is `Null`
/// until first written. `tables` keeps `Map` insertion order.
#[derive(Clone, Debug, PartialEq)]
pub struct UnitState {
    pub version: f64,
    pub global: Data,
    pub tables: Vec<(Vec<u16>, Entries)>,
}

/// The parts of a `KvUnitDescriptor` the format reads. `name` and `version` are compared with
/// `!==` and written into messages with `String()`, so they keep the JavaScript value a caller
/// passed (a `String` and a `Number` in every typed caller).
#[derive(Clone, Debug, PartialEq)]
pub struct UnitDescriptor {
    pub name: Data,
    pub version: Data,
    pub tables: Vec<Vec<u16>>,
    pub compatible_versions: Option<Vec<f64>>,
}

/// `StorageErrorCode` values this format raises.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageErrorCode {
    VersionMismatch,
    MalformedMedium,
}

impl StorageErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            StorageErrorCode::VersionMismatch => "version-mismatch",
            StorageErrorCode::MalformedMedium => "malformed-medium",
        }
    }
}

/// `StorageError`: the stable `code`, the diagnostic message (UTF-16, it quotes the unit name)
/// and, for unparsable content, the `SyntaxError` `JSON.parse` threw as its `cause` (its
/// `String()` form, V8's wording).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorageError {
    pub code: StorageErrorCode,
    pub message: Vec<u16>,
    pub cause: Option<Vec<u16>>,
}

/// `JSON.stringify` refused a value: the `TypeError` message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StringifyError(pub &'static str);

const BIGINT: StringifyError = StringifyError("Do not know how to serialize a BigInt");

fn text(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// `serialize`: the pretty-printed whole-unit document with a trailing newline.
pub fn serialize(name: &[u16], state: &UnitState) -> Result<Vec<u16>, StringifyError> {
    // `tables[table] = Object.fromEntries(records)`: an ordinary assignment, so a table named
    // `__proto__` replaces the prototype instead of adding a property.
    let tables = state
        .tables
        .iter()
        .filter(|(table, _)| *table != text("__proto__"))
        .map(|(table, records)| {
            let records = Data::object_from_entries(records.iter().cloned());
            (table.clone(), records)
        });
    let header = Data::object_from_entries([
        (text("name"), Data::String(name.to_vec())),
        (text("version"), Data::Number(state.version)),
    ]);
    let document = Data::object_from_entries([
        (text("unit"), header),
        (text("global"), state.global.clone()),
        (text("tables"), Data::object_from_entries(tables)),
    ]);
    let mut out = json_stringify(&document)?.unwrap_or_else(|| text("undefined"));
    out.push(u16::from(b'\n'));
    Ok(out)
}

/// `serializeRecord`: one per-record document, `{ version, record }` pretty-printed, with a
/// trailing newline.
pub fn serialize_record(version: f64, value: &Data) -> Result<Vec<u16>, StringifyError> {
    let document = Data::object_from_entries([
        (text("version"), Data::Number(version)),
        (text("record"), value.clone()),
    ]);
    let mut out = json_stringify(&document)?.unwrap_or_else(|| text("undefined"));
    out.push(u16::from(b'\n'));
    Ok(out)
}

/// `parse`: file content to unit state, validating shape and version.
pub fn parse(source: &[u16], descriptor: &UnitDescriptor) -> Result<UnitState, StorageError> {
    let name = js_string(&descriptor.name);
    let fail = |code, detail: &[u16]| {
        let mut message = text("unit '");
        message.extend_from_slice(&name);
        message.extend(text("': "));
        message.extend_from_slice(detail);
        StorageError {
            code,
            message,
            cause: None,
        }
    };
    let malformed = |detail: &str| fail(StorageErrorCode::MalformedMedium, &text(detail));
    let Some(mut document) = json_parse(source) else {
        return Err(StorageError {
            cause: syntax_error(source),
            ..malformed("file is not valid JSON")
        });
    };
    if !document.is_object() {
        return Err(malformed("file is not a JSON object"));
    }
    let unit = document.own("unit");
    let header = unit.filter(|unit| unit.is_object()).and_then(|unit| {
        let named = strict_equals(
            unit.own("name").unwrap_or(&Data::Undefined),
            &descriptor.name,
        );
        match unit.own("version") {
            Some(Data::Number(version)) if named => Some(*version),
            _ => None,
        }
    });
    let version = header.ok_or_else(|| malformed("missing or foreign unit header"))?;
    let accepted = strict_equals(&Data::Number(version), &descriptor.version)
        || descriptor
            .compatible_versions
            .as_ref()
            .is_some_and(|versions| versions.iter().any(|v| same_value_zero(*v, version)));
    if !accepted {
        let mut detail = text(&format!(
            "stored version {} is not accepted by version ",
            number_text(version)
        ));
        detail.extend(js_string(&descriptor.version));
        return Err(fail(StorageErrorCode::VersionMismatch, &detail));
    }
    let mut tables = match document.take_own("tables") {
        Some(tables @ Data::Object(_)) => tables,
        _ => return Err(malformed("tables is not an object")),
    };
    let global = match document.take_own("global") {
        None | Some(Data::Undefined) => Data::Null,
        Some(value) => value,
    };
    let mut state = UnitState {
        version,
        global,
        tables: Vec::new(),
    };
    for table in &descriptor.tables {
        // A table named twice reads the same records again: `Map.set` keeps the first position
        // and an equal value, so the first read stands.
        if state.tables.iter().any(|(t, _)| t == table) {
            continue;
        }
        let records = match lookup(&tables, table) {
            Lookup::Absent => Vec::new(),
            Lookup::Own(Data::Object(_)) => take_entries(&mut tables, table).unwrap_or_default(),
            Lookup::PrototypeObject => Vec::new(),
            Lookup::Own(_) | Lookup::PrototypeFunction => {
                let mut message = text("unit '");
                message.extend_from_slice(&name);
                message.extend(text("': table '"));
                message.extend_from_slice(table);
                message.extend(text("' is not an object"));
                return Err(StorageError {
                    code: StorageErrorCode::MalformedMedium,
                    message,
                    cause: None,
                });
            }
        };
        state.tables.push((table.clone(), records));
    }
    Ok(state)
}

/// Moves the entries of the own object property `key` out of `object`.
fn take_entries(object: &mut Data, key: &[u16]) -> Option<Entries> {
    let Data::Object(entries) = object else {
        return None;
    };
    let (_, value) = entries.iter_mut().find(|(k, _)| k == key)?;
    match value {
        Data::Object(records) => Some(std::mem::take(records)),
        _ => None,
    }
}

/// The `String()` of the `SyntaxError` V8's `JSON.parse` throws for `source`.
fn syntax_error(source: &[u16]) -> Option<Vec<u16>> {
    use crate::experimental::liveshare_protocol::js_string;
    let message = crate::experimental::timeline::json::json_parse_error(&js_string::hold(source))?;
    Some(js_string::units(&message))
}

/// `parseRecord`: the record of a per-record document, or `Undefined` for a foreign one
/// (malformed, or stamped with a version outside `versions`).
pub fn parse_record(source: &[u16], versions: &[f64]) -> Data {
    let Some(mut document) = json_parse(source).filter(Data::is_object) else {
        return Data::Undefined;
    };
    match document.own("version") {
        Some(Data::Number(stamped)) if versions.iter().any(|v| same_value_zero(*v, *stamped)) => {
            document.take_own("record").unwrap_or(Data::Undefined)
        }
        _ => Data::Undefined,
    }
}

/// `a === b` for values that are not the same object (a parsed document never shares one with a
/// caller's descriptor).
fn strict_equals(a: &Data, b: &Data) -> bool {
    match (a, b) {
        (Data::Undefined, Data::Undefined) | (Data::Null, Data::Null) => true,
        (Data::Bool(a), Data::Bool(b)) => a == b,
        (Data::Number(a), Data::Number(b)) => a == b,
        (Data::String(a), Data::String(b)) | (Data::BigInt(a), Data::BigInt(b)) => a == b,
        _ => false,
    }
}

/// `Array.prototype.includes` equality.
fn same_value_zero(a: f64, b: f64) -> bool {
    a == b || (a.is_nan() && b.is_nan())
}

/// What `object[key]` reads on a plain object.
enum Lookup<'a> {
    Own(&'a Data),
    /// `__proto__`: `Object.prototype`, an object with no enumerable own properties.
    PrototypeObject,
    /// An `Object.prototype` method.
    PrototypeFunction,
    Absent,
}

fn lookup<'a>(object: &'a Data, key: &[u16]) -> Lookup<'a> {
    let own = match object {
        Data::Object(entries) => entries.iter().find(|(k, _)| k == key),
        _ => None,
    };
    if let Some((_, value)) = own {
        return Lookup::Own(value);
    }
    let member = OBJECT_PROTOTYPE_MEMBERS
        .iter()
        .find(|(member, _)| key.iter().copied().eq(member.encode_utf16()));
    match member {
        Some((_, None)) => Lookup::PrototypeObject,
        Some((_, Some(_))) => Lookup::PrototypeFunction,
        None => Lookup::Absent,
    }
}

/// `JSON.stringify(value, null, 2)`; `None` where it returns `undefined`.
pub fn json_stringify(value: &Data) -> Result<Option<Vec<u16>>, StringifyError> {
    let mut out = Vec::new();
    Ok(write_value(value, 0, &mut out)?.then_some(out))
}

const INDENT: usize = 2;

fn newline(depth: usize, out: &mut Vec<u16>) {
    out.push(u16::from(b'\n'));
    out.extend(std::iter::repeat_n(u16::from(b' '), INDENT * depth));
}

/// Writes `value`; `false` when it serializes to nothing (`undefined`).
fn write_value(value: &Data, depth: usize, out: &mut Vec<u16>) -> Result<bool, StringifyError> {
    match value {
        Data::Undefined => return Ok(false),
        Data::Null => out.extend(text("null")),
        Data::Bool(b) => out.extend(text(if *b { "true" } else { "false" })),
        Data::Number(n) if n.is_finite() => out.extend(text(&number_text(*n))),
        Data::Number(_) => out.extend(text("null")),
        Data::BigInt(_) => return Err(BIGINT),
        Data::String(s) => quote(s, out),
        Data::Array(items) => {
            if items.is_empty() {
                out.extend(text("[]"));
                return Ok(true);
            }
            out.push(u16::from(b'['));
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(u16::from(b','));
                }
                newline(depth + 1, out);
                if !write_value(item, depth + 1, out)? {
                    out.extend(text("null"));
                }
            }
            newline(depth, out);
            out.push(u16::from(b']'));
        }
        Data::Object(entries) => {
            let start = out.len();
            out.push(u16::from(b'{'));
            let mut any = false;
            for (key, item) in entries {
                let mark = out.len();
                if any {
                    out.push(u16::from(b','));
                }
                newline(depth + 1, out);
                quote(key, out);
                out.extend(text(": "));
                if write_value(item, depth + 1, out)? {
                    any = true;
                } else {
                    out.truncate(mark);
                }
            }
            if any {
                newline(depth, out);
                out.push(u16::from(b'}'));
            } else {
                out.truncate(start);
                out.extend(text("{}"));
            }
        }
    }
    Ok(true)
}

/// `QuoteJSONString`, well-formed: lone surrogates as `\uXXXX` escapes.
fn quote(s: &[u16], out: &mut Vec<u16>) {
    out.push(u16::from(b'"'));
    let mut index = 0;
    while index < s.len() {
        let unit = s[index];
        let escaped = match unit {
            0x08 => Some("\\b"),
            0x09 => Some("\\t"),
            0x0a => Some("\\n"),
            0x0c => Some("\\f"),
            0x0d => Some("\\r"),
            0x22 => Some("\\\""),
            0x5c => Some("\\\\"),
            _ => None,
        };
        if let Some(escaped) = escaped {
            out.extend(text(escaped));
        } else if unit < 0x20 {
            out.extend(text(&format!("\\u{unit:04x}")));
        } else if (0xd800..0xdc00).contains(&unit)
            && s.get(index + 1)
                .is_some_and(|n| (0xdc00..0xe000).contains(n))
        {
            out.extend_from_slice(&s[index..index + 2]);
            index += 1;
        } else if (0xd800..0xe000).contains(&unit) {
            out.extend(text(&format!("\\u{unit:04x}")));
        } else {
            out.push(unit);
        }
        index += 1;
    }
    out.push(u16::from(b'"'));
}

/// `JSON.parse(text)` without a reviver; `None` where it throws a `SyntaxError`. Iterative, so
/// nesting is bounded by memory, not by the stack.
pub fn json_parse(source: &[u16]) -> Option<Data> {
    /// An array or object still open, with the members read so far.
    enum Open {
        Array(Vec<Data>),
        Object(Entries, Vec<u16>),
    }
    let mut parser = Parser { s: source, at: 0 };
    let mut open: Vec<Open> = Vec::new();
    loop {
        parser.whitespace();
        let mut value = match u8::try_from(parser.peek()?).ok()? {
            b'{' => {
                parser.at += 1;
                parser.whitespace();
                if parser.eat(b'}') {
                    Data::Object(Vec::new())
                } else {
                    let key = parser.key()?;
                    open.push(Open::Object(Vec::new(), key));
                    continue;
                }
            }
            b'[' => {
                parser.at += 1;
                parser.whitespace();
                if parser.eat(b']') {
                    Data::Array(Vec::new())
                } else {
                    open.push(Open::Array(Vec::new()));
                    continue;
                }
            }
            b'"' => Data::String(parser.string()?),
            b't' => parser.literal("true", Data::Bool(true))?,
            b'f' => parser.literal("false", Data::Bool(false))?,
            b'n' => parser.literal("null", Data::Null)?,
            b'-' | b'0'..=b'9' => parser.number()?,
            _ => return None,
        };
        // Hand the finished value to the innermost open container, closing those it completes.
        loop {
            match open.last_mut() {
                None => {
                    parser.whitespace();
                    return (parser.at == source.len()).then_some(value);
                }
                Some(Open::Array(items)) => {
                    items.push(value);
                    parser.whitespace();
                    if parser.eat(b',') {
                        break;
                    }
                    if !parser.eat(b']') {
                        return None;
                    }
                    let Some(Open::Array(items)) = open.pop() else {
                        return None;
                    };
                    value = Data::Array(items);
                }
                Some(Open::Object(entries, key)) => {
                    entries.push((std::mem::take(key), value));
                    parser.whitespace();
                    if parser.eat(b',') {
                        parser.whitespace();
                        *key = parser.key()?;
                        break;
                    }
                    if !parser.eat(b'}') {
                        return None;
                    }
                    let Some(Open::Object(entries, _)) = open.pop() else {
                        return None;
                    };
                    value = Data::object_from_entries(entries);
                }
            }
        }
    }
}

struct Parser<'a> {
    s: &'a [u16],
    at: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u16> {
        self.s.get(self.at).copied()
    }

    fn whitespace(&mut self) {
        while matches!(self.peek(), Some(0x20 | 0x09 | 0x0a | 0x0d)) {
            self.at += 1;
        }
    }

    fn eat(&mut self, c: u8) -> bool {
        if self.peek() == Some(u16::from(c)) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn literal(&mut self, word: &str, value: Data) -> Option<Data> {
        let units = text(word);
        if self.s[self.at..].starts_with(&units) {
            self.at += units.len();
            Some(value)
        } else {
            None
        }
    }

    /// A member name and its `:` (the cursor on the name's opening quote).
    fn key(&mut self) -> Option<Vec<u16>> {
        if self.peek() != Some(u16::from(b'"')) {
            return None;
        }
        let key = self.string()?;
        self.whitespace();
        self.eat(b':').then_some(key)
    }

    fn digits(&mut self) -> usize {
        let start = self.at;
        while matches!(self.peek(), Some(0x30..=0x39)) {
            self.at += 1;
        }
        self.at - start
    }

    fn number(&mut self) -> Option<Data> {
        let start = self.at;
        self.eat(b'-');
        if self.eat(b'0') {
            if matches!(self.peek(), Some(0x30..=0x39)) {
                return None;
            }
        } else if self.digits() == 0 {
            return None;
        }
        if self.eat(b'.') && self.digits() == 0 {
            return None;
        }
        if self.eat(b'e') || self.eat(b'E') {
            if !self.eat(b'+') {
                self.eat(b'-');
            }
            if self.digits() == 0 {
                return None;
            }
        }
        let literal = String::from_utf16(&self.s[start..self.at]).ok()?;
        literal.parse::<f64>().ok().map(Data::Number)
    }

    /// A string token at the cursor (on its opening quote).
    fn string(&mut self) -> Option<Vec<u16>> {
        self.at += 1;
        let mut out = Vec::new();
        loop {
            let unit = self.peek()?;
            self.at += 1;
            match unit {
                0x22 => return Some(out),
                0x00..=0x1f => return None,
                0x5c => {
                    let escape = u8::try_from(self.peek()?).ok()?;
                    self.at += 1;
                    out.push(match escape {
                        b'"' => 0x22,
                        b'\\' => 0x5c,
                        b'/' => 0x2f,
                        b'b' => 0x08,
                        b'f' => 0x0c,
                        b'n' => 0x0a,
                        b'r' => 0x0d,
                        b't' => 0x09,
                        b'u' => {
                            let hex = self.s.get(self.at..self.at + 4)?;
                            let mut code = 0u16;
                            for &h in hex {
                                code =
                                    code * 16 + char::from_u32(u32::from(h))?.to_digit(16)? as u16;
                            }
                            self.at += 4;
                            code
                        }
                        _ => return None,
                    });
                }
                _ => out.push(unit),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }

    #[test]
    fn parse_keeps_first_position_and_last_value_and_orders_indexes() {
        let parsed = json_parse(&s(r#"{"b":1,"2":2,"b":3,"1":4}"#));
        let expected = Data::Object(vec![
            (s("1"), Data::Number(4.0)),
            (s("2"), Data::Number(2.0)),
            (s("b"), Data::Number(3.0)),
        ]);
        assert_eq!(parsed, Some(expected));
    }

    #[test]
    fn stringify_skips_undefined_and_escapes_lone_surrogates() {
        let value = Data::Object(vec![
            (s("a"), Data::Undefined),
            (s("b"), Data::String(vec![0xd800, 0x41])),
            (
                s("c"),
                Data::Array(vec![Data::Undefined, Data::Number(-0.0)]),
            ),
        ]);
        let text = String::from_utf16(&json_stringify(&value).unwrap().unwrap()).unwrap();
        assert_eq!(
            text,
            "{\n  \"b\": \"\\ud800A\",\n  \"c\": [\n    null,\n    0\n  ]\n}"
        );
    }
}
