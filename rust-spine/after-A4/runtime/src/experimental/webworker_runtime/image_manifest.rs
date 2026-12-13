//! Port of `src/image-manifest.ts`: the base image's manifest and its validator.

use serde::Serialize;
use serde_json::{Map, Value};

use super::image_layout::LOWERING_VERSION;

/// One file a lazy archive supplies.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ImageLazyFile {
    pub path: String,
    pub size: u64,
}

/// One archive beside the base image whose files arrive on first asynchronous read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ImageLazyArchive {
    pub archive: String,
    pub files: Vec<ImageLazyFile>,
}

/// Fields recorded in the base image's manifest (key order as the original writes them).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageManifest {
    pub root: String,
    pub profile: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installation: Option<String>,
    pub lowered: String,
    pub javascript_entries: u64,
    pub visited_entries: u64,
    pub rewritten_entries: u64,
    pub lazy: Vec<ImageLazyArchive>,
}

fn record_of(value: Option<&Value>) -> Option<&Map<String, Value>> {
    value.and_then(Value::as_object)
}

/// A relative path made of non-empty segments without traversal.
fn relative_path(value: Option<&Value>) -> Option<&str> {
    let text = value?.as_str()?;
    (!text.is_empty()
        && !text.starts_with('/')
        && text
            .split('/')
            .all(|segment| !segment.is_empty() && segment != "." && segment != ".."))
    .then_some(text)
}

/// `typeof value === 'number' && Number.isSafeInteger(value) && value >= 0`.
fn count(value: Option<&Value>) -> Option<u64> {
    let number = value?.as_f64()?;
    (number.fract() == 0.0 && number.abs() <= 9_007_199_254_740_991.0 && number >= 0.0)
        .then_some(number as u64)
}

/// JavaScript `String(value)` for a parsed JSON value (`undefined` for absent).
pub fn js_string(value: Option<&Value>) -> String {
    match value {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::Bool(flag)) => flag.to_string(),
        Some(Value::Number(number)) => {
            crate::scalar_ops::number_text(number.as_f64().unwrap_or(f64::NAN))
        }
        Some(Value::String(text)) => text.clone(),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| match item {
                Value::Null => String::new(),
                other => js_string(Some(other)),
            })
            .collect::<Vec<_>>()
            .join(","),
        Some(Value::Object(_)) => "[object Object]".into(),
    }
}

