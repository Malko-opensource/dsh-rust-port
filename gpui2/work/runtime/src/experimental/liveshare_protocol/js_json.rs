//! JavaScript `JSON` semantics over `serde_json::Value`.
//!
//! Two kinds of JSON value meet here, and the types keep them apart:
//! - [`JsJson`] is JSON as JavaScript holds it: its strings and member names are held text
//!   ([`super::js_string`]), so a lone surrogate survives, and a number past the double range is
//!   `Infinity` (held as [`INFINITY`] / [`NEG_INFINITY`]). [`parse`] makes one; [`stringify`] and
//!   [`stringify_pretty`] write one; [`JsJson::from_plain`] brings an ordinary Rust value in.
//! - A plain `Value` holds ordinary Rust strings. [`parse_plain`] reads JSON into one (each lone
//!   unit becomes U+FFFD, `Infinity` becomes `null`); [`stringify_plain`] writes one, so a literal
//!   U+FDD0 in it is never read as a held unit.
//!
//! Both readers and writers work without recursion:
//! - `JSON.parse` numbers become IEEE doubles (`9007199254740993` → `9007199254740992`, `1.0` →
//!   `1`), a repeated key keeps its first position and its last value, and object members come in
//!   JavaScript enumeration order (array-index keys first, ascending, then insertion order);
//! - `JSON.stringify` numbers print with ECMAScript `Number#toString` (`1e21` → `1e+21`), lone
//!   units as `\udXXX`, members in enumeration order, `Infinity` as `null`.
//!
//! There is no nesting limit: V8's `JSON.parse` has none, so a frame nested any depth is read and
//! carried whole. Code that mirrors a recursive step of the original checks [`depth`] and fails
//! loudly where V8 runs out of stack.

use serde_json::{Map, Value};

use super::js_string;
use super::number_text;

/// `Infinity` as held JSON stores it: a marker that held text never puts before `I`.
pub const INFINITY: &str = "\u{FDD0}Infinity";
/// `-Infinity` as held JSON stores it.
pub const NEG_INFINITY: &str = "\u{FDD0}-Infinity";

/// The infinity a held value stands for, if it is one.
pub fn infinity(value: &Value) -> Option<f64> {
    match value.as_str() {
        Some(INFINITY) => Some(f64::INFINITY),
        Some(NEG_INFINITY) => Some(f64::NEG_INFINITY),
        _ => None,
    }
}

/// `typeof value === 'string'` over held JSON: a string other than the `Infinity` sentinels.
pub fn js_str(value: &Value) -> Option<&str> {
    value.as_str().filter(|_| infinity(value).is_none())
}

/// Whether held `value` is a JavaScript string (see [`js_str`]).
pub fn is_js_string(value: &Value) -> bool {
    js_str(value).is_some()
}

/// The number a held value stands for (`typeof value === 'number'`), `Infinity` included.
pub fn js_number(value: &Value) -> Option<f64> {
    value.as_f64().or_else(|| infinity(value))
}

/// JSON as JavaScript holds it: held strings and member names, `Infinity` kept. Dropping and
/// cloning work without recursion, so a value of any depth is safe to carry.
pub struct JsJson(Value);

impl JsJson {
    /// An ordinary Rust value: each literal U+FDD0 is held as itself, never read as a lone unit.
    pub fn from_plain(mut value: Value) -> Self {
        let doubled = |text: &str| {
            text.contains(js_string::MARK)
                .then(|| text.replace(js_string::MARK, "\u{FDD0}\u{FDD0}"))
        };
        map_strings(&mut value, &doubled);
        Self(value)
    }

    /// A value whose strings are already held text (built inside a held domain such as Timeline's
    /// state, or taken from another [`JsJson`]).
    pub fn from_held(value: Value) -> Self {
        Self(value)
    }

    pub fn as_held(&self) -> &Value {
        &self.0
    }

    pub fn held_mut(&mut self) -> &mut Value {
        &mut self.0
    }

    pub fn into_held(mut self) -> Value {
        std::mem::take(&mut self.0)
    }

    /// The value with ordinary Rust strings: each lone unit becomes U+FFFD (as a UTF-8 encoder
    /// writes it) and `Infinity` becomes `null` (as `JSON.stringify` writes it).
    pub fn into_plain(self) -> Value {
        let mut value = self.into_held();
        let mut stack = vec![&mut value];
        while let Some(value) = stack.pop() {
            match value {
                Value::String(text) if text == INFINITY || text == NEG_INFINITY => {
                    *value = Value::Null;
                }
                Value::String(text) => {
                    if text.contains(js_string::MARK) {
                        *text = js_string::well_formed(text);
                    }
                }
                Value::Array(items) => stack.extend(items.iter_mut()),
                Value::Object(map) => {
                    rename_keys(map, &|key| {
                        key.contains(js_string::MARK)
                            .then(|| js_string::well_formed(key))
                    });
                    stack.extend(map.values_mut());
                }
                _ => {}
            }
        }
        value
    }
}

