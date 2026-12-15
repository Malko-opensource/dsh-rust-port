//! Validation and projection of JSON values using the supported Zod 4.6.6 operations.
use crate::wire::{WireMap, WireNumber, WireText};
use serde_json::value::{to_raw_value, RawValue};

mod catalog;
pub mod speech;
pub use catalog::lookup;

type Raw = Box<RawValue>;
type Fields = &'static [(&'static str, Schema, bool)];

pub enum Schema {
    Text(usize),
    Number,
    Bool,
    Null,
    Nullable(&'static Schema),
    Union(&'static [Schema]),
    Object(Fields),
    StrictObject(Fields),
    LiteralText(&'static str),
    LiteralBool(bool),
    Enum(&'static [&'static str]),
    Array(&'static Schema),
    SafeInteger,
    NonnegativeInteger,
}

impl Schema {
    /// Validate a JSON input and return its projected value on success.
    pub fn parse(&self, input: &RawValue) -> Option<Raw> {
        match self {
            Self::Text(_) | Self::LiteralText(_) | Self::Enum(_) => {
                let text: WireText = serde_json::from_str(input.get()).ok()?;
                let matches = |s: &str| s.encode_utf16().eq(text.0.iter().copied());
                let valid = match self {
                    Self::Text(min) => text.0.len() >= *min,
                    Self::LiteralText(s) => matches(s),
                    Self::Enum(values) => values.iter().any(|s| matches(s)),
                    _ => unreachable!(),
                };
                valid.then(|| input.to_owned())
            }
            Self::Number | Self::SafeInteger | Self::NonnegativeInteger => {
                let n = input.get().parse::<f64>().ok()?;
                let finite = WireNumber::from_finite(n)?;
                if !matches!(self, Self::Number)
                    && (n.fract() != 0.0
                        || n.abs() > 9_007_199_254_740_991.0
                        || matches!(self, Self::NonnegativeInteger) && n < 0.0)
                {
                    return None;
                }
                to_raw_value(&finite).ok()
            }
            Self::Bool | Self::LiteralBool(_) => {
                let flag = serde_json::from_str::<bool>(input.get()).ok()?;
                if matches!(self, Self::LiteralBool(want) if flag != *want) {
                    return None;
                }
                to_raw_value(&flag).ok()
            }
            Self::Null => (input.get() == "null").then(|| input.to_owned()),
            Self::Nullable(_) if input.get() == "null" => Some(input.to_owned()),
            Self::Nullable(inner) => inner.parse(input),
            Self::Union(types) => types.iter().find_map(|schema| schema.parse(input)),
            Self::Array(inner) => {
                let raw: Vec<Raw> = serde_json::from_str(input.get()).ok()?;
                let items = raw
                    .iter()
                    .map(|value| inner.parse(value))
                    .collect::<Option<Vec<_>>>()?;
                to_raw_value(&items).ok()
            }
            Self::Object(fields) | Self::StrictObject(fields) => {
                let source: WireMap<Raw> = serde_json::from_str(input.get()).ok()?;
                if matches!(self, Self::StrictObject(_))
                    && source.entries().iter().any(|(key, _)| {
                        !fields
                            .iter()
                            .any(|(name, _, _)| name.encode_utf16().eq(key.0.iter().copied()))
                    })
                {
                    return None;
                }
                let mut result = indexmap::IndexMap::new();
                for (name, schema, optional) in *fields {
                    match source.get(&name.encode_utf16().collect::<Vec<_>>()) {
                        Some(value) => {
                            result.insert(name, schema.parse(value)?);
                        }
                        None if *optional => {}
                        None => return None,
                    }
                }
                to_raw_value(&result).ok()
            }
        }
    }
}
