//! Declared fields of JSON transport records. Missing optional fields,
//! present null and present empty values have distinct wire representations.
use crate::js_text;
use serde::{de::Error, Deserialize, Deserializer, Serialize, Serializer};
use serde_json::value::RawValue;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WireText(pub Vec<u16>);

impl Serialize for WireText {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        js_text::to_json(&self.0)
            .map_err(serde::ser::Error::custom)?
            .serialize(serializer)
    }
}
impl<'de> Deserialize<'de> for WireText {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = Box::<RawValue>::deserialize(deserializer)?;
        js_text::from_json(&raw).map(Self).map_err(D::Error::custom)
    }
}

#[derive(Debug, Default)]
pub enum MaybeMissing<T> {
    #[default]
    Missing,
    Present(T),
}
impl<T> MaybeMissing<T> {
    pub fn is_missing(&self) -> bool {
        matches!(self, Self::Missing)
    }
}
impl<T: Serialize> Serialize for MaybeMissing<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Present(value) => value.serialize(serializer),
            Self::Missing => Err(serde::ser::Error::custom("missing field must be omitted")),
        }
    }
}
impl<'de, T: Deserialize<'de>> Deserialize<'de> for MaybeMissing<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        T::deserialize(deserializer).map(Self::Present)
    }
}
pub type Nullable<T> = Option<T>;

pub type WorkspaceId = crate::brand::BrandedString<crate::brands::B_WorkspaceId>;
pub type SessionId = crate::brand::BrandedString<crate::brands::B_SessionId>;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct WireNumber(f64);

impl WireNumber {
    pub fn from_finite(value: f64) -> Option<Self> {
        value.is_finite().then_some(Self(value))
    }
    pub fn get(self) -> f64 {
        self.0
    }
}
impl Serialize for WireNumber {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if !self.0.is_finite() {
            return Err(serde::ser::Error::custom("nonfinite wire number"));
        }
        js_number(&self.0, serializer)
    }
}

/// Serialize a finite f64 the way `JSON.stringify` writes it (ask 45):
/// serde_json writes an integral f64 with a fraction (`9.0`) and switches to
/// exponent form at other thresholds (`1e-6`, `1e20`) than JavaScript does
/// (`0.000001`, `100000000000000000000`, `1e+21`). A safe integer, the
/// common case, is serialized as an i64 (`-0` as `0`); any other value as
/// JSON number text from [`crate::scalar_ops::number_text`], which only a
/// serde_json serializer accepts. A non-finite value is serialized as
/// serde_json does (`null`). Usable as
/// `#[serde(serialize_with = "crate::wire::js_number")]`.
pub fn js_number<S: Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
    let value = *value;
    if !value.is_finite() {
        return serializer.serialize_f64(value);
    }
    if value.fract() == 0.0 && value.abs() <= 9_007_199_254_740_991.0 {
        return serializer.serialize_i64(value as i64);
    }
    RawValue::from_string(crate::scalar_ops::number_text(value))
        .map_err(serde::ser::Error::custom)?
        .serialize(serializer)
}

/// [`js_number`] for an optional field; `None` is serialized as `null`.
pub fn js_number_opt<S: Serializer>(value: &Option<f64>, serializer: S) -> Result<S::Ok, S::Error> {
    match value {
        Some(value) => js_number(value, serializer),
        None => serializer.serialize_none(),
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LiteralBool<const B: bool>;
pub type True = LiteralBool<true>;
pub type False = LiteralBool<false>;
impl<const B: bool> Serialize for LiteralBool<B> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_bool(B)
    }
}
impl<'de, const B: bool> Deserialize<'de> for LiteralBool<B> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if bool::deserialize(deserializer)? == B {
            Ok(Self)
        } else {
            Err(D::Error::custom("wrong boolean literal"))
        }
    }
}

/// The TypeScript `object` type carried by JSON includes both arrays and records.
#[derive(Debug, Serialize)]
#[serde(transparent)]
pub struct WireObject(Box<RawValue>);