impl std::ops::Deref for JsJson {
    type Target = Value;
    fn deref(&self) -> &Value {
        &self.0
    }
}

impl PartialEq for JsJson {
    fn eq(&self, other: &Self) -> bool {
        deep_eq(&self.0, &other.0)
    }
}

/// `Value` equality (members in any order) without recursion.
pub fn deep_eq(a: &Value, b: &Value) -> bool {
    let mut stack = vec![(a, b)];
    while let Some((a, b)) = stack.pop() {
        match (a, b) {
            (Value::Array(x), Value::Array(y)) => {
                if x.len() != y.len() {
                    return false;
                }
                stack.extend(x.iter().zip(y));
            }
            (Value::Object(x), Value::Object(y)) => {
                if x.len() != y.len() {
                    return false;
                }
                for (key, value) in x {
                    let Some(other) = y.get(key) else {
                        return false;
                    };
                    stack.push((value, other));
                }
            }
            (Value::Array(_) | Value::Object(_), _) | (_, Value::Array(_) | Value::Object(_)) => {
                return false;
            }
            (x, y) => {
                if x != y {
                    return false;
                }
            }
        }
    }
    true
}

/// JSON read with [`parse_plain`]: an ordinary Rust value that drops and compares without
/// recursion. [`PlainJson::into_value`] hands the value over for code that keeps it.
pub struct PlainJson(Value);

impl PlainJson {
    pub fn into_value(mut self) -> Value {
        std::mem::take(&mut self.0)
    }
}

impl std::ops::Deref for PlainJson {
    type Target = Value;
    fn deref(&self) -> &Value {
        &self.0
    }
}

impl Drop for PlainJson {
    fn drop(&mut self) {
        dispose(std::mem::take(&mut self.0));
    }
}

impl PartialEq for PlainJson {
    fn eq(&self, other: &Self) -> bool {
        deep_eq(&self.0, &other.0)
    }
}

impl std::fmt::Debug for PlainJson {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&stringify_plain(&self.0))
    }
}

impl Clone for JsJson {
    fn clone(&self) -> Self {
        Self(deep_clone(&self.0))
    }
}

impl Drop for JsJson {
    fn drop(&mut self) {
        dispose(std::mem::take(&mut self.0));
    }
}

impl std::fmt::Debug for JsJson {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&stringify(self))
    }
}

/// Rewrite every string and member name `f` changes, without recursion.
fn map_strings(value: &mut Value, f: &dyn Fn(&str) -> Option<String>) {
    let mut stack = vec![value];
    while let Some(value) = stack.pop() {
        match value {
            Value::String(text) => {
                if let Some(changed) = f(text) {
                    *text = changed;
                }
            }
            Value::Array(items) => stack.extend(items.iter_mut()),
            Value::Object(map) => {
                rename_keys(map, f);
                stack.extend(map.values_mut());
            }
            _ => {}
        }
    }
}

/// Rename the members `f` changes, keeping their order.
fn rename_keys(map: &mut Map<String, Value>, f: &dyn Fn(&str) -> Option<String>) {
    if !map.keys().any(|key| f(key).is_some()) {
        return;
    }
    let old = std::mem::take(map);
    for (key, value) in old {
        let key = f(&key).unwrap_or(key);
        if let Some(replaced) = map.insert(key, value) {
            dispose(replaced);
        }
    }
}

/// `JSON.stringify(value)`.
pub fn stringify(value: &JsJson) -> String {
    stringify_held(&value.0)
}

/// `JSON.stringify(value, null, 2)`.
pub fn stringify_pretty(value: &JsJson) -> String {
    stringify_held_pretty(&value.0)
}

/// [`stringify`] of a value inside a held domain (Timeline's state), whose strings are held text
/// by construction.
pub fn stringify_held(value: &Value) -> String {
    let mut out = String::new();
    write(value, None, true, &mut out);
    out
}

/// [`stringify_pretty`] of a value inside a held domain.
pub fn stringify_held_pretty(value: &Value) -> String {
    let mut out = String::new();
    write(value, Some(2), true, &mut out);
    out
}

/// `JSON.stringify(value)` of an ordinary Rust value.
pub fn stringify_plain(value: &Value) -> String {
    let mut out = String::new();
    write(value, None, false, &mut out);
    out
}

/// `JSON.stringify(value, null, 2)` of an ordinary Rust value.
pub fn stringify_plain_pretty(value: &Value) -> String {
    let mut out = String::new();
    write(value, Some(2), false, &mut out);
    out
}

/// Nesting depth (a scalar is 0, `[]` is 1), without recursion.
pub fn depth(value: &Value) -> usize {
    depth_omitting(value, None)
}

