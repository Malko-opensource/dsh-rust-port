//! File-association metadata from a native process or an authenticated Host
//! (`packages/util/native-command/src/types.ts`). The list is read from its JSON text so that
//! identifiers and names keep every UTF-16 code unit `JSON.parse` would give, lone surrogates
//! included.

use crate::js_text::from_json;
use serde::de::{Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::value::RawValue;
use std::fmt;

/// One OS-registered application able to open a file. `icon` is a PNG or SVG data URL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeFileApplication {
    pub id: Vec<u16>,
    pub name: Vec<u16>,
    pub default: bool,
    pub icon: Option<String>,
}

const INVALID_LIST: &str = "Invalid native application list";
const INVALID_ENTRY: &str = "Invalid native application entry";

/// `data:image/(png|svg+xml);base64,` followed by at least one base64 character.
fn is_icon_data_url(text: &[u16]) -> bool {
    let Ok(text) = String::from_utf16(text) else {
        return false;
    };
    let Some(rest) = text
        .strip_prefix("data:image/png;base64,")
        .or_else(|| text.strip_prefix("data:image/svg+xml;base64,"))
    else {
        return false;
    };
    !rest.is_empty()
        && rest
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'='))
}

/// The members of a JSON object as `JSON.parse` keeps them: a repeated key keeps its last value.
/// `None` when the value is not an object.
fn object_members(raw: &RawValue) -> Option<Vec<(Vec<u16>, Box<RawValue>)>> {
    struct Members;
    impl<'de> Visitor<'de> for Members {
        type Value = Vec<(Vec<u16>, Box<RawValue>)>;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("a JSON object")
        }
        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut members: Self::Value = Vec::new();
            while let Some((key, value)) = map.next_entry::<Box<RawValue>, Box<RawValue>>()? {
                let key = from_json(&key).map_err(serde::de::Error::custom)?;
                members.retain(|(k, _)| *k != key);
                members.push((key, value));
            }
            Ok(members)
        }
    }
    if !raw.get().starts_with('{') {
        return None;
    }
    let mut de = serde_json::Deserializer::from_str(raw.get());
    de.deserialize_map(Members).ok()
}

/// The entries of a JSON array; `None` when the value is not an array.
fn array_items(raw: &RawValue) -> Option<Vec<Box<RawValue>>> {
    struct Items;
    impl<'de> Visitor<'de> for Items {
        type Value = Vec<Box<RawValue>>;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("a JSON array")
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut items = Vec::new();
            while let Some(item) = seq.next_element::<Box<RawValue>>()? {
                items.push(item);
            }
            Ok(items)
        }
    }
    if !raw.get().starts_with('[') {
        return None;
    }
    let mut de = serde_json::Deserializer::from_str(raw.get());
    de.deserialize_seq(Items).ok()
}

/// A JSON string value as UTF-16; `None` for any other JSON value.
fn text(raw: &RawValue) -> Option<Vec<u16>> {
    if raw.get().starts_with('"') {
        from_json(raw).ok()
    } else {
        None
    }
}

fn entry(raw: &RawValue) -> Option<NativeFileApplication> {
    let members = object_members(raw)?;
    let field = |name: &str| {
        let key: Vec<u16> = name.encode_utf16().collect();
        members
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.as_ref())
    };
    let id = text(field("id")?).filter(|id| !id.is_empty())?;
    let name = text(field("name")?)?;
    let default = match field("default")?.get() {
        "true" => true,
        "false" => false,
        _ => return None,
    };
    let icon = field("icon")?;
    let icon = if icon.get() == "null" {
        None
    } else {
        let icon = text(icon).filter(|icon| is_icon_data_url(icon))?;
        Some(String::from_utf16(&icon).ok()?)
    };
    Some(NativeFileApplication {
        id,
        name,
        default,
        icon,
    })
}

/// `parseNativeFileApplications` over the decoded value, given as its JSON text:
/// `Invalid native application list` when it is not an array, `Invalid native application entry`
/// at the first malformed entry.
pub fn parse_native_file_applications(
    value: &RawValue,
) -> Result<Vec<NativeFileApplication>, String> {
    let entries = array_items(value).ok_or_else(|| INVALID_LIST.to_string())?;
    entries
        .iter()
        .map(|raw| entry(raw).ok_or_else(|| INVALID_ENTRY.to_string()))
        .collect()
}