impl<'de> Deserialize<'de> for WireObject {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = Box::<RawValue>::deserialize(deserializer)?;
        if !matches!(raw.get().trim_start().as_bytes().first(), Some(b'{' | b'[')) {
            return Err(D::Error::custom("expected an array or object"));
        }
        Ok(Self(raw))
    }
}

/// Named fields on the JSON wire require an object, including when every field is optional.
#[derive(Debug, Serialize)]
#[serde(transparent)]
pub struct WireRecord<T>(pub T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for WireRecord<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Fields<T>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de>> serde::de::Visitor<'de> for Fields<T> {
            type Value = WireRecord<T>;
            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a JSON object with named fields")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                map: A,
            ) -> Result<Self::Value, A::Error> {
                T::deserialize(serde::de::value::MapAccessDeserializer::new(map)).map(WireRecord)
            }
        }
        deserializer.deserialize_map(Fields(std::marker::PhantomData))
    }
}

// Serde's derived named structs also accept positional JSON arrays. Drive their
// field visitor only through a JSON map, retaining raw strings in nested fields.
#[macro_export]
macro_rules! named_wire_record {
    ($name:ident { $($fields:tt)* }) => {
        #[derive(Debug, serde::Serialize, serde::Deserialize)]
        #[serde(remote = "Self")]
        pub struct $name { $($fields)* }
        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer:S) -> Result<S::Ok,S::Error> {
                $name::serialize(self, serializer)
            }
        }
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer:D) -> Result<Self,D::Error> {
                struct Fields;
                impl<'de> serde::de::Visitor<'de> for Fields {
                    type Value = $name;
                    fn expecting(&self, f:&mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("a JSON object") }
                    fn visit_map<A: serde::de::MapAccess<'de>>(self, map:A) -> Result<$name,A::Error> {
                        $name::deserialize(serde::de::value::MapAccessDeserializer::new(map))
                    }
                }
                deserializer.deserialize_map(Fields)
            }
        }
    };
}

#[macro_export]
macro_rules! wire_choices {
    ($name:ident, $($variant:ident => $value:literal),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name { $($variant),+ }
        impl $name {
            pub fn from_wire_value(text:&str) -> Option<Self> {
                match text { $($value => Some(Self::$variant),)+ _ => None }
            }
            pub fn wire_value(&self) -> &'static str { match self { $(Self::$variant => $value),+ } }
        }
        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer:S)->Result<S::Ok,S::Error> {
                serializer.serialize_str(self.wire_value())
            }
        }
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer:D)->Result<Self,D::Error> {
                let text = <String as serde::Deserialize>::deserialize(deserializer)?;
                Self::from_wire_value(&text).ok_or_else(||serde::de::Error::custom("unknown string literal"))
            }
        }
    };
}

/// String-keyed records on the JSON wire. Numeric property names enumerate first in
/// ascending index order; the remaining keys retain their first insertion position.
#[derive(Debug, Clone)]
pub struct WireMap<T>(indexmap::IndexMap<WireText, T>);

impl<T> Default for WireMap<T> {
    fn default() -> Self {
        Self(indexmap::IndexMap::new())
    }
}

impl<T> WireMap<T> {
    pub fn len(&self) -> usize { self.0.len() }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    pub(crate) fn values(&self) -> impl Iterator<Item=&T> { self.0.values() }
    pub fn insert(&mut self, key: WireText, value: T) -> Option<T> {
        self.0.insert(key, value)
    }

    pub fn get(&self, key: &[u16]) -> Option<&T> {
        self.0.get(key)
    }

    /// The first matching Object.keys() entry, without constructing all entries.
    pub(crate) fn first_key_matching(&self, invalid: impl Fn(&WireText) -> bool) -> Option<&WireText> {
        self.0.keys().filter(|key| invalid(key)).min_by_key(|key| array_index(&key.0).unwrap_or(u32::MAX))
    }
    pub(crate) fn get_mut(&mut self, key: &[u16]) -> Option<&mut T> {
        self.0.get_mut(key)
    }
    pub(crate) fn shift_remove(&mut self, key: &[u16]) -> Option<T> {
        self.0.shift_remove(key)
    }
    pub(crate) fn into_entries(self) -> Vec<(WireText, T)> {
        let mut entries: Vec<_> = self.0.into_iter().collect();
        entries.sort_by_key(|(key, _)| array_index(&key.0).unwrap_or(u32::MAX));
        entries
    }
    pub fn entries(&self) -> Vec<(&WireText, &T)> {
        let mut entries: Vec<_> = self.0.iter().collect();
        entries.sort_by_key(|(key, _)| array_index(&key.0).unwrap_or(u32::MAX));
        entries
    }
}

