use crate::profile_compatibility::{evaluate, warning, Exemptions};
use crate::profile_packages::bare_manifest;
use crate::profile_tree::{truthy, Tree};
use crate::profile_yaml;
use serde_json::Value;
use std::{
    collections::HashSet,
    fs,
    io::ErrorKind,
    path::{Component, Path, PathBuf},
};
use url::Url;

pub(crate) fn absolute(base: &Path, name: &str) -> Result<PathBuf, String> {
    let full = std::path::absolute(base.join(name)).map_err(|e| e.to_string())?;
    let mut path = PathBuf::new();
    for part in full.components() {
        if part == Component::ParentDir {
            path.pop();
        } else {
            path.push(part);
        }
    }
    Ok(path)
}

pub(crate) mod patch_inputs;

pub(crate) fn file_layer(path: &Path, optional: bool, label: &str) -> Result<Option<crate::desktop_profile::Layer>, String> {
    let rows = if label == "patches" {
        patch_inputs::load_optional_patches("dsh", path)
    } else if optional && !path.exists() {
        // loadProfile calls existsSync before opening its required user overlay.
        return Ok(None);
    } else {
        patch_inputs::load_overlay_patches("dsh", path).map(Some)
    };
    Ok(rows.map_err(|e| e.message)?.map(|patches| crate::desktop_profile::Layer {
        package: path.display().to_string(), patches,
    }))
}

fn include_filename(base: &Url, name: &str) -> Result<PathBuf, String> {
    let bytes = name.as_bytes();
    if cfg!(windows)
        && bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'/' | b'\\')
    {
        return absolute(Path::new(""), name);
    }
    let url = base.join(name).map_err(|e| e.to_string())?;
    let escaped = url.path().to_ascii_lowercase();
    if escaped.contains("%2f") || (cfg!(windows) && escaped.contains("%5c")) {
        return Err("file URL contains an encoded path separator".into());
    }
    url.to_file_path()
        .map_err(|_| format!("Cannot convert {url} to a file path"))
}

fn manifest(name: &str, base: &Url) -> Result<Option<Value>, String> {
    if crate::native_path_expressions::profile::specifier_relative(name) && !name.starts_with('.') && !name.starts_with("file:") {
        let dir = include_filename(base, ".")?;
        return bare_manifest(name, &dir);
    }
    let requested = if crate::native_path_expressions::profile::specifier_absolute(name) {
        PathBuf::from(name)
    } else {
        include_filename(base, name)?
    };
    let file = match dunce::canonicalize(&requested) {
        Ok(file) => file,
        Err(e)
            if matches!(
                e.kind(),
                ErrorKind::NotFound | ErrorKind::NotADirectory | ErrorKind::IsADirectory
            ) =>
        {
            return Ok(None)
        }
        Err(e) => return Err(e.to_string()),
    };
    for dir in file.ancestors().skip(1) {
        let path = dir.join("package.json");
        match fs::read(&path) {
            Ok(bytes) => {
                return serde_json::from_str(&String::from_utf8_lossy(&bytes))
                    .map(Some)
                    .map_err(|e| format!("{}: {e}", path.display()))
            }
            Err(e) if e.kind() == ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
    }
    Ok(None)
}

struct Admission<'a> {
    exemptions: &'a Exemptions,
    runtime: &'a Value,
    warn: &'a mut dyn FnMut(String),
    includes: HashSet<PathBuf>,
}

