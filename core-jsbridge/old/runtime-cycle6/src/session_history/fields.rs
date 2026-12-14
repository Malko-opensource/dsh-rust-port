//! Durable Session objects retain JavaScript property names, including lone
//! UTF-16 surrogates. Uninterpreted values remain their original JSON text.
use crate::wire::{WireMap, WireText};
use serde::{
    de::{Error, MapAccess, Visitor},
    Deserialize, Deserializer, Serialize,
};
use serde_json::value::RawValue;
use std::fmt;

#[derive(Clone, Debug, Default, Serialize)]
#[serde(transparent)]
pub(crate) struct Fields(WireMap<Box<RawValue>>);

struct MemberName(WireText);

impl<'de> Deserialize<'de> for MemberName {
    fn deserialize<D: Deserializer<'de>>(source: D) -> Result<Self, D::Error> {
        struct Name;
        impl Visitor<'_> for Name {
            type Value = MemberName;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a JSON member name")
            }
            fn visit_str<E: Error>(self, name: &str) -> Result<MemberName, E> {
                Ok(MemberName(WireText::from(name)))
            }
            fn visit_bytes<E: Error>(self, mut bytes: &[u8]) -> Result<MemberName, E> {
                // serde_json emits UTF-8 for scalar names and the three-byte
                // WTF-8 spelling for a lone \u escape in deserialize_bytes.
                let mut units = Vec::new();
                loop {
                    match std::str::from_utf8(bytes) {
                        Ok(text) => {
                            units.extend(text.encode_utf16());
                            break;
                        }
                        Err(err) => {
                            let (prefix, tail) = bytes.split_at(err.valid_up_to());
                            units.extend(
                                std::str::from_utf8(prefix)
                                    .expect("valid UTF-8 prefix")
                                    .encode_utf16(),
                            );
                            let [0xed, mid @ 0xa0..=0xbf, low @ 0x80..=0xbf, rest @ ..] = tail
                            else {
                                return Err(E::custom("invalid UTF-8 in JSON member name"));
                            };
                            units.push(
                                0xd000 | (u16::from(*mid & 0x3f) << 6) | u16::from(*low & 0x3f),
                            );
                            bytes = rest;
                        }
                    }
                }
                Ok(MemberName(WireText(units)))
            }
        }
        // A serde_json::Value owns scalar String keys. Its key deserializer
        // calls visit_str, whereas the streaming JSON reader calls visit_bytes.
        source.deserialize_bytes(Name)
    }
}

impl<'de> Deserialize<'de> for Fields {
    fn deserialize<D: Deserializer<'de>>(source: D) -> Result<Self, D::Error> {
        struct Members;
        impl<'de> Visitor<'de> for Members {
            type Value = Fields;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a JSON object")
            }
            fn visit_map<M: MapAccess<'de>>(self, mut entries: M) -> Result<Fields, M::Error> {
                let mut fields = Fields::new();
                while let Some((MemberName(key), raw)) =
                    entries.next_entry::<MemberName, Box<RawValue>>()?
                {
                    fields.insert(key, raw);
                }
                Ok(fields)
            }
        }
        source.deserialize_map(Members)
    }
}

// Common record-member lookups use short ASCII labels. Avoid a heap
// allocation on this path while accepting arbitrary UTF-8 caller labels.
fn lookup<R>(key: &str, access: impl FnOnce(&[u16]) -> R) -> R {
    let mut ascii = [0u16; 32];
    if key.len() <= ascii.len() && key.is_ascii() {
        for (unit, byte) in ascii.iter_mut().zip(key.bytes()) {
            *unit = u16::from(byte);
        }
        access(&ascii[..key.len()])
    } else {
        access(&key.encode_utf16().collect::<Vec<_>>())
    }
}

impl Fields {
    pub(crate) fn new() -> Self {
        Self::default()
    }
    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub(crate) fn get(&self, key: &str) -> Option<&Box<RawValue>> {
        lookup(key, |units| self.0.get(units))
    }
    pub(crate) fn get_mut(&mut self, key: &str) -> Option<&mut Box<RawValue>> {
        lookup(key, |units| self.0.get_mut(units))
    }
    pub(crate) fn contains_key(&self, key: &str) -> bool {
        self.get(key).is_some()
    }
    pub(crate) fn shift_remove(&mut self, key: &str) -> Option<Box<RawValue>> {
        lookup(key, |units| self.0.shift_remove(units))
    }
    pub(crate) fn insert(&mut self, key: WireText, raw: Box<RawValue>) -> Option<Box<RawValue>> {
        self.0.insert(key, raw)
    }
    pub(crate) fn into_entries(self) -> Vec<(WireText, Box<RawValue>)> {
        self.0.into_entries()
    }
    pub(crate) fn unexpected(&self, required: &[&str], optional: &[&str]) -> Option<&WireText> {
        self.0.first_key_matching(|key| {
            !required
                .iter()
                .chain(optional)
                .any(|label| key.0.iter().copied().eq(label.encode_utf16()))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn existing_preparsed_json_callers_can_supply_scalar_keys() {
        let event = serde_json::json!({"type":"user/message","data":{"01":"x","🌷":"hello"}});
        let fields: Fields = serde_json::from_value(event.clone()).unwrap();
        let data: Fields = serde_json::from_str(fields.get("data").unwrap().get()).unwrap();
        assert_eq!(data.get("🌷").unwrap().get(), "\"hello\"");
        assert_eq!(serde_json::to_value(fields).unwrap(), event);
    }

    #[test]
    fn open_record_keeps_keys_distinct_and_enumerates_own_indices_first() {
        let raw = r#"{"before":"fine","10":0,"\ud800":1,"�":2,"2":3,"\ud800":4,"\udfff":5,"4294967295":6,"after":7}"#;
        let mut fields: Fields = serde_json::from_str(raw).unwrap();
        assert_eq!(
            fields.unexpected(&["before"], &[]).unwrap().0,
            WireText::from("2").0
        );
        *fields.get_mut("before").unwrap() = RawValue::from_string("true".into()).unwrap();
        assert_eq!(fields.shift_remove("after").unwrap().get(), "7");
        assert_eq!(fields.get("�").unwrap().get(), "2");
        let parsed: WireMap<Box<RawValue>> =
            serde_json::from_str(&serde_json::to_string(&fields).unwrap()).unwrap();
        assert_eq!(parsed.get(&[0xd800]).unwrap().get(), "4");
        assert_eq!(parsed.get(&[0xdfff]).unwrap().get(), "5");
        let names: Vec<_> = fields
            .into_entries()
            .into_iter()
            .map(|(key, _)| key.0)
            .collect();
        assert_eq!(
            names,
            [
                WireText::from("2").0,
                WireText::from("10").0,
                WireText::from("before").0,
                vec![0xd800],
                vec![0xfffd],
                vec![0xdfff],
                WireText::from("4294967295").0
            ]
        );
    }
}
