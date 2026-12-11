//! File-association metadata from a native process or an authenticated Host
//! (`packages/util/native-command/src/types.ts`).

use serde_json::Value;

/// One OS-registered application able to open a file. `icon` is a PNG or SVG data URL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeFileApplication {
    pub id: String,
    pub name: String,
    pub default: bool,
    pub icon: Option<String>,
}

/// `data:image/(png|svg+xml);base64,` followed by at least one base64 character.
fn is_icon_data_url(text: &str) -> bool {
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

/// Validates a decoded application list: `Error: Invalid native application list` when it is
/// not an array, `Error: Invalid native application entry` at the first malformed entry.
pub fn parse_native_file_applications(value: &Value) -> Result<Vec<NativeFileApplication>, String> {
    let Value::Array(entries) = value else {
        return Err("Invalid native application list".into());
    };
    entries
        .iter()
        .map(|entry| {
            let invalid = || "Invalid native application entry".to_string();
            let fields = entry.as_object().ok_or_else(invalid)?;
            let id = fields
                .get("id")
                .and_then(Value::as_str)
                .filter(|id| !id.is_empty());
            let name = fields.get("name").and_then(Value::as_str);
            let default = fields.get("default").and_then(Value::as_bool);
            let icon = match fields.get("icon") {
                Some(Value::Null) => Some(None),
                Some(Value::String(icon)) if is_icon_data_url(icon) => Some(Some(icon.clone())),
                _ => None,
            };
            match (id, name, default, icon) {
                (Some(id), Some(name), Some(default), Some(icon)) => Ok(NativeFileApplication {
                    id: id.to_string(),
                    name: name.to_string(),
                    default,
                    icon,
                }),
                _ => Err(invalid()),
            }
        })
        .collect()
}
