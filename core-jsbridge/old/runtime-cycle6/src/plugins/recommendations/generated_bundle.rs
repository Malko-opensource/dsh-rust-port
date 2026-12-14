//! creation-recommendations/src/generated-bundle.ts: admit only a newly
//! named bundle whose patch adds its own rows, with built entries and
//! portable links. Executes nothing.
use crate::plugins::plugin_manager::yaml_nodes::{self, Node};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

const RUNTIME_EXTENSIONS: [&str; 3] = [".js", ".mjs", ".cjs"];

fn extname(path: &str) -> String {
    let file = path.rsplit('/').next().unwrap_or(path);
    file.rfind('.').filter(|at| *at > 0).map(|at| file[at..].to_owned()).unwrap_or_default()
}

/// `containedFile(directory, file)`: the real path, which must stay inside.
fn contained_file(directory: &Path, file: &str) -> Result<PathBuf, String> {
    let root = std::fs::canonicalize(directory).map_err(|e| e.to_string())?;
    let joined = if Path::new(file).is_absolute() { PathBuf::from(file) } else { directory.join(file) };
    let path = std::fs::canonicalize(&joined).map_err(|e| e.to_string())?;
    if !path.starts_with(&root) || path == root {
        return Err("Generated bundle files must remain inside their reserved directory.".into());
    }
    Ok(path)
}

/// The core-schema JSON of a YAML node; aliases are refused (`maxAliasCount: 0`).
fn to_json(node: &Node) -> Result<Value, String> {
    Ok(match node {
        Node::Alias => return Err("Generated patches must use plain YAML without custom tags or includes.".into()),
        Node::Scalar { tagged: true, .. } | Node::Seq { tagged: true, .. } | Node::Map { tagged: true, .. } => {
            return Err("Generated patches must use plain YAML without custom tags or includes.".into())
        }
        Node::Scalar { value, plain: false, .. } => Value::String(value.clone()),
        Node::Scalar { value, .. } => match value.as_str() {
            "" | "~" | "null" | "Null" | "NULL" => Value::Null,
            "true" | "True" | "TRUE" => Value::Bool(true),
            "false" | "False" | "FALSE" => Value::Bool(false),
            other => other
                .parse::<i64>()
                .map(Value::from)
                .or_else(|_| other.parse::<f64>().ok().filter(|f| f.is_finite()).map(Value::from).ok_or(()))
                .unwrap_or_else(|_| Value::String(other.to_owned())),
        },
        Node::Seq { items, .. } => Value::Array(items.iter().map(to_json).collect::<Result<_, _>>()?),
        Node::Map { pairs, .. } => {
            let mut out = Map::new();
            for (key, value) in pairs {
                let key = match to_json(key)? {
                    Value::String(s) => s,
                    other => other.to_string(),
                };
                out.insert(key, to_json(value)?);
            }
            Value::Object(out)
        }
    })
}

/// `resolve.exports` `resolve(manifest, specifier)` with the default
/// conditions (`default`, `import`, `node`): the first target, if any.
pub fn exported_entry(manifest: &Value, specifier: &str) -> Option<String> {
    let name = manifest.get("name")?.as_str()?;
    let subpath = if specifier == name { ".".to_owned() } else { format!(".{}", specifier.strip_prefix(name)?) };
    let exports = manifest.get("exports")?;
    let map: Map<String, Value> = match exports {
        Value::Object(map) if map.keys().any(|k| k.starts_with('.')) => map.clone(),
        other => Map::from_iter([(".".to_owned(), other.clone())]),
    };
    fn conditioned(value: &Value, star: Option<&str>) -> Option<String> {
        match value {
            Value::String(target) => Some(match star {
                Some(star) => target.replace('*', star),
                None => target.clone(),
            }),
            Value::Array(items) => items.iter().find_map(|item| conditioned(item, star)),
            Value::Object(conditions) => conditions
                .iter()
                .filter(|(key, _)| matches!(key.as_str(), "default" | "import" | "node"))
                .find_map(|(_, value)| conditioned(value, star)),
            _ => None,
        }
    }
    if let Some(value) = map.get(&subpath) {
        return conditioned(value, None);
    }
    let mut best: Option<(&String, &Value, String)> = None;
    for (key, value) in &map {
        let Some((prefix, suffix)) = key.split_once('*') else { continue };
        if subpath.starts_with(prefix) && subpath.ends_with(suffix) && subpath.len() >= prefix.len() + suffix.len() {
            let star = subpath[prefix.len()..subpath.len() - suffix.len()].to_owned();
            if best.as_ref().is_none_or(|(k, _, _)| key.len() > k.len()) {
                best = Some((key, value, star));
            }
        }
    }
    best.and_then(|(_, value, star)| conditioned(value, Some(&star)))
}

