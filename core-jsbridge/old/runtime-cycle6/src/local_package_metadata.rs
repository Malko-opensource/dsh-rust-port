use crate::package_resources::{self, PluginDictionaries};
use crate::profile_packages::{self, Installed};
use serde_json::{Map, Value};
use std::collections::{HashSet, VecDeque};
use std::{
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
};

fn missing(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}

fn package_name(specifier: &str) -> Option<&str> {
    let parts: Vec<_> = specifier.split('/').collect();
    let first = parts.first()?.strip_prefix('@').unwrap_or(parts[0]);
    if parts.iter().any(|p| {
        p.is_empty() || p.starts_with(['.', '#']) || p.contains(['\\', ':', '%', '?', '#', '\0'])
    }) || first.is_empty()
    {
        return None;
    }
    match parts.as_slice() {
        [scope] if scope.starts_with('@') => None,
        [scope, name, ..] if scope.starts_with('@') => {
            specifier.get(..scope.len() + 1 + name.len())
        }
        [package, ..] => Some(package),
        _ => None,
    }
}

fn read_object(path: &Path) -> Result<Map<String, Value>, String> {
    let label = path.display();
    if !fs::metadata(path)
        .map_err(|e| format!("{label}: {e}"))?
        .is_file()
    {
        return Err(format!("{label}: expected a regular file"));
    }
    let bytes = fs::read(path).map_err(|e| format!("{label}: {e}"))?;
    let value: Value = serde_json::from_str(&String::from_utf8_lossy(&bytes))
        .map_err(|e| format!("{label}: {e}"))?;
    match value {
        Value::Object(map) => Ok(map),
        _ => Err(format!("{label} must be an object")),
    }
}

enum Target {
    Unmatched,
    Blocked,
    Path(String),
}

fn export_target(target: &Value, capture: Option<&str>) -> Result<Target, ()> {
    match target {
        Value::Null => Ok(Target::Blocked),
        Value::String(target) => {
            let target = target.strip_prefix("./").ok_or(())?;
            let path = capture.map_or_else(|| target.to_owned(), |part| target.replace('*', part));
            if path.split('/').any(|p| {
                p.is_empty()
                    || matches!(p, "." | "..")
                    || p.eq_ignore_ascii_case("node_modules")
                    || p.contains(['\\', ':', '%', '?', '#', '\0', '*'])
            }) {
                return Err(());
            }
            Ok(Target::Path(path))
        }
        Value::Array(targets) => {
            let mut result = Ok(Target::Blocked);
            for target in targets {
                match export_target(target, capture) {
                    selected @ Ok(Target::Path(_)) => return selected,
                    Ok(Target::Unmatched) => {}
                    candidate => result = candidate,
                }
            }
            result
        }
        Value::Object(conditions) => {
            for (key, target) in conditions {
                if matches!(
                    key.as_str(),
                    "node" | "import" | "default" | "module-sync" | "node-addons"
                ) {
                    match export_target(target, capture)? {
                        Target::Unmatched => continue,
                        other => return Ok(other),
                    }
                }
            }
            Ok(Target::Unmatched)
        }
        _ => Err(()),
    }
}

struct LocalPackage {
    root: PathBuf,
    manifest: Map<String, Value>,
}

impl LocalPackage {
    fn open(dir: &Path) -> Result<Self, String> {
        let root = dunce::canonicalize(dir).map_err(|e| e.to_string())?;
        let manifest = read_object(&root.join("package.json"))?;
        Ok(Self { root, manifest })
    }

