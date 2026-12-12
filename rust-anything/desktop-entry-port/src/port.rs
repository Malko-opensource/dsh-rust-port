//! Adapter from the recorded JS values to the product module
//! `runtime/src/leaf_modules/desktop_entry.rs`, used only by this comparison.

#![forbid(unsafe_code)]

use serde_json::Value;

#[allow(dead_code)]
#[path = "."] // nested #[path]s below are relative to this file's folder
mod leaf {
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/desktop_entry.rs"]
    pub mod desktop_entry;
    #[path = "../../../../dsh-rust-port/runtime/src/leaf_modules/js_ops.rs"]
    pub mod js_ops;
}

use leaf::desktop_entry;

fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn property<'a>(value: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    match value {
        Value::Null => Err(format!(
            "TypeError: Cannot read properties of null (reading '{key}')"
        )),
        v if crate::js::is_undefined(v) => Err(format!(
            "TypeError: Cannot read properties of undefined (reading '{key}')"
        )),
        Value::Object(o) => Ok(o
            .get(key)
            .filter(|v| !v.is_null() && !crate::js::is_undefined(v))),
        _ => Ok(None),
    }
}

/// Port of `desktopEntryFields` (`packages/util/native-command/src/desktop-entry.ts:16`).
pub fn desktop_entry_fields(text: String) -> Result<Value, String> {
    let fields = desktop_entry::desktop_entry_fields(&units(&text));
    Ok(Value::Object(
        fields
            .into_iter()
            .map(|(k, v)| (String::from_utf16_lossy(&k), crate::js::utf16_string(&v)))
            .collect(),
    ))
}

/// Port of `desktopDataDirectories` (`packages/util/native-command/src/desktop-entry.ts:35`).
pub fn desktop_data_directories(home: String, env: Value) -> Result<Vec<String>, String> {
    let read = |key: &str| -> Result<Option<Vec<u16>>, String> {
        property(&env, key)?
            .map(|v| {
                crate::js::string_units(v).ok_or_else(|| "TypeError: not a string".to_string())
            })
            .transpose()
    };
    let data_home = read("XDG_DATA_HOME")?;
    let data_dirs = read("XDG_DATA_DIRS")?;
    Ok(desktop_entry::desktop_data_directories(
        &units(&home),
        data_home.as_deref(),
        data_dirs.as_deref(),
    )
    .iter()
    .map(|d| String::from_utf16_lossy(d))
    .collect())
}

/// Port of `desktopApplicationIcon` (`packages/util/native-command/src/desktop-entry.ts:59`).
pub async fn desktop_application_icon(
    name: String,
    directories: Vec<String>,
) -> Result<Option<Value>, String> {
    let directories: Vec<Vec<u16>> = directories.iter().map(|d| units(d)).collect();
    Ok(
        desktop_entry::desktop_application_icon(&units(&name), &directories).map(|icon| {
            serde_json::json!({ "bytes": { "$buffer": icon.bytes }, "contentType": icon.content_type })
        }),
    )
}