fn is_built_file(directory: &Path, target: Option<&str>) -> bool {
    let Some(target) = target.filter(|t| RUNTIME_EXTENSIONS.contains(&extname(t).as_str())) else { return false };
    contained_file(directory, target).is_ok_and(|entry| std::fs::symlink_metadata(entry).is_ok_and(|m| m.is_file()))
}

fn validate_links(root: &Path, directory: &Path) -> Result<(), String> {
    for entry in std::fs::read_dir(directory).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        if kind.is_symlink() {
            let link = std::fs::read_link(&path).map_err(|e| e.to_string())?;
            if link.is_absolute() {
                return Err("Generated bundle links must be relative and stay inside the bundle.".into());
            }
            contained_file(root, &path.parent().unwrap_or(root).join(link).to_string_lossy())?;
        } else if kind.is_dir() {
            validate_links(root, &path)?;
        }
    }
    Ok(())
}

/// `validateGeneratedBundle(directory, name)`.
pub fn validate_generated_bundle(directory: &Path, name: &str) -> Result<(), String> {
    let manifest_path = contained_file(directory, "package.json")?;
    let manifest: Value = serde_json::from_str(&std::fs::read_to_string(&manifest_path).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let shape = || "Generated bundle package.json does not have the reserved shape.".to_owned();
    if manifest.get("name").and_then(Value::as_str) != Some(name)
        || !manifest.get("version").and_then(Value::as_str).is_some_and(|v| !v.is_empty())
        || manifest.get("main").is_some_and(|m| !m.is_string())
        || manifest.pointer("/dsh/bundle/patch").and_then(Value::as_str) != Some("./cordis.patch.yml")
        || manifest.pointer("/dsh/client").is_some_and(|c| !c.is_object())
    {
        return Err(shape());
    }
    let patch_path = contained_file(directory, "./cordis.patch.yml")?;
    let text = std::fs::read_to_string(&patch_path).map_err(|e| e.to_string())?;
    let plain = || "Generated patches must use plain YAML without custom tags or includes.".to_owned();
    let node = yaml_nodes::parse(&text).map_err(|_| plain())?.ok_or_else(shape)?;
    let patch = to_json(&node)?;
    let operations = patch.as_array().filter(|ops| !ops.is_empty()).ok_or_else(shape)?;
    let mut ids: Vec<String> = Vec::new();
    for operation in operations {
        let object = operation.as_object().filter(|o| o.len() == 1).ok_or_else(shape)?;
        let rows = object.get("insert").and_then(Value::as_array).filter(|r| !r.is_empty()).ok_or_else(shape)?;
        for row in rows {
            let id = row.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()).ok_or_else(shape)?;
            let module = row.get("name").and_then(Value::as_str).filter(|s| !s.is_empty()).ok_or_else(shape)?;
            if row.get("group").is_some_and(|g| g != &Value::Bool(false)) {
                return Err(shape());
            }
            if !id.starts_with(&format!("{name}:")) || ids.iter().any(|i| i == id) || (module != name && !module.starts_with(&format!("{name}/"))) {
                return Err("Generated bundles must add uniquely named rows from their own package.".into());
            }
            ids.push(id.to_owned());
            let target = if manifest.get("exports").is_none() {
                Some(if module == name {
                    manifest.get("main").and_then(Value::as_str).unwrap_or("./index.js").to_owned()
                } else {
                    format!("./{}", &module[name.len() + 1..])
                })
            } else {
                exported_entry(&manifest, module)
            };
            let Some(target) = target.filter(|t| RUNTIME_EXTENSIONS.contains(&extname(t).as_str())) else {
                return Err(format!("Build and export the runtime entry for {module} before installation."));
            };
            let entry = contained_file(directory, &target)?;
            if !std::fs::symlink_metadata(&entry).is_ok_and(|m| m.is_file()) {
                return Err(format!("The runtime entry for {module} must be a built file."));
            }
        }
    }
    if manifest.pointer("/dsh/client").is_some() && !is_built_file(directory, exported_entry(&manifest, &format!("{name}/client")).as_deref()) {
        return Err("Build and export the \"./client\" entry before installation.".into());
    }
    validate_links(&std::fs::canonicalize(directory).map_err(|e| e.to_string())?, directory)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;

    const NAME: &str = "@dsh-local/view-1";

    fn bundle(patch: &str, manifest: Value, files: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("package.json"), manifest.to_string()).unwrap();
        fs::write(dir.path().join("cordis.patch.yml"), patch).unwrap();
        for (file, contents) in files {
            let path = dir.path().join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents).unwrap();
        }
        dir
    }

    fn manifest(extra: Value) -> Value {
        let mut out = json!({"name": NAME, "version": "1.0.0", "dsh": {"bundle": {"patch": "./cordis.patch.yml"}}});
        for (k, v) in extra.as_object().unwrap() {
            out[k] = v.clone();
        }
        out
    }

    #[test]
    fn admits_own_rows_and_refuses_edits_duplicates_and_foreign_rows() {
        let row = |id: &str, name: &str| format!("- insert:\n    - id: '{id}'\n      name: '{name}'\n");
        let ok = bundle(&row(&format!("{NAME}:main"), NAME), manifest(json!({})), &[("index.js", "")]);
        validate_generated_bundle(ok.path(), NAME).unwrap();
        for patch in [
            row("other:main", NAME),
            row(&format!("{NAME}:main"), "@acme/other"),
            format!("{}    - id: '{NAME}:main'\n      name: '{NAME}'\n", row(&format!("{NAME}:main"), NAME)),
            format!("- id: tool-bash\n  disabled: true\n"),
        ] {
            let dir = bundle(&patch, manifest(json!({})), &[("index.js", "")]);
            assert!(validate_generated_bundle(dir.path(), NAME).is_err(), "{patch}");
        }
        let wrong = bundle(&row(&format!("{NAME}:main"), NAME), manifest(json!({"name": "@dsh-local/view-2"})), &[("index.js", "")]);
        assert!(validate_generated_bundle(wrong.path(), NAME).is_err());
    }

    #[test]
    fn refuses_custom_tags_aliases_unbuilt_entries_and_escaping_links() {
        let tag = bundle("- insert: !!js 'process.exit()'", manifest(json!({})), &[]);
        assert!(validate_generated_bundle(tag.path(), NAME).is_err());
        let alias = bundle(&format!("- insert:\n    - &r {{id: '{NAME}:a', name: '{NAME}'}}\n- insert: [*r]\n"), manifest(json!({})), &[("index.js", "")]);
        assert!(validate_generated_bundle(alias.path(), NAME).is_err());
        let source = bundle(&format!("- insert:\n    - {{id: '{NAME}:a', name: '{NAME}'}}\n"), manifest(json!({"main": "./src/index.ts"})), &[("src/index.ts", "")]);
        assert_eq!(validate_generated_bundle(source.path(), NAME).unwrap_err(), format!("Build and export the runtime entry for {NAME} before installation."));
        let exported = bundle(
            &format!("- insert:\n    - {{id: '{NAME}:a', name: '{NAME}/feature'}}\n"),
            manifest(json!({"exports": {"./feature": {"import": "./dist/feature.mjs"}, "./client": "./dist/client.js"}, "dsh": {"bundle": {"patch": "./cordis.patch.yml"}, "client": {}}})),
            &[("dist/feature.mjs", ""), ("dist/client.js", "")],
        );
        validate_generated_bundle(exported.path(), NAME).unwrap();
        fs::remove_file(exported.path().join("dist/client.js")).unwrap();
        assert_eq!(validate_generated_bundle(exported.path(), NAME).unwrap_err(), "Build and export the \"./client\" entry before installation.");
        let linked = bundle(&format!("- insert:\n    - {{id: '{NAME}:a', name: '{NAME}'}}\n"), manifest(json!({})), &[("index.js", "")]);
        std::os::unix::fs::symlink("/etc/hosts", linked.path().join("escape")).unwrap();
        assert!(validate_generated_bundle(linked.path(), NAME).is_err());
        fs::remove_file(linked.path().join("escape")).unwrap();
        std::os::unix::fs::symlink("index.js", linked.path().join("alias.js")).unwrap();
        validate_generated_bundle(linked.path(), NAME).unwrap();
    }

    #[test]
    fn refuses_custom_tags_on_collections_and_accepts_core_ones() {
        let custom = bundle(&format!("- !custom {{insert: [{{id: '{NAME}:a', name: '{NAME}'}}]}}\n"), manifest(json!({})), &[("index.js", "")]);
        assert_eq!(validate_generated_bundle(custom.path(), NAME).unwrap_err(), "Generated patches must use plain YAML without custom tags or includes.");
        let custom_seq = bundle(&format!("- insert: !custom [{{id: '{NAME}:a', name: '{NAME}'}}]\n"), manifest(json!({})), &[("index.js", "")]);
        assert!(validate_generated_bundle(custom_seq.path(), NAME).is_err());
        let core = bundle(&format!("- !!map {{insert: !!seq [{{id: '{NAME}:a', name: '{NAME}'}}]}}\n"), manifest(json!({})), &[("index.js", "")]);
        validate_generated_bundle(core.path(), NAME).unwrap();
    }

    #[test]
    fn resolves_exports_like_resolve_exports() {
        let m = json!({"name": "p", "exports": {".": {"require": "./c.cjs", "import": "./m.mjs"}, "./sub/*": "./dist/*.js"}});
        assert_eq!(exported_entry(&m, "p").as_deref(), Some("./m.mjs"));
        assert_eq!(exported_entry(&m, "p/sub/a").as_deref(), Some("./dist/a.js"));
        assert_eq!(exported_entry(&m, "p/other"), None);
        assert_eq!(exported_entry(&json!({"name": "p", "exports": "./x.js"}), "p").as_deref(), Some("./x.js"));
    }
}