/// [`depth`] with the members named `omit` left out at every level, without visiting them.
pub fn depth_omitting(value: &Value, omit: Option<&str>) -> usize {
    let mut deepest = 0;
    let mut stack = vec![(value, 0)];
    while let Some((value, at)) = stack.pop() {
        let children: Box<dyn Iterator<Item = &Value>> = match value {
            Value::Array(items) => Box::new(items.iter()),
            Value::Object(map) => Box::new(
                map.iter()
                    .filter(|(key, _)| Some(key.as_str()) != omit)
                    .map(|(_, child)| child),
            ),
            _ => continue,
        };
        deepest = deepest.max(at + 1);
        stack.extend(children.map(|child| (child, at + 1)));
    }
    deepest
}

/// V8's `RangeError` message for a stack overflow.
pub const STACK_OVERFLOW: &str = "Maximum call stack size exceeded";

/// Nesting at which V8's recursive (slow-path) `JSON.stringify` overflows, counted in arrays and
/// ordinary objects. An APPROXIMATION: the exact limit depends on the engine, its flags and the
/// stack already in use, and it moves by a few levels from run to run. The constants are the
/// lowest last-passing depths measured.
///
/// Measured on this machine with Node 26.13.1: `JSON.stringify(JSON.parse(text))`, one fresh
/// `node` process per run, binary search on the depth (the second figure is Codex a8's):
/// - `JSON.stringify(v, null, 2)` (recursive): `[[...1...]]` last passed at 5,611 to 5,622 levels
///   (5,416 under vitest, 16,382 in a `worker_thread`).
/// - `JSON.stringify(v)` takes V8's iterative fast path (300,000 levels passed), unless the value
///   holds one of the bailouts below, which sends the whole call to the recursive path: there
///   arrays and ordinary objects last passed at 5,611 to 5,623 levels.
/// - An object with an array-index key, or with 128 or more properties, costs about twice an
///   ordinary level: nested `{"0":...}` last passed at 2,684 to 2,689, nested 128-property objects
///   at 2,682 (Codex a9, literal members) to 2,689, and nested `[{"0":...}]` pairs at 1,815 to
///   1,819.
pub const STRINGIFY_STACK_LEVELS: u64 = 5_611;
/// Element-keyed or many-property objects that fill the same stack (see
/// [`STRINGIFY_STACK_LEVELS`]).
const STRINGIFY_ELEMENT_LEVELS: u64 = 2_682;
/// Objects with at least this many properties are not taken by the fast path. Measured: `k0` to
/// `k126` (127) beside a 10,000-deep array passes, 128 throws. V8 counts the members in the
/// source text, so repeated keys count; the port sees only the distinct ones.
const STRINGIFY_FAST_PROPERTIES: usize = 128;

/// Own keys that send V8's compact `JSON.stringify` off its fast path. Probed on Node 26.13.1 as
/// `{key:null,"x":D}`, `D` 10,000 nested arrays, `JSON.stringify(JSON.parse(text))`: every own
/// string-keyed property name of the global object, of each global constructor and its
/// prototype, of `Object`, `Array`, `Function`, iterator, generator, async-function and typed-array
/// prototypes, `Reflect`, `JSON`, `Math`, `Atomics` and `Intl`, the well-known symbols'
/// descriptions, a list of descriptor and module words (`set`, `then`, `value`, `writable`,
/// `constructor`, `__proto__`, `length`, `prototype`, ...), and every name of one to three
/// lowercase letters (over 19,000 names, in runs of 1,084 and 18,306). Only these two, besides
/// array indices, threw.
/// Objects with these keys cost an ordinary level on the recursive path (`{"get":...}` chains
/// last passed at 5,620).
const STRINGIFY_SLOW_KEYS: [&str; 2] = ["get", "toJSON"];

/// Whether V8's `JSON.stringify` (with a gap when `pretty`) would throw `RangeError` for this
/// value (see [`STRINGIFY_STACK_LEVELS`]). Every port write or send of carried JSON checks this
/// before its side effect, as the original's `JSON.stringify` fails before the write.
///
/// The compact fast path is modelled for the V8 bailouts measured on Node 26.13.1 only, each of
/// which sends the whole call to the recursive path (a deep array beside or above the object
/// throws):
/// - an object with an array-index key (`{"0":…}`);
/// - an object with an own key in [`STRINGIFY_SLOW_KEYS`], whatever its value
///   (`{"toJSON":null,…}`, `{"get":null,…}`; `ToJSON`, `Get` and string values do not count);
/// - an object with 128 or more properties;
/// - the first string the output needs two bytes per unit for (a code unit above U+00FF; keys
///   and string values in output order) being an object key whose value is an array:
///   `{"Ā":[…]}` throws, `{"Ā":{…}}`, `{"Ā":1}` and a two-byte string value before it do not.
///
/// Other engine-internal bailouts are a known difference.
pub fn stringify_overflows(value: &Value, pretty: bool) -> bool {
    let costly = |map: &Map<String, Value>| {
        map.len() >= STRINGIFY_FAST_PROPERTIES || map.keys().any(|key| array_index(key).is_some())
    };
    if !pretty && !fast_path_bails_out(value) {
        return false;
    }
    // Stack cost along each path: an ordinary level fills 1/5,611 of the stack, a costly object
    // 1/2,682; in units of 1/(5,611 * 2,682).
    let budget = STRINGIFY_STACK_LEVELS * STRINGIFY_ELEMENT_LEVELS;
    let mut stack = vec![(value, 0u64)];
    while let Some((value, used)) = stack.pop() {
        let used = match value {
            Value::Array(_) => used + STRINGIFY_ELEMENT_LEVELS,
            Value::Object(map) if costly(map) => used + STRINGIFY_STACK_LEVELS,
            Value::Object(_) => used + STRINGIFY_ELEMENT_LEVELS,
            _ => continue,
        };
        if used > budget {
            return true;
        }
        match value {
            Value::Array(items) => stack.extend(items.iter().map(|item| (item, used))),
            Value::Object(map) => stack.extend(map.values().map(|item| (item, used))),
            _ => {}
        }
    }
    false
}