    fn resource(&self, subpath: &str) -> Result<Option<PathBuf>, String> {
        let key = format!("./{subpath}");
        let exports = self.manifest.get("exports").filter(|v| !v.is_null());
        let target = match exports {
            None => Some(subpath.to_owned()),
            Some(Value::Object(entries)) if entries.keys().any(|k| k.starts_with('.')) => {
                if entries.keys().any(|k| !k.starts_with('.')) {
                    return Err("Invalid package configuration: mixed exports keys".into());
                }
                let selected = entries.get(&key).map(|exact| (exact, None)).or_else(|| {
                    entries
                        .iter()
                        .filter_map(|(pattern, target)| {
                            let (prefix, suffix) = pattern.split_once('*')?;
                            if suffix.contains('*') {
                                return None;
                            }
                            let middle = key.strip_prefix(prefix)?.strip_suffix(suffix)?;
                            (!middle.is_empty())
                                .then_some(((prefix.len(), pattern.len()), (target, Some(middle))))
                        })
                        .max_by_key(|(rank, _)| *rank)
                        .map(|(_, selected)| selected)
                });
                match selected {
                    None => None,
                    Some((target, capture)) => match export_target(target, capture)
                        .map_err(|_| format!("Invalid \"exports\" target {target} for {key}"))?
                    {
                        Target::Path(path) => Some(path),
                        Target::Blocked | Target::Unmatched => None,
                    },
                }
            }
            Some(_) => None,
        };
        let Some(target) = target else {
            return Ok(None);
        };
        let path = self.root.join(target);
        let real = match dunce::canonicalize(&path) {
            Ok(real) => real,
            Err(e) if missing(&e) => return Ok(None),
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        if !real.starts_with(&self.root) {
            return Err(format!(
                "{}: resource must remain inside its package directory",
                path.display()
            ));
        }
        if real.is_dir() {
            return Err(format!(
                "Directory import '{}' is not supported",
                real.display()
            ));
        }
        Ok(Some(real))
    }

    fn dictionaries(&self, prefix: &str, specifier: &str) -> Result<PluginDictionaries, String> {
        let Some(english) = self.resource(&format!("{prefix}locale/en.json"))? else {
            return Ok(Vec::new());
        };
        let dir = english.parent().expect("resource directory");
        let mut files = fs::read_dir(dir)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        files.sort_by_key(|e| e.file_name());
        let mut dictionaries = Vec::new();
        for file in files {
            let name = file.file_name();
            let name = name.to_string_lossy();
            let Some(language) = name.strip_suffix(".json") else {
                continue;
            };
            let resource = format!("{specifier}/locale/{name}");
            if !crate::package_display_text::is_language_id(language) {
                return Err(format!("{resource} must use a language id as its filename"));
            }
            let language = language.to_ascii_lowercase();
            if dictionaries.iter().any(|(id, _)| id == &language) {
                return Err(format!("{resource} duplicates locale {language}"));
            }
            let path = self
                .resource(&format!("{prefix}locale/{name}"))?
                .ok_or_else(|| format!("Cannot resolve {resource}"))?;
            if path.parent() != Some(dir) {
                return Err(format!(
                    "{resource}: {} must share the English locale directory {}",
                    path.display(),
                    dir.display()
                ));
            }
            let fields =
                package_resources::dictionary(&path.to_string_lossy(), &read_object(&path)?)?;
            dictionaries.push((language, fields));
        }
        Ok(dictionaries)
    }

    fn icon(
        &self,
        prefix: &str,
        manifest: Option<(&Path, &Map<String, Value>)>,
    ) -> Result<Option<String>, String> {
        let file = if let Some((manifest, value)) =
            manifest.and_then(|(p, m)| m.get("icon").map(|i| (p, i)))
        {
            let label = manifest.display();
            let icon = value
                .as_str()
                .filter(|s| package_resources::nonempty(s))
                .ok_or_else(|| format!("{label}: icon must be a non-empty string"))?;
            if icon.starts_with(['/', '\\']) || icon.contains(':') || Path::new(icon).is_absolute()
            {
                return Err(format!("{label}: icon must be a relative file path"));
            }
            let dir = manifest.parent().expect("manifest directory");
            let target = dir.join(icon);
            let real = dunce::canonicalize(&target).map_err(|e| format!("{label}: {e}"))?;
            if !real.starts_with(dir) {
                return Err(format!(
                    "{label}: icon must remain inside its manifest directory"
                ));
            }
            (target, real, label.to_string())
        } else {
            let Some(path) = self.resource(&format!("{prefix}icon"))? else {
                return Ok(None);
            };
            (path.clone(), path.clone(), path.display().to_string())
        };
        let (target, real, label) = file;
        if !fs::metadata(&real)
            .map_err(|e| format!("{label}: {e}"))?
            .is_file()
        {
            return Err(format!("{label}: icon must be a regular file"));
        }
        let mut file = File::open(real).map_err(|e| format!("{label}: {e}"))?;
        let metadata = file.metadata().map_err(|e| format!("{label}: {e}"))?;
        if !metadata.is_file() {
            return Err(format!("{label}: icon must be a regular file"));
        }
        let limit = crate::package_icon_policy::MAX_BYTES;
        if metadata.len() > limit as u64 {
            return Err(format!("{label}: icon exceeds 256 KiB"));
        }
        let mut bytes = Vec::new();
        file.by_ref()
            .take(limit as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| format!("{label}: {e}"))?;
        package_resources::encode_icon(&target.to_string_lossy(), &label, &bytes).map(Some)
    }

    fn metadata(&self, specifier: &str, name: &str) -> Result<Map<String, Value>, String> {
        let subpath = specifier.strip_prefix(name).expect("package prefix");
        let prefix = subpath
            .strip_prefix('/')
            .map_or(String::new(), |p| format!("{p}/"));
        let dictionaries = self.dictionaries(&prefix, specifier)?;
        let manifest = if prefix.is_empty() {
            self.resource("package.json")?
                .map(|path| read_object(&path).map(|manifest| (path, manifest)))
                .transpose()?
        } else {
            None
        };
        let mut output = package_resources::localized_fields(
            specifier,
            &dictionaries,
            manifest.as_ref().map(|(_, m)| m),
        );
        match self.icon(&prefix, manifest.as_ref().map(|(p, m)| (p.as_path(), m))) {
            Ok(Some(icon)) => {
                output.insert("icon".into(), icon.into());
            }
            Ok(None) => {}
            Err(e) => {
                output.insert(
                    "error".into(),
                    package_resources::diagnostic(specifier, &e).into(),
                );
            }
        }
        Ok(output)
    }
}

fn dependency_names(manifest: &Map<String, Value>) -> impl Iterator<Item = &str> {
    crate::package_display_text::PROFILE_DEPENDENCY_FIELDS
        .iter()
        .filter_map(|field| manifest.get(*field).and_then(Value::as_object))
        .flat_map(|values| values.keys().map(String::as_str))
}

fn profile_package(name: &str, profile: &Path) -> Option<PathBuf> {
    let manifest = read_object(&profile.join("package.json")).ok()?;
    if dependency_names(&manifest).any(|dep| dep == name) {
        let direct = profile.join("node_modules").join(name);
        if direct.join("package.json").is_file() {
            return Some(direct);
        }
    }
    let bundles = manifest
        .get("dsh")?
        .get("profile")?
        .get("bundles")?
        .as_array()?;
    let bundles: Vec<_> = bundles.iter().filter_map(Value::as_str).collect();
    if bundles.contains(&name) {
        return None;
    }
    let mut seen = HashSet::new();
    for bundle in bundles {
        if package_name(bundle) != Some(bundle)
            || crate::package_resources::official_bundles()
                .retired_bundles
                .contains(bundle)
        {
            continue;
        }
        let Some(Installed::Local(dir)) = profile_packages::resolve(bundle, profile) else {
            continue;
        };
        let Ok(root) = LocalPackage::open(&dir) else {
            continue;
        };
        if root
            .manifest
            .get("dsh")
            .and_then(|d| d.get("bundle"))
            .is_none()
        {
            continue;
        }
        let mut queue = VecDeque::from([root]);
        while let Some(package) = queue.pop_front() {
            for dep in dependency_names(&package.manifest) {
                if package_name(dep) != Some(dep)
                    || seen.contains(dep)
                    || package_resources::CATALOG
                        .packages
                        .get(dep)
                        .is_some_and(|p| p.installed)
                {
                    continue;
                }
                let Some(dir) = profile_packages::local_package(dep, &package.root) else {
                    continue;
                };
                seen.insert(dep.to_owned());
                if dep == name {
                    return Some(dir);
                }
                if let Ok(child) = LocalPackage::open(&dir) {
                    queue.push_back(child);
                }
            }
        }
    }
    None
}

pub(crate) fn plugin_meta(specifier: &str, profile: &Path) -> Option<Value> {
    let name = package_name(specifier)?;
    let ordinary = profile_packages::resolve(name, profile);
    if matches!(ordinary, Some(Installed::Embedded(_))) {
        return package_resources::plugin_meta(specifier);
    }
    let dir = profile_package(name, profile).or(match ordinary {
        Some(Installed::Local(dir)) => Some(dir),
        _ => None,
    });
    let Some(dir) = dir else {
        return package_resources::plugin_meta(specifier);
    };
    match LocalPackage::open(&dir).and_then(|pkg| pkg.metadata(specifier, name)) {
        Ok(fields) if fields.is_empty() => None,
        Ok(fields) => Some(Value::Object(fields)),
        Err(e) => {
            Some(serde_json::json!({ "error": package_resources::diagnostic(specifier, &e) }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_declared_direct_package_then_first_bundled_dependency() {
        let profile = tempfile::tempdir().unwrap();
        let profile_dir = profile.path();
        let modules = profile_dir.join("node_modules");
        let write_manifest = |dir: &Path, manifest: Value| {
            fs::create_dir_all(dir).unwrap();
            fs::write(dir.join("package.json"), manifest.to_string()).unwrap();
        };
        for bundle in ["alpha", "beta"] {
            let dir = modules.join(bundle);
            write_manifest(
                &dir,
                serde_json::json!({
                    "name":bundle, "dsh":{"bundle":{"patch":"cordis.patch.yml"}},
                    "peerDependencies":{"provider":"*"}
                }),
            );
            write_manifest(
                &dir.join("node_modules/provider"),
                serde_json::json!({
                    "name":"provider", "description":bundle
                }),
            );
        }
        write_manifest(
            &modules.join("provider"),
            serde_json::json!({
                "name":"provider", "description":"direct"
            }),
        );
        let selected = serde_json::json!({"dsh":{"profile":{"bundles":["beta","alpha"]}}});
        write_manifest(profile_dir, selected.clone());
        assert_eq!(
            plugin_meta("provider", profile_dir).unwrap()["description"],
            "beta"
        );
        let mut direct = selected;
        direct["dependencies"] = serde_json::json!({"provider":"*"});
        write_manifest(profile_dir, direct);
        assert_eq!(
            plugin_meta("provider", profile_dir).unwrap()["description"],
            "direct"
        );
    }

    #[test]
    fn resolves_profile_text_subpaths_and_icons_without_loading_the_entry() {
        let profile = tempfile::tempdir().unwrap();
        let pkg = profile.path().join("node_modules/@example/localized");
        fs::create_dir_all(pkg.join("l10n")).unwrap();
        fs::write(
            pkg.join("index.js"),
            "throw new Error('plugin must not be evaluated')",
        )
        .unwrap();
        fs::write(pkg.join("badge.PNG"), [1u8, 2, 3]).unwrap();
        fs::write(
            pkg.join("l10n/en.json"),
            r#"{"meta":{"description":"English"}}"#,
        )
        .unwrap();
        fs::write(pkg.join("l10n/ja.json"), r#"{"meta":{"title":"日本語"}}"#).unwrap();
        fs::write(
            pkg.join("package.json"),
            r#"{
          "name":"@example/localized",
          "exports":{".":"./index.js","./package.json":"./package.json",
            "./locale/*.json":"./l10n/*.json",
            "./tools/locale/*.json":"./l10n/*.json",
            "./icon":{"import":"./badge.PNG","default":"./missing.gif"}},
          "description":"Fallback"}"#,
        )
        .unwrap();
        let main = plugin_meta("@example/localized", profile.path()).unwrap();
        assert_eq!(main["title"]["en"], "@example/localized");
        assert_eq!(main["title"]["ja"], "日本語");
        assert_eq!(main["description"]["en"], "English");
        assert_eq!(main["icon"], "data:image/png;base64,AQID");
        let subpath = plugin_meta("@example/localized/tools", profile.path()).unwrap();
        assert_eq!(subpath["title"]["en"], "@example/localized/tools");
        assert!(subpath.get("icon").is_none());
        assert!(plugin_meta("@example/localized/../tools", profile.path()).is_none());
    }
}
