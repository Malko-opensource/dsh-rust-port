//! The boot entrypoint's optional and required patch readers.
use super::absolute;
use crate::{
    launch_environment::node_read_error,
    profile_tree::truthy,
    profile_yaml::{located_document, PathPart},
};
use serde_json::{Map, Value};
use std::{
    fmt, fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};
use url::{Position, Url};
#[path = "patch_input_contract.rs"]
mod contract;

#[derive(Debug)]
pub struct PatchInputError {
    pub name: &'static str,
    pub message: String,
}
impl PatchInputError {
    fn error(message: String) -> Self {
        Self {
            name: "Error",
            message,
        }
    }
    fn type_error(message: &str) -> Self {
        Self {
            name: "TypeError",
            message: message.into(),
        }
    }
}
impl fmt::Display for PatchInputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.name, self.message)
    }
}
impl std::error::Error for PatchInputError {}

type Rows = Vec<Map<String, Value>>;
type Result<T> = std::result::Result<T, PatchInputError>;

pub(crate) fn node_file_url(path: &Path) -> Result<String> {
    // A URL converts JS strings to scalar values, even when the Windows path used for I/O
    // contains an unpaired surrogate.
    #[cfg(windows)]
    let url_path = path.to_string_lossy();
    #[cfg(windows)]
    let url_path = Path::new(url_path.as_ref());
    #[cfg(not(windows))]
    let url_path = path;
    let url = Url::from_file_path(url_path)
        .map_err(|_| PatchInputError::type_error("Invalid file URL path"))?;
    // Node drops localhost from a file authority and preserves the spelling of a drive letter.
    let mut href = if url.host_str() == Some("localhost") {
        "file://".into()
    } else {
        url[..Position::BeforePath].to_owned()
    };
    let path_text = url.path();
    #[cfg(windows)]
    let corrected = {
        let native = path.as_os_str().to_string_lossy();
        let bytes = native.strip_prefix(r"\\?\").unwrap_or(&native).as_bytes();
        if bytes.len() >= 2
            && bytes[1] == b':'
            && bytes[0].is_ascii_alphabetic()
            && path_text.as_bytes().get(2) == Some(&b':')
        {
            let mut adjusted = path_text.to_owned();
            adjusted.replace_range(1..2, &char::from(bytes[0]).to_string());
            Some(adjusted)
        } else {
            None
        }
    };
    #[cfg(windows)]
    let path_text = corrected.as_deref().unwrap_or(path_text);
    for ch in path_text.chars() {
        match ch {
            '[' => href.push_str("%5B"),
            ']' => href.push_str("%5D"),
            '^' => href.push_str("%5E"),
            '|' => href.push_str("%7C"),
            '~' => href.push_str("%7E"),
            other => href.push(other),
        }
    }
    Ok(href)
}

fn scan_entries(
    entries: &[Value],
    path: &mut Vec<PathPart>,
    base: &Path,
    edits: &mut Vec<(Vec<PathPart>, String)>,
) -> Result<()> {
    for (index, row) in entries.iter().enumerate() {
        if row.is_null() {
            return Err(PatchInputError::type_error(
                "Cannot read properties of null (reading 'name')",
            ));
        }
        path.push(PathPart::Index(index));
        if let Some(name) = row.get("name").and_then(Value::as_str).filter(|name| {
            crate::native_path_expressions::profile::overlay_absolute(name)
                || contract::RELATIVE_PREFIXES
                    .iter()
                    .any(|pre| name.starts_with(pre))
        }) {
            let file = absolute(base, name).map_err(PatchInputError::error)?;
            edits.push((path.clone(), node_file_url(&file)?));
        }
        if truthy(row.get("group")) {
            if let Some(children) = row.get("config").and_then(Value::as_array) {
                path.push(PathPart::Key("config".into()));
                scan_entries(children, path, base, edits)?;
                path.pop();
            }
        }
        path.pop();
    }
    Ok(())
}

pub(super) fn parse(bin: &str, path: &Path, text: &str, label: &str) -> Result<Rows> {
    let file = path.to_string_lossy();
    let mut doc = located_document(text)
        .map_err(|e| PatchInputError::error(contract::yaml_error(bin, label, &file, &e.message)))?;
    let list = doc
        .value
        .as_array()
        .ok_or_else(|| PatchInputError::error(contract::list_error(bin, label, &file)))?;
    if let Some(index) = list.iter().position(|entry| !entry.is_object()) {
        return Err(PatchInputError::error(contract::entry_error(
            bin, label, index, &file,
        )));
    }
    let full = if path.is_absolute() {
        PathBuf::from(path)
    } else {
        std::path::absolute(path).map_err(|e| PatchInputError::error(e.to_string()))?
    };
    let base = full.parent().unwrap_or(&full);
    let mut edits = Vec::new();
    for (index, row) in list.iter().enumerate() {
        if let Some(insert) = row.get("insert").filter(|v| !v.is_null()) {
            let rows = insert.as_array().ok_or_else(|| {
                PatchInputError::type_error("patch.insert?.forEach is not a function")
            })?;
            scan_entries(
                rows,
                &mut vec![PathPart::Index(index), PathPart::Key("insert".into())],
                base,
                &mut edits,
            )?;
        }
    }
    doc.replace_shared_names(edits);
    let Value::Array(rows) = doc.value else {
        unreachable!("checked patch list")
    };
    Ok(rows
        .into_iter()
        .map(|row| match row {
            Value::Object(row) => row,
            _ => unreachable!("checked patch mapping"),
        })
        .collect())
}

pub fn load_optional_patches(bin: &str, path: &Path) -> Result<Option<Rows>> {
    let data = match fs::read(path) {
        Ok(data) => data,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => {
            return Err(PatchInputError::error(contract::optional_read_error(
                bin,
                &path.to_string_lossy(),
                &node_read_error(path, &e),
            )))
        }
    };
    parse(
        bin,
        path,
        &String::from_utf8_lossy(&data),
        contract::OPTIONAL,
    )
    .map(Some)
}

pub fn load_overlay_patches(bin: &str, path: &Path) -> Result<Rows> {
    let data = fs::read(path).map_err(|e| {
        PatchInputError::error(contract::required_read_error(
            bin,
            &path.to_string_lossy(),
            &node_read_error(path, &e),
        ))
    })?;
    parse(
        bin,
        path,
        &String::from_utf8_lossy(&data),
        contract::REQUIRED,
    )
}