/// Whether V8's compact `JSON.stringify` fast path gives up on this value (the measured bailouts
/// listed on [`stringify_overflows`]). Walks in output order, without recursion.
fn fast_path_bails_out(value: &Value) -> bool {
    enum Step<'a> {
        Value(&'a Value),
        Member(&'a str, &'a Value),
    }
    let two_byte = |text: &str| text.chars().any(|c| u32::from(c) > 0xFF);
    let mut seen_two_byte = false;
    let mut stack = vec![Step::Value(value)];
    while let Some(step) = stack.pop() {
        match step {
            Step::Value(Value::Array(items)) => {
                stack.extend(items.iter().rev().map(Step::Value));
            }
            Step::Value(Value::Object(map)) => {
                if map.len() >= STRINGIFY_FAST_PROPERTIES
                    || map.keys().any(|key| {
                        STRINGIFY_SLOW_KEYS.contains(&key.as_str()) || array_index(key).is_some()
                    })
                {
                    return true;
                }
                stack.extend(
                    map.iter()
                        .rev()
                        .map(|(key, child)| Step::Member(key, child)),
                );
            }
            Step::Value(value) => {
                // `js_str`: a held `Infinity` is a number, written `null`.
                if !seen_two_byte && js_str(value).is_some_and(two_byte) {
                    seen_two_byte = true;
                }
            }
            Step::Member(key, child) => {
                if !seen_two_byte && two_byte(key) {
                    if child.is_array() {
                        return true;
                    }
                    seen_two_byte = true;
                }
                stack.push(Step::Value(child));
            }
        }
    }
    false
}

/// A canonical array index (`0` ..= `2^32 - 2`), which JavaScript enumerates first.
fn array_index(key: &str) -> Option<u32> {
    if key.is_empty() || key.len() > 10 || !key.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if key.len() > 1 && key.starts_with('0') {
        return None;
    }
    key.parse::<u64>()
        .ok()
        .filter(|&n| n < u64::from(u32::MAX))
        .map(|n| n as u32)
}

/// Object members in JavaScript enumeration order.
pub fn ordered_members(map: &Map<String, Value>) -> Vec<(&String, &Value)> {
    let mut members: Vec<(&String, &Value)> = map.iter().collect();
    if members.iter().any(|(key, _)| array_index(key).is_some()) {
        // Stable: non-index keys keep insertion order after every index key.
        members.sort_by_key(|(key, _)| array_index(key).map_or((1, 0), |n| (0, n)));
    }
    members
}

fn reorder(map: Map<String, Value>) -> Map<String, Value> {
    if !map.keys().any(|key| array_index(key).is_some()) {
        return map;
    }
    let mut members: Vec<(String, Value)> = map.into_iter().collect();
    members.sort_by_key(|(key, _)| array_index(key).map_or((1, 0), |n| (0, n)));
    members.into_iter().collect()
}

fn newline(indent: Option<usize>, depth: usize, out: &mut String) {
    if let Some(width) = indent {
        out.push('\n');
        for _ in 0..width * depth {
            out.push(' ');
        }
    }
}

fn scalar(value: &Value, held: bool, out: &mut String) {
    match value {
        Value::String(text) if held && (text == INFINITY || text == NEG_INFINITY) => {
            out.push_str("null")
        }
        Value::String(text) if !held => js_string::quote_plain_into(text, out),
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => match n.as_f64() {
            Some(f) if f.is_finite() => out.push_str(&number_text(f)),
            _ => out.push_str("null"),
        },
        Value::String(s) => js_string::quote_into(s, out),
        Value::Array(_) | Value::Object(_) => unreachable!("containers are written by `write`"),
    }
}

enum Open<'a> {
    Array(std::slice::Iter<'a, Value>),
    Object(std::vec::IntoIter<(&'a String, &'a Value)>),
}