impl std::borrow::Borrow<[u16]> for WireText {
    fn borrow(&self) -> &[u16] {
        &self.0
    }
}

// ECMAScript array indices run from 0 through 2^32-2 and have a canonical
// decimal spelling. In particular "01", "-0" and "4294967295" stay ordinary keys.
fn array_index(units: &[u16]) -> Option<u32> {
    if units.is_empty() || units.len() > 10 || (units.len() > 1 && units[0] == 48) {
        return None;
    }
    let mut index = 0u32;
    for &unit in units {
        if !(48..=57).contains(&unit) {
            return None;
        }
        index = index.checked_mul(10)?.checked_add(u32::from(unit - 48))?;
    }
    (index != u32::MAX).then_some(index)
}

impl<T: Serialize> Serialize for WireMap<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // serde_json's ordinary map-key serializer cannot encode a lone surrogate.
        let mut object = String::from("{");
        for (i, (key, value)) in self.entries().into_iter().enumerate() {
            if i != 0 {
                object.push(',');
            }
            let key = js_text::to_json(&key.0).map_err(serde::ser::Error::custom)?;
            object.push_str(key.get());
            object.push(':');
            object.push_str(&serde_json::to_string(value).map_err(serde::ser::Error::custom)?);
        }
        object.push('}');
        RawValue::from_string(object)
            .map_err(serde::ser::Error::custom)?
            .serialize(serializer)
    }
}

fn object_members<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<indexmap::IndexMap<WireText, Box<RawValue>>, D::Error> {
    struct Members;
    impl<'de> serde::de::Visitor<'de> for Members {
        type Value = indexmap::IndexMap<WireText, Box<RawValue>>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("a JSON object")
        }
        fn visit_map<A: serde::de::MapAccess<'de>>(
            self,
            mut map: A,
        ) -> Result<Self::Value, A::Error> {
            let mut members = indexmap::IndexMap::new();
            while let Some((key, value)) = map.next_entry::<WireText, Box<RawValue>>()? {
                members.insert(key, value);
            }
            Ok(members)
        }
    }
    d.deserialize_map(Members)
}

impl<'de, T: serde::de::DeserializeOwned> Deserialize<'de> for WireMap<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        // JSON.parse resolves duplicate keys before the consumer reads the value.
        // Decode only the last value, including when an overwritten value had another type.
        object_members(d)?
            .into_iter()
            .map(|(key, raw)| {
                serde_json::from_str(raw.get())
                    .map(|value| (key, value))
                    .map_err(D::Error::custom)
            })
            .collect::<Result<_, _>>()
            .map(Self)
    }
}

/// A serialized TypeScript tuple [T, ...T[]] must contain its first member.
#[derive(Debug, serde::Serialize)]
#[serde(transparent)]
pub struct NonEmpty<T>(Vec<T>);

impl<T> NonEmpty<T> {
    pub fn from_vec(values: Vec<T>) -> Option<Self> {
        if values.is_empty() { None } else { Some(Self(values)) }
    }
    pub fn as_slice(&self) -> &[T] { &self.0 }
    pub fn into_vec(self) -> Vec<T> { self.0 }
}
impl<'de,T: Deserialize<'de>> Deserialize<'de> for NonEmpty<T> {
    fn deserialize<D: Deserializer<'de>>(d:D) -> Result<Self,D::Error> {
        Self::from_vec(Vec::<T>::deserialize(d)?).ok_or_else(||D::Error::custom("expected at least one array member"))
    }
}

/// An empty value domain makes a Record<string, never> accept only {}.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum Never {}

