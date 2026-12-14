//! JavaScript data values with UTF-16 strings and `f64` numbers, and the conversions the leaf
//! modules apply to them (`String(value)`, `Number(value)`).

use super::js_ops::object_order;
use crate::scalar_ops::{number_from_units, number_text};

/// A JavaScript data value: what `JSON.parse` yields, plus `undefined`, non-finite numbers and
/// bigints a caller may pass.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Data {
    #[default]
    Undefined,
    Null,
    Bool(bool),
    Number(f64),
    /// A bigint (its decimal digits), which `JSON.stringify` refuses.
    BigInt(Vec<u16>),
    String(Vec<u16>),
    Array(Vec<Data>),
    /// Own enumerable properties in enumeration order.
    Object(Entries),
}

/// Dropped without recursion, so a deeply nested value (as `JSON.parse` accepts) cannot exhaust
/// the stack.
impl Drop for Data {
    fn drop(&mut self) {
        let mut pending: Vec<Data> = Vec::new();
        let take = |value: &mut Data, pending: &mut Vec<Data>| match value {
            Data::Array(items) => pending.append(items),
            Data::Object(entries) => pending.extend(entries.drain(..).map(|(_, v)| v)),
            _ => {}
        };
        take(self, &mut pending);
        while let Some(mut value) = pending.pop() {
            take(&mut value, &mut pending);
        }
    }
}

/// Own properties of an object, or the entries of a `Map<string, unknown>`, in order.
pub type Entries = Vec<(Vec<u16>, Data)>;

impl Data {
    /// An object from `(key, value)` entries defined in this order (`Object.fromEntries`, or
    /// `JSON.parse` members): a repeated key keeps its first position and its last value; the
    /// result enumerates array-index keys first.
    pub fn object_from_entries(entries: impl IntoIterator<Item = (Vec<u16>, Data)>) -> Data {
        let mut own: Entries = Vec::new();
        for (key, value) in entries {
            match own.iter_mut().find(|(k, _)| *k == key) {
                Some(slot) => slot.1 = value,
                None => own.push((key, value)),
            }
        }
        Data::Object(object_order(own))
    }
}

/// `String(value)` for a value whose objects have no own `toString` member, where it cannot throw
/// (any declared-string caller). [`try_js_string`] reports the throw.
pub fn js_string(value: &Data) -> Vec<u16> {
    try_js_string(value).unwrap_or_else(|_| text("[object Object]"))
}

const NOT_PRIMITIVE: &str = "Cannot convert object to primitive value";

/// Whether `ToPrimitive` throws for a plain object: its own `toString` (data here, so never
/// callable) shadows `Object.prototype.toString`, and `valueOf` yields the object itself.
fn shadows_to_string(entries: &Entries) -> bool {
    entries
        .iter()
        .any(|(key, _)| key.as_slice() == text("toString").as_slice())
}

/// `String(value)`, `Err` where it throws: an object with an own `toString` member, also as an
/// element of an array (`Array.prototype.join`).
pub fn try_js_string(value: &Data) -> Result<Vec<u16>, &'static str> {
    Ok(match value {
        Data::Undefined => text("undefined"),
        Data::Null => text("null"),
        Data::Bool(b) => text(if *b { "true" } else { "false" }),
        Data::Number(n) => text(&number_text(*n)),
        Data::String(s) | Data::BigInt(s) => s.clone(),
        Data::Array(items) => {
            let mut out = Vec::new();
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(u16::from(b','));
                }
                if !matches!(item, Data::Undefined | Data::Null) {
                    out.extend(try_js_string(item)?);
                }
            }
            out
        }
        Data::Object(entries) if shadows_to_string(entries) => return Err(NOT_PRIMITIVE),
        Data::Object(_) => text("[object Object]"),
    })
}

/// `Number(value)` (`ToNumber`); `Err` where it throws (a bigint: "Cannot convert a BigInt value to
/// a number"; an object with an own `toString` member). An array converts through its `String`
/// form; another plain object is NaN.
pub fn to_number(value: &Data) -> Result<f64, &'static str> {
    Ok(match value {
        Data::Undefined => f64::NAN,
        Data::Null => 0.0,
        Data::Bool(b) => f64::from(u8::from(*b)),
        Data::Number(n) => *n,
        Data::BigInt(_) => return Err("Cannot convert a BigInt value to a number"),
        Data::String(s) => number_from_units(s),
        Data::Array(_) => number_from_units(&try_js_string(value)?),
        Data::Object(entries) if shadows_to_string(entries) => return Err(NOT_PRIMITIVE),
        Data::Object(_) => f64::NAN,
    })
}

fn text(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// `ToUint8`: how a number is stored into a `Uint8Array` element.
pub fn to_uint8(n: f64) -> u8 {
    if !n.is_finite() {
        return 0;
    }
    n.trunc().rem_euclid(256.0) as u8
}