/// Validate a fetched base-image manifest (`parseImageManifest`).
///
/// # Errors
/// The original's refusal messages, in the original's order.
pub fn parse_image_manifest(value: &Value, path: &str) -> Result<ImageManifest, String> {
    let Some(record) = record_of(Some(value)) else {
        return Err(format!("webworker host: {path} does not hold an object"));
    };
    if record.get("lowered").and_then(Value::as_str) != Some(LOWERING_VERSION) {
        return Err(format!(
            "webworker host: image was lowered by {}, this build runs {LOWERING_VERSION}; rebuild the image",
            js_string(record.get("lowered"))
        ));
    }
    let root = record.get("root").and_then(Value::as_str);
    let profile = record
        .get("profile")
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty());
    let installation = record.get("installation");
    let installation_ok = match installation {
        None => true,
        Some(Value::String(text)) => !text.is_empty(),
        Some(_) => false,
    };
    let javascript_entries = count(record.get("javascriptEntries"));
    let visited_entries = count(record.get("visitedEntries"));
    let rewritten_entries = count(record.get("rewrittenEntries"));
    let lazy = record.get("lazy").and_then(Value::as_array);
    let (
        Some(root),
        Some(profile),
        true,
        Some(javascript_entries),
        Some(visited_entries),
        Some(rewritten_entries),
        Some(lazy),
    ) = (
        root,
        profile,
        installation_ok,
        javascript_entries,
        visited_entries,
        rewritten_entries,
        lazy,
    )
    else {
        return Err(format!(
            "webworker host: {path} lacks a valid root, profile, installation, entry count, or lazy archive list"
        ));
    };
    let mut archives = Vec::new();
    let mut archive_names = std::collections::HashSet::new();
    let mut file_paths = std::collections::HashSet::new();
    for entry in lazy {
        let archive = record_of(Some(entry));
        let name = relative_path(archive.and_then(|a| a.get("archive")));
        let files = archive
            .and_then(|a| a.get("files"))
            .and_then(Value::as_array);
        let (Some(name), Some(files)) = (name, files) else {
            return Err(format!(
                "webworker host: {path} lists an invalid or repeated lazy archive"
            ));
        };
        if archive_names.contains(name) || files.is_empty() {
            return Err(format!(
                "webworker host: {path} lists an invalid or repeated lazy archive"
            ));
        }
        archive_names.insert(name.to_owned());
        let mut parsed = Vec::new();
        for candidate in files {
            let file = record_of(Some(candidate));
            let file_path = relative_path(file.and_then(|f| f.get("path")));
            let size = count(file.and_then(|f| f.get("size")));
            match (file_path, size) {
                (Some(file_path), Some(size)) if !file_paths.contains(file_path) => {
                    file_paths.insert(file_path.to_owned());
                    parsed.push(ImageLazyFile {
                        path: file_path.to_owned(),
                        size,
                    });
                }
                _ => {
                    return Err(format!(
                        "webworker host: {path} lists an invalid or repeated file in lazy archive {name}"
                    ));
                }
            }
        }
        archives.push(ImageLazyArchive {
            archive: name.to_owned(),
            files: parsed,
        });
    }
    Ok(ImageManifest {
        root: root.to_owned(),
        profile: profile.to_owned(),
        installation: installation.and_then(Value::as_str).map(str::to_owned),
        lowered: LOWERING_VERSION.to_owned(),
        javascript_entries,
        visited_entries,
        rewritten_entries,
        lazy: archives,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn accepts_a_valid_manifest_and_drops_unknown_fields() {
        let manifest = parse_image_manifest(
            &json!({"root": "/dsh", "profile": "web", "lowered": LOWERING_VERSION,
                "javascriptEntries": 3, "visitedEntries": 2, "rewrittenEntries": 1, "extra": true,
                "lazy": [{"archive": "lazy/a.tar.gz", "files": [{"path": "node_modules/p/lib/client.a.js", "size": 4}]}]}),
            "config/vfs-manifest.json",
        )
        .unwrap();
        assert_eq!(
            serde_json::to_value(&manifest).unwrap(),
            json!({"root": "/dsh", "profile": "web", "lowered": LOWERING_VERSION,
                "javascriptEntries": 3, "visitedEntries": 2, "rewrittenEntries": 1,
                "lazy": [{"archive": "lazy/a.tar.gz", "files": [{"path": "node_modules/p/lib/client.a.js", "size": 4}]}]})
        );
    }

    #[test]
    fn refuses_other_contracts_and_bad_archives() {
        let path = "m.json";
        assert_eq!(
            parse_image_manifest(&json!([]), path).unwrap_err(),
            "webworker host: m.json does not hold an object"
        );
        assert_eq!(
            parse_image_manifest(&json!({"lowered": 1.5}), path).unwrap_err(),
            "webworker host: image was lowered by 1.5, this build runs dsh-worker-transform/1; rebuild the image"
        );
        let base = |lazy: Value| {
            json!({"root": "/", "profile": "p", "lowered": LOWERING_VERSION,
                "javascriptEntries": 0, "visitedEntries": 0, "rewrittenEntries": 0, "lazy": lazy})
        };
        assert!(parse_image_manifest(
            &base(json!([{"archive": "../x", "files": [{"path": "a", "size": 1}]}])),
            path
        )
        .unwrap_err()
        .ends_with("invalid or repeated lazy archive"));
        assert_eq!(
            parse_image_manifest(&base(json!([{"archive": "x", "files": [{"path": "a", "size": 1}, {"path": "a", "size": 1}]}])), path)
                .unwrap_err(),
            "webworker host: m.json lists an invalid or repeated file in lazy archive x"
        );
    }
}