/// Read the discriminator from a JSON object and retain its other raw values.
/// A named Serde tag normally buffers payloads as Unicode scalar strings.
pub fn tagged_body<'de, D: Deserializer<'de>>(
    d: D,
    key: &str,
) -> Result<(String, Box<RawValue>), D::Error> {
    typed_tagged_body(d,key)
}

#[doc(hidden)]
pub fn typed_tagged_body<'de, D: Deserializer<'de>, T: serde::de::DeserializeOwned>(
    d: D,
    key: &str,
) -> Result<(T, Box<RawValue>), D::Error> {
    let mut members = WireMap(object_members(d)?);
    // Generated field names are Rust strings. A non-scalar key is always an
    // unknown extra property on a named record; Serde cannot read it as an identifier.
    members
        .0
        .retain(|key, _| char::decode_utf16(key.0.iter().copied()).all(|c| c.is_ok()));
    let field: Vec<u16> = key.encode_utf16().collect();
    let tag = members
        .get(&field)
        .ok_or_else(|| D::Error::custom(format!("missing discriminator {key}")))?;
    let name = serde_json::from_str(tag.get()).map_err(D::Error::custom)?;
    let body = serde_json::value::to_raw_value(&members).map_err(D::Error::custom)?;
    Ok((name, body))
}

#[macro_export]
macro_rules! tagged_wire_union {
    ($name:ident, $field:literal, bool; $($cases:tt)+) => {
        $crate::tagged_wire_union!(@decode flag, $name, $field, bool, tag => tag; $($cases)+);
    };
    ($name:ident, $field:literal, $($cases:tt)+) => {
        $crate::tagged_wire_union!(@decode text, $name, $field, String, tag => tag.as_str(); $($cases)+);
    };
    (@unknown text, $error:ty, $tag:expr, $expected:expr) => {
        <$error as serde::de::Error>::unknown_variant(&$tag,$expected)
    };
    (@unknown flag, $error:ty, $tag:expr, $expected:expr) => {
        <$error as serde::de::Error>::custom("unexpected boolean discriminator")
    };
    (@decode $format:ident, $name:ident, $field:literal, $kind:ty, $name_of_tag:ident => $value:expr;
        $( $variant:ident ($body:ty) => [$( $tag:literal ),+] ),+ $(,)?) => {
        #[derive(Debug)]
        pub enum $name {
            $( $variant($body) ),+
        }
        impl serde::Serialize for $name {
            fn serialize<S:serde::Serializer>(&self,s:S)->Result<S::Ok,S::Error> {
                match self { $( Self::$variant(body)=>serde::Serialize::serialize(body,s) ),+ }
            }
        }
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D:serde::Deserializer<'de>>(d:D)->Result<Self,D::Error> {
                use serde::de::Error;
                let ($name_of_tag,body): ($kind,_) = $crate::wire::typed_tagged_body(d,$field)?;
                #[allow(unreachable_patterns)]
                match $value {
                    $( $( $tag )|+ => serde_json::from_str(body.get()).map(Self::$variant).map_err(D::Error::custom), )+
                    _ => Err($crate::tagged_wire_union!(@unknown $format,D::Error,$name_of_tag,&[$($( $tag, )+)+])),
                }
            }
        }
    };
}

/// Choose a payload by its JSON representation before deserializing it. Unlike
/// an untagged Serde enum this never buffers strings as Unicode scalar values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsonKind { Null, Bool, Number, Text, Array, Object }

pub fn json_kind(value: &RawValue) -> JsonKind {
    match value.get().trim_start().as_bytes()[0] {
        b'n' => JsonKind::Null,
        b't' | b'f' => JsonKind::Bool,
        b'"' => JsonKind::Text,
        b'[' => JsonKind::Array,
        b'{' => JsonKind::Object,
        _ => JsonKind::Number, // RawValue only contains valid JSON.
    }
}