fn write(value: &Value, indent: Option<usize>, held: bool, out: &mut String) {
    let mut stack: Vec<(Open, bool)> = Vec::new();
    let mut next = Some(value);
    loop {
        if let Some(value) = next.take() {
            match value {
                Value::Array(items) if items.is_empty() => out.push_str("[]"),
                Value::Object(map) if map.is_empty() => out.push_str("{}"),
                Value::Array(items) => {
                    out.push('[');
                    stack.push((Open::Array(items.iter()), true));
                }
                Value::Object(map) => {
                    out.push('{');
                    stack.push((Open::Object(ordered_members(map).into_iter()), true));
                }
                scalar_value => scalar(scalar_value, held, out),
            }
        }
        let depth = stack.len();
        let Some((open, first)) = stack.last_mut() else {
            return;
        };
        let item = match open {
            Open::Array(items) => items.next().map(|item| (None, item)),
            Open::Object(members) => members.next().map(|(key, item)| (Some(key), item)),
        };
        match item {
            Some((key, item)) => {
                if !*first {
                    out.push(',');
                }
                *first = false;
                newline(indent, depth, out);
                if let Some(key) = key {
                    if held {
                        js_string::quote_into(key, out);
                    } else {
                        js_string::quote_plain_into(key, out);
                    }
                    out.push(':');
                    if indent.is_some() {
                        out.push(' ');
                    }
                }
                next = Some(item);
            }
            None => {
                let object = matches!(open, Open::Object(_));
                stack.pop();
                newline(indent, depth - 1, out);
                out.push(if object { '}' } else { ']' });
            }
        }
    }
}

/// `JSON.parse(text)`; `None` when `JSON.parse` throws.
pub fn parse(text: &str) -> Option<JsJson> {
    parse_held(text)
}

/// `JSON.parse(text)` into an ordinary Rust value (see [`JsJson::into_plain`]).
pub fn parse_plain(text: &str) -> Option<PlainJson> {
    parse(text).map(|value| PlainJson(value.into_plain()))
}

fn parse_held(text: &str) -> Option<JsJson> {
    let b = text.as_bytes();
    // Open containers: the array or object so far, and the pending key of an object. Every value
    // in hand is a `JsJson`, so any early return (a syntax error, trailing text) drops what was
    // built without recursion.
    let mut stack: Vec<(JsJson, Option<String>)> = Vec::new();
    let mut at = ws(b, 0);
    loop {
        // Read one value at `at`.
        let mut value = JsJson(match *b.get(at)? {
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
                    if open == b'{' {
                        let (end, key) = member_key(b, at)?;
                        at = end;
                        stack.push((JsJson(Value::Object(Map::new())), Some(key)));
                    } else {
                        stack.push((JsJson(Value::Array(Vec::new())), None));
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
                let n: f64 = std::str::from_utf8(&b[at..end]).ok()?.parse().ok()?;
                at = end;
                number_value(n)
            }
        });
        // Place the value, then close containers or move to the next member or element.
        loop {
            let Some((container, key)) = stack.last_mut() else {
                return (ws(b, at) == b.len()).then_some(value);
            };
            let object = container.is_object();
            match container.held_mut() {
                Value::Object(map) => {
                    let key = key.take()?;
                    if let Some(old) = map.insert(key, value.into_held()) {
                        dispose(old);
                    }
                }
                Value::Array(items) => items.push(value.into_held()),
                _ => return None,
            }
            at = ws(b, at);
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
            value = JsJson(match stack.pop()?.0.into_held() {
                Value::Object(map) => Value::Object(reorder(map)),
                other => other,
            });
        }
    }
}

/// A parsed number as `JSON.parse` holds it: an IEEE double (an integral one stored as an
/// integer, `-0` kept), [`INFINITY`] past the double range.
pub fn number_value(n: f64) -> Value {
    if n.is_infinite() {
        Value::from(if n > 0.0 { INFINITY } else { NEG_INFINITY })
    } else if n == 0.0 && n.is_sign_negative() {
        serde_json::Number::from_f64(n).map_or(Value::Null, Value::Number)
    } else if n.is_finite() && n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 {
        Value::from(n as i64)
    } else {
        serde_json::Number::from_f64(n).map_or(Value::Null, Value::Number)
    }
}

/// Drop a value without recursion.
pub fn dispose(value: Value) {
    let mut stack = vec![value];
    while let Some(value) = stack.pop() {
        match value {
            Value::Array(items) => stack.extend(items),
            Value::Object(map) => stack.extend(map.into_iter().map(|(_, v)| v)),
            _ => {}
        }
    }
}

/// Clone a value without recursion.
pub fn deep_clone(value: &Value) -> Value {
    deep_clone_omitting(value, None)
}