impl Admission<'_> {
    fn denial(&self, name: &str, base: &Url) -> Option<String> {
        match manifest(name, base).and_then(|m| match m {
            Some(m) => evaluate(&m, self.exemptions, self.runtime),
            None => Ok(None),
        }) {
            Ok(result) => result.filter(|i| !i.exempted).map(|i| warning(&i)),
            Err(e) => Some(format!(
                "its declared dsh requirements cannot be validated: {e}"
            )),
        }
    }

    fn included(&mut self, config: &Value, base: &Url) -> Result<Option<String>, String> {
        let Some(path) = config["path"].as_str() else {
            return Ok(None);
        };
        if !matches!(
            Path::new(path).extension().and_then(|s| s.to_str()),
            Some("yml" | "yaml" | "json")
        ) {
            return Ok(None);
        }
        let requested = include_filename(base, path)?;
        let file = if requested.exists() {
            dunce::canonicalize(&requested).map_err(|e| e.to_string())?
        } else {
            requested
        };
        if self.includes.contains(&file) {
            return Ok(None);
        }
        let rows = match fs::read(&file) {
            Ok(raw) => match profile_yaml::patches(&String::from_utf8_lossy(&raw)) {
                Ok(rows) => rows.into_iter().map(Value::Object).collect(),
                Err(_) => return Ok(None),
            },
            Err(e) if e.kind() == ErrorKind::NotFound => match config["initial"].as_array() {
                Some(rows) => rows.clone(),
                None => return Ok(None),
            },
            Err(_) => return Ok(None),
        };
        let mut tree = Tree::with_entries(rows, config.get("patches"))?;
        tree.warnings.drain(..).for_each(&mut *self.warn);
        let child_base = Url::from_file_path(&file).map_err(|_| "invalid include base")?;
        self.includes.insert(file.clone());
        let blocked = self.walk(tree.rows_mut(), &child_base);
        self.includes.remove(&file);
        Ok(blocked?.then(||format!("its included file {} reaches an incompatible plugin, and that file is never rewritten",file.display())))
    }

    fn walk(&mut self, rows: &mut [Value], base: &Url) -> Result<bool, String> {
        let mut blocked = false;
        for row in rows {
            if row["disabled"] == true && !truthy(row.get("group")) {
                continue;
            }
            let Some(name) = row["name"].as_str().map(str::to_owned) else {
                continue;
            };
            let mut reason = self.denial(&name, base);
            if reason.is_none() {
                if row["group"] == true
                    || matches!(
                        name.as_str(),
                        "cordis:group" | "@deepseek-ai/cordis-plugin-group"
                    )
                {
                    if let Some(group) = row.get_mut("config").and_then(Value::as_array_mut) {
                        blocked |= self.walk(group, base)?;
                    }
                }
                if matches!(
                    name.as_str(),
                    "cordis:include" | "@deepseek-ai/cordis-plugin-include"
                ) {
                    reason = self.included(&row["config"], base)?;
                }
            }
            if let Some(reason) = reason {
                let label = row["id"]
                    .as_str()
                    .map_or_else(|| name, |s| format!("row {}", Value::from(s)));
                row["disabled"] = Value::Bool(true);
                if truthy(row.get("group")) {
                    row["group"] = Value::Bool(false);
                }
                (self.warn)(format!("dsh: disabling profile plugin {label}: {reason}"));
                blocked = true;
            }
        }
        Ok(blocked)
    }
}

pub(crate) fn check(
    tree: &mut Tree,
    dir: &Path,
    runtime: &Value,
    warn: &mut dyn FnMut(String),
) -> Result<(), String> {
    let base = Url::from_directory_path(std::path::absolute(dir).map_err(|e| e.to_string())?)
        .map_err(|_| "missing profile resolution base")?;
    let policy = crate::profile_compatibility::read_profile(dir);
    policy.warnings.into_iter().for_each(&mut *warn);
    Admission {
        exemptions: &policy.exemptions,
        runtime,
        warn,
        includes: HashSet::new(),
    }
    .walk(tree.rows_mut(), &base)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn inserted_relative_paths_are_anchored_to_the_overlay_and_assertion_names_stay_literal() {
        let tmp = tempfile::tempdir().unwrap();
        let layer = tmp.path().join("nested").join("overlay.yml");
        let patches=patch_inputs::parse("dsh", &layer, "- id: old\n  name: ./check.js\n- insert:\n  - name: cordis:group\n    group: true\n    config:\n      - name: ../p/index.js\n", "overlay").unwrap();
        assert_eq!(patches[0]["name"], "./check.js");
        // Node's `pathToFileURL` also escapes `~` (a Windows temp directory can be
        // an 8.3 name such as `RUNNER~1`), which the `url` crate keeps.
        let expected = Url::from_file_path(tmp.path().join("p/index.js")).unwrap();
        assert_eq!(
            patches[1]["insert"][0]["config"][0]["name"],
            expected.as_str().replace('~', "%7E")
        );
    }

    #[test]
    fn native_includes_handle_cycles_initial_rows_and_filesystem_module_ownership() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        fs::create_dir(dir.join("plugin")).unwrap();
        fs::create_dir(dir.join("trees")).unwrap();
        fs::write(
            dir.join("plugin/package.json"),
            r#"{"name":"p","version":"1.0.0","engines":{"dsh":">=100"}}"#,
        )
        .unwrap();
        fs::write(dir.join("plugin/entry.js"), "").unwrap();
        let included = dir.join("trees/outer.json");
        let original=json!([
            {"name":"cordis:include","config":{"path":"./outer.json"}},
            {"name":"cordis:include","id":"fallback","config":{"path":"./missing.yml","initial":[{"id":"p","name":"../plugin/entry.js"}]}}
        ]).to_string();
        fs::write(&included, &original).unwrap();
        let mut tree = Tree::with_entries(
            vec![
                json!({"id":"outer","name":"cordis:include","config":{"path":"trees/outer.json"}}),
            ],
            None,
        )
        .unwrap();
        let mut warnings = Vec::new();
        check(
            &mut tree,
            dir,
            &json!("1.0.0"),
            &mut |message| warnings.push(message),
        )
        .unwrap();
        assert_eq!(warnings.len(), 3);
        assert!(warnings[0].contains("row \"p\""));
        assert!(warnings[1].contains("row \"fallback\""));
        assert!(warnings[2].contains("row \"outer\""));
        assert_eq!(tree.rows_mut()[0]["disabled"], true);
        assert_eq!(fs::read_to_string(included).unwrap(), original);
        assert!(!dir.join("trees/missing.yml").exists());
    }
}