#[macro_export]
macro_rules! wire_shape_union {
    ($name:ident, $( $kind:ident ($body:ty) ),+ $(,)?) => {
        #[derive(Debug)]
        pub enum $name { $( $kind($body) ),+ }
        impl serde::Serialize for $name {
            fn serialize<S:serde::Serializer>(&self,s:S)->Result<S::Ok,S::Error> {
                match self { $( Self::$kind(body)=>serde::Serialize::serialize(body,s) ),+ }
            }
        }
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D:serde::Deserializer<'de>>(d:D)->Result<Self,D::Error> {
                use serde::de::Error;
                let raw=<Box<serde_json::value::RawValue> as serde::Deserialize>::deserialize(d)?;
                match $crate::wire::json_kind(&raw) {
                    $( $crate::wire::JsonKind::$kind => serde_json::from_str(raw.get()).map(Self::$kind).map_err(D::Error::custom), )+
                    kind => Err(D::Error::custom(format!("unexpected JSON kind {kind:?} for {}",stringify!($name)))),
                }
            }
        }
    };
}

/// A TypeScript numeric literal union accepts alternative JSON spellings of
/// the same finite number. Preserve its exact domain in the Rust enum.
#[macro_export]
macro_rules! wire_integer_choices {
    ($name:ident, $( $variant:ident => $integer:literal ),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name { $( $variant ),+ }
        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok,S::Error> {
                s.serialize_i64(match self { $( Self::$variant => $integer ),+ })
            }
        }
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self,D::Error> {
                let value = <$crate::wire::WireNumber as serde::Deserialize>::deserialize(d)?.get();
                $( if value == ($integer as f64) { return Ok(Self::$variant); } )+
                Err(<D::Error as serde::de::Error>::custom(format!("unexpected numeric literal {value} for {}",stringify!($name))))
            }
        }
    };
}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct LiteralInteger<const VALUE:i64>;
impl<const VALUE:i64> serde::Serialize for LiteralInteger<VALUE> {
    fn serialize<S:serde::Serializer>(&self,serializer:S)->Result<S::Ok,S::Error> {
        serializer.serialize_i64(VALUE)
    }
}
impl<'de,const VALUE:i64> Deserialize<'de> for LiteralInteger<VALUE> {
    fn deserialize<D:Deserializer<'de>>(deserializer:D)->Result<Self,D::Error> {
        if WireNumber::deserialize(deserializer)?.get()==VALUE as f64 { Ok(Self) }
        else { Err(D::Error::custom(format!("expected {VALUE}"))) }
    }
}

#[cfg(test)]
mod tests {
    use super::WireNumber;

    fn text(value: f64) -> String {
        serde_json::to_string(&WireNumber::from_finite(value).unwrap()).unwrap()
    }

    /// Ask 45: `JSON.stringify` forms of finite numbers.
    #[test]
    fn integral_numbers_have_no_fraction_like_json_stringify() {
        assert_eq!(text(9.0), "9");
        assert_eq!(text(-3.0), "-3");
        assert_eq!(text(-0.0), "0");
        assert_eq!(text(0.0), "0");
        assert_eq!(text(1.5), "1.5");
        assert_eq!(text(-0.25), "-0.25");
        assert_eq!(text(9007199254740991.0), "9007199254740991");
        assert_eq!(text(9007199254740993.0), "9007199254740992");
        // Beyond the safe integers JavaScript writes the shortest round-trip
        // digits, padded with zeros, up to 1e21.
        assert_eq!(text(9223372036854775808.0), "9223372036854776000");
        assert_eq!(text(-9223372036854775808.0), "-9223372036854776000");
        assert_eq!(text(18446744073709551616.0), "18446744073709552000");
        assert_eq!(text(1e20), "100000000000000000000");
        assert_eq!(text(1e21), "1e+21");
        assert_eq!(text(-1.5e300), "-1.5e+300");
        // Fractions: decimal down to 1e-7, where JavaScript switches.
        assert_eq!(text(0.000001), "0.000001");
        assert_eq!(text(1e-7), "1e-7");
        assert_eq!(text(0.1 + 0.2), "0.30000000000000004");
        assert_eq!(text(123456789.125), "123456789.125");
        let big = serde_json::to_value(WireNumber::from_finite(1e20).unwrap()).unwrap();
        assert_eq!(big.as_f64(), Some(1e20));
        let value = serde_json::to_value(WireNumber::from_finite(3.0).unwrap()).unwrap();
        assert_eq!(value, serde_json::json!(3));
        assert!(value.is_i64());
    }
}