/// [`deep_clone`] leaving out the members named `omit` at every level, without visiting them.
pub fn deep_clone_omitting(value: &Value, omit: Option<&str>) -> Value {
    enum Build<'a> {
        Array(std::slice::Iter<'a, Value>, Vec<Value>),
        Object(
            serde_json::map::Iter<'a>,
            Map<String, Value>,
            Option<String>,
        ),
    }
    let mut stack: Vec<Build> = Vec::new();
    let mut next = Some(value);
    loop {
        let mut done = match next.take() {
            Some(Value::Array(items)) => {
                stack.push(Build::Array(items.iter(), Vec::with_capacity(items.len())));
                None
            }
            Some(Value::Object(map)) => {
                stack.push(Build::Object(map.iter(), Map::new(), None));
                None
            }
            Some(scalar_value) => Some(scalar_value.clone()),
            None => None,
        };
        loop {
            let Some(top) = stack.last_mut() else {
                return done.expect("the root is complete");
            };
            if let Some(value) = done.take() {
                match top {
                    Build::Array(_, out) => out.push(value),
                    Build::Object(_, out, key) => {
                        out.insert(key.take().expect("a pending key"), value);
                    }
                }
            }
            let item = match top {
                Build::Array(items, _) => items.next(),
                Build::Object(members, _, key) => members
                    .find(|(k, _)| Some(k.as_str()) != omit)
                    .map(|(k, v)| {
                        *key = Some(k.clone());
                        v
                    }),
            };
            if let Some(item) = item {
                next = Some(item);
                break;
            }
            done = Some(match stack.pop().expect("checked") {
                Build::Array(_, out) => Value::Array(out),
                Build::Object(_, out, _) => Value::Object(out),
            });
        }
    }
}

/// [`deep_clone`] of an object's members.
pub fn deep_clone_map(map: &Map<String, Value>) -> Map<String, Value> {
    map.iter()
        .map(|(key, value)| (key.clone(), deep_clone(value)))
        .collect()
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

fn ws(b: &[u8], mut at: usize) -> usize {
    while at < b.len() && matches!(b[at], b' ' | b'\t' | b'\n' | b'\r') {
        at += 1;
    }
    at
}

/// One JSON string starting at `at` (`"`); returns its end and its held text.
fn string(b: &[u8], at: usize) -> Option<(usize, String)> {
    let start = at + 1;
    let mut at = start;
    let mut escaped = false;
    loop {
        match *b.get(at)? {
            b'"' => break,
            b'\\' => {
                escaped = true;
                match *b.get(at + 1)? {
                    b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => at += 2,
                    b'u' => {
                        if !b.get(at + 2..at + 6)?.iter().all(u8::is_ascii_hexdigit) {
                            return None;
                        }
                        at += 6;
                    }
                    _ => return None,
                }
            }
            c if c < 0x20 => return None,
            _ => at += 1,
        }
    }
    let body = std::str::from_utf8(&b[start..at]).ok()?;
    let end = at + 1;
    if !escaped {
        if body.contains(js_string::MARK) {
            return Some((
                end,
                js_string::hold(&body.encode_utf16().collect::<Vec<_>>()),
            ));
        }
        return Some((end, body.to_owned()));
    }
    let mut units: Vec<u16> = Vec::with_capacity(body.len());
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            let mut buf = [0u16; 2];
            units.extend_from_slice(c.encode_utf16(&mut buf));
            continue;
        }
        units.push(match chars.next()? {
            'u' => {
                let hex: String = chars.by_ref().take(4).collect();
                u16::from_str_radix(&hex, 16).ok()?
            }
            'b' => 8,
            'f' => 12,
            'n' => 10,
            'r' => 13,
            't' => 9,
            other => other as u16,
        });
    }
    Some((end, js_string::hold(&units)))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_follows_json_parse() {
        let value = parse(
            r#"{"b":1,"2":2,"a":1.0,"1":3e0,"b":-0,"x":"\ud83d","big":1e400,"small":-1e400}"#,
        )
        .unwrap();
        assert_eq!(
            stringify(&value),
            r#"{"1":3,"2":2,"b":0,"a":1,"x":"\ud83d","big":null,"small":null}"#
        );
        assert_eq!(value["a"].as_u64(), Some(1));
        assert!(value["b"].as_f64().unwrap().is_sign_negative());
        assert_eq!(js_string::units(value["x"].as_str().unwrap()), vec![0xD83D]);
        assert_eq!(infinity(&value["big"]), Some(f64::INFINITY));
        assert_eq!(infinity(&value["small"]), Some(f64::NEG_INFINITY));
        let plain = value.clone().into_plain();
        assert_eq!(plain["x"], "\u{FFFD}");
        assert_eq!(plain["big"], Value::Null);
        assert_eq!(
            stringify(&parse("9007199254740993").unwrap()),
            "9007199254740992"
        );
        for bad in [
            "",
            "{",
            "[1,]",
            "{\"a\" 1}",
            "\"\\x\"",
            "01",
            "1.",
            "\"\u{1}\"",
        ] {
            assert!(parse(bad).is_none(), "{bad}");
        }
    }

    /// Codex a4: plain text is never read as held, whatever it contains.
    #[test]
    fn plain_text_is_never_read_as_held() {
        let literal = "\u{FDD0}\u{F0000}";
        let plain = serde_json::json!({"t": literal, literal: 1, "i": INFINITY});
        let expected = format!("{{\"t\":\"{literal}\",\"{literal}\":1,\"i\":\"{INFINITY}\"}}");
        assert_eq!(stringify_plain(&plain), expected);
        let held = JsJson::from_plain(plain.clone());
        assert_eq!(stringify(&held), expected);
        assert_eq!(
            js_string::units(held["t"].as_str().unwrap()),
            [0xFDD0, 0xDB80, 0xDC00]
        );
        assert_eq!(held.clone().into_plain(), plain);
        // The same text read from JSON stays two characters.
        let parsed = parse(&expected).unwrap();
        assert_eq!(parsed, held);
        assert!(deep_eq(&parse_plain(&expected).unwrap(), &plain));
    }

    /// Codex a4: `JSON.parse` has no nesting limit; a deep value is read, carried and written whole.
    #[test]
    fn deep_text_is_read_and_written_without_recursion() {
        let levels = 100_000;
        let text = format!("{}42{}", "[".repeat(levels), "]".repeat(levels));
        let value = parse(&text).unwrap();
        assert_eq!(depth(&value), levels);
        let copy = value.clone();
        assert_eq!(stringify(&copy), text);
        // `JSON.stringify(v, null, 2)` is recursive in V8 and overflows here;
        // pretty text is quadratic in the depth (two spaces per level per
        // line, ~2e10 bytes at this depth), so it is written whole at the
        // deepest nesting V8 writes it.
        assert!(stringify_overflows(&copy, true));
        let pretty_levels = STRINGIFY_STACK_LEVELS as usize;
        let pretty = parse(&format!("{}42{}", "[".repeat(pretty_levels), "]".repeat(pretty_levels))).unwrap();
        assert!(!stringify_overflows(&pretty, true));
        let mut expected = String::new();
        for level in 1..=pretty_levels {
            expected.push('[');
            expected.push('\n');
            expected.push_str(&" ".repeat(2 * level));
        }
        expected.push_str("42");
        for level in (0..pretty_levels).rev() {
            expected.push('\n');
            expected.push_str(&" ".repeat(2 * level));
            expected.push(']');
        }
        assert_eq!(stringify_pretty(&pretty), expected);
        drop(copy);
        let plain = value.into_plain();
        assert_eq!(depth(&plain), levels);
        dispose(plain);
    }

    /// Codex a7 and a8: the thresholds and fast-path bailouts measured on Node 26.13.1 (see
    /// `STRINGIFY_STACK_LEVELS` and `stringify_overflows`), at the model's boundaries.
    #[test]
    fn stringify_overflows_where_v8_measured() {
        let nest = |n: usize, inner: &str| format!("{}{inner}{}", "[".repeat(n), "]".repeat(n));
        let arrays = |n: usize| parse(&nest(n, "1")).unwrap();
        let chain = |n: usize, open: &str, close: &str| {
            parse(&format!("{}1{}", open.repeat(n), close.repeat(n))).unwrap()
        };
        let compact = |text: &str| stringify_overflows(&parse(text).unwrap(), false);
        let deep = nest(10_000, "1");
        let members = |count: usize| {
            (0..count)
                .map(|i| format!(r#""k{i}":0,"#))
                .collect::<String>()
        };

        // Pretty output is always recursive; compact plain nesting never is.
        assert!(!stringify_overflows(&arrays(5_611), true));
        assert!(stringify_overflows(&arrays(5_612), true));
        assert!(!stringify_overflows(&arrays(300_000), false));
        // Array-index keys: the whole call goes recursive; such objects cost about two levels.
        assert!(!stringify_overflows(&chain(2_682, r#"{"0":"#, "}"), false));
        assert!(stringify_overflows(&chain(2_683, r#"{"0":"#, "}"), false));
        assert!(stringify_overflows(&chain(2_683, r#"{"0":"#, "}"), true));
        assert!(!stringify_overflows(
            &chain(1_814, r#"[{"0":"#, "}]"),
            false
        ));
        assert!(stringify_overflows(&chain(1_815, r#"[{"0":"#, "}]"), false));
        assert!(!compact(&nest(5_608, r#"{"0":1}"#)));
        assert!(compact(&nest(5_609, r#"{"0":1}"#)));

        // An own `toJSON` key, whatever its value (Codex a8's first counterexample).
        assert!(compact(&format!(r#"{{"toJSON":null,"x":{deep}}}"#)));
        assert!(!compact(&format!(
            r#"{{"toJSON":null,"x":{}}}"#,
            nest(5_610, "1")
        )));
        assert!(compact(&format!(
            r#"{{"toJSON":null,"x":{}}}"#,
            nest(5_611, "1")
        )));
        assert!(compact(&format!(r#"{{"toJSON":"s","x":{deep}}}"#)));
        assert!(compact(&nest(10_000, r#"{"toJSON":null}"#)));
        assert!(!stringify_overflows(
            &chain(5_611, r#"{"toJSON":null,"x":"#, "}"),
            false
        ));
        assert!(stringify_overflows(
            &chain(5_612, r#"{"toJSON":null,"x":"#, "}"),
            false
        ));
        assert!(!compact(&format!(r#"{{"ToJSON":null,"x":{deep}}}"#)));
        assert!(!compact(&format!(r#"["toJSON",{deep}]"#)));

        // An own `get` key (Codex a9), as in an OpenAPI document; `post`, `Get` and a `"get"`
        // value do not count.
        assert!(compact(&format!(r#"{{"get":null,"x":{deep}}}"#)));
        assert!(compact(&format!(r#"{{"x":{deep},"get":1}}"#)));
        assert!(compact(&nest(10_000, r#"{"get":null}"#)));
        let api = |method: &str| {
            format!(
                r#"{{"paths":{{"/pets":{{"{method}":{{"responses":{{"default":{deep}}}}}}}}}}}"#
            )
        };
        assert!(compact(&api("get")));
        assert!(!compact(&api("post")));
        assert!(!compact(&format!(r#"{{"Get":null,"x":{deep}}}"#)));
        assert!(!compact(&format!(r#"["get",{deep}]"#)));
        assert!(!stringify_overflows(
            &chain(5_611, r#"{"get":"#, "}"),
            false
        ));
        assert!(stringify_overflows(&chain(5_612, r#"{"get":"#, "}"), false));

        // 128 properties or more (Codex a8's second counterexample: `k0` .. `k1999` and `x`).
        assert!(compact(&format!(r#"{{{}"x":{deep}}}"#, members(2_000))));
        assert!(!compact(&format!(r#"{{{}"x":{deep}}}"#, members(126))));
        assert!(compact(&format!(r#"{{{}"x":{deep}}}"#, members(127))));
        assert!(compact(&nest(
            10_000,
            &format!(r#"{{{}"x":1}}"#, members(127))
        )));
        let many = |n: usize| {
            parse(&format!(
                "{}1{}",
                format!(r#"{{{}"x":"#, members(127)).repeat(n),
                "}".repeat(n)
            ))
            .unwrap()
        };
        assert!(!stringify_overflows(&many(2_682), false));
        assert!(stringify_overflows(&many(2_683), false));

        // The first two-byte string in output order, when it is a key over an array.
        assert!(compact(&format!(r#"{{"Ā":{deep}}}"#)));
        assert!(compact(&format!(r#"{{"\ud800":{deep}}}"#)));
        assert!(compact(&format!(r#"{{"a":1,"Ā":[1],"b":{deep}}}"#)));
        assert!(compact(&nest(10_000, r#"{"Ā":[1]}"#)));
        assert!(compact(&format!(r#"[{{"a":"é"}},{{"Ā":{deep}}}]"#)));
        assert!(!compact(&format!(r#"{{"Ā":{{"a":{deep}}}}}"#)));
        assert!(!compact(&format!(r#"{{"Ā":1,"b":{deep}}}"#)));
        assert!(!compact(&format!(r#"{{"b":"Ā","Ā":{deep}}}"#)));
        assert!(!compact(&format!(r#"[{{"Ā":{{}}}},{{"Ā":{deep}}}]"#)));
        assert!(!compact(&format!(r#"{{"ÿ":{deep}}}"#)));
        assert!(!compact(&nest(10_000, r#"{"Ā":1}"#)));
        assert!(!compact(&format!(r#"["\ud800",{deep}]"#)));
        assert!(!compact(&format!(r#"[1e400,{{"Ā":1}},{deep}]"#)));
    }

    /// Codex a5: a rejected deep value (trailing text, a syntax error inside) and a deep compare
    /// or plain read never recurse.
    #[test]
    fn deep_rejections_and_comparisons_do_not_recurse() {
        let levels = 100_000;
        let deep = format!("{}42{}", "[".repeat(levels), "]".repeat(levels));
        assert!(parse(&format!("{deep} x")).is_none());
        assert!(parse(&format!("{{\"a\":{deep},}}")).is_none());
        assert!(parse(&format!("{{\"a\":{deep} \"b\"}}")).is_none());
        assert!(parse(&deep).unwrap() == parse(&deep).unwrap());
        let other = format!("{}43{}", "[".repeat(levels), "]".repeat(levels));
        assert!(parse(&deep).unwrap() != parse(&other).unwrap());
        let plain = parse_plain(&deep).unwrap();
        assert!(plain == parse_plain(&deep).unwrap());
        assert_eq!(depth(&plain), levels);
    }

    #[test]
    fn pretty_output_matches_json_stringify() {
        let value = parse(r#"{"a":[1,{"b":[]},{}],"c":"x"}"#).unwrap();
        assert_eq!(
            stringify_pretty(&value),
            "{\n  \"a\": [\n    1,\n    {\n      \"b\": []\n    },\n    {}\n  ],\n  \"c\": \"x\"\n}"
        );
    }
}
