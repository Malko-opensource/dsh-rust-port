use crate::host_environment::{assert_bundle_platform, BundlePlatformError, HostEnvironmentFacts};
use crate::package_resources::{bytes, object, Package, CATALOG};
use crate::profile_compatibility::{evaluate, warning, Exemptions};
use crate::{desktop_profile::Layer, profile_yaml};
use serde_json::Value;
use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
};

pub(crate) enum Installed<'a> {
    Embedded(&'a Package),
    Local(PathBuf),
}

fn node_join(dir: &Path, rel: &str) -> PathBuf {
    // Node path.join keeps the first root even when later components start with a separator.
    let mut buf = OsString::from(dir);
    buf.push(std::path::MAIN_SEPARATOR.to_string());
    buf.push(rel);
    let mut path = PathBuf::new();
    for component in Path::new(&buf).components() {
        if component == std::path::Component::ParentDir {
            path.pop();
        } else {
            path.push(component);
        }
    }
    path
}

pub(crate) fn resolve(name: &str, profile_dir: &Path) -> Option<Installed<'static>> {
    if let Some(pkg) = CATALOG.packages.get(name).filter(|p| p.installed) {
        return Some(Installed::Embedded(pkg));
    }
    local_package(name, profile_dir).map(Installed::Local)
}

pub(crate) fn local_package(name: &str, from: &Path) -> Option<PathBuf> {
    let local = from
        .ancestors()
        .filter(|d| d.file_name().is_none_or(|n| n != "node_modules"))
        .map(|d| d.join("node_modules"));
    let extra = std::env::var_os("NODE_PATH");
    local
        .chain(extra.iter().flat_map(std::env::split_paths))
        .map(|dir| node_join(&dir, name))
        .find(|dir| dir.join("package.json").is_file())
}

impl Installed<'_> {
    pub fn manifest(&self) -> Result<Value, String> {
        match self {
            Self::Embedded(pkg) => object(&pkg.manifest).map(Value::Object),
            Self::Local(dir) => {
                let file = dir.join("package.json");
                let raw = fs::read(&file).map_err(|e| {
                    format!(
                        "dsh: failed to read profile manifest {}: {e}",
                        file.display()
                    )
                })?;
                serde_json::from_str(&String::from_utf8_lossy(&raw))
                    .map_err(|e| format!("{}: {e}", file.display()))
            }
        }
    }
}

pub(crate) fn layer(
    name: &str,
    dir: &Path,
    exemptions: &Exemptions,
    runtime: &Value,
) -> Result<Layer, String> {
    let quoted = Value::from(name);
    let pkg = resolve(name,dir).ok_or_else(||format!("Error: dsh: cannot resolve profile bundle {quoted} from the dsh installation or {}; run 'dsh plugin --profile {} install' if its dependency is not installed",dir.display(),dir.file_name().unwrap_or_default().to_string_lossy()))?;
    let error = |reason: String| format!("Error: {reason}");
    let manifest = pkg.manifest().map_err(error)?;
    let bundle = manifest.pointer("/dsh/bundle").ok_or_else(|| {
        format!("Error: dsh: profile bundle {quoted} declares no dsh.bundle in its package.json")
    })?;
    assert_bundle_platform(bundle.get("platforms"), &HostEnvironmentFacts::default()).map_err(
        |e| {
            let class = match e {
                BundlePlatformError::Unsupported { .. } => "UnsupportedBundlePlatformError",
                _ => "Error",
            };
            format!("{class}: {e}")
        },
    )?;
    if let Some(issue) = evaluate(&manifest, exemptions, runtime)
        .map_err(error)?
        .filter(|issue| !issue.exempted)
    {
        return Err(error(warning(&issue)));
    }
    let mut patches = Vec::new();
    match pkg {
        Installed::Embedded(pkg) => {
            for path in &pkg.patches {
                let text = String::from_utf8_lossy(bytes(path).map_err(error)?);
                patches.extend(
                    profile_yaml::patches(&text).map_err(|e| format!("Error: {path}: {e}"))?,
                );
            }
        }
        Installed::Local(dir) => {
            let paths = match &bundle["patch"] {
                Value::String(s) => Some(vec![s.as_str()]),
                Value::Array(arr) => arr.iter().map(Value::as_str).collect(),
                _ => None,
            }
            .ok_or("Error: dsh.bundle.patch must be a file path or a list of file paths")?;
            for path in paths {
                let path = node_join(&dir, path);
                patches.extend(crate::profile_preflight::patch_inputs::load_overlay_patches("dsh", &path)
                    .map_err(|e| e.to_string())?);
            }
        }
    }
    Ok(Layer {
        package: name.into(),
        patches,
    })
}

pub(crate) fn bare_manifest(name: &str, dir: &Path) -> Result<Option<Value>, String> {
    if name.is_empty() || name.starts_with(['.', '/', '\\', '#']) || name.contains(':') {
        return Ok(None);
    }
    let mut parts = name.split('/');
    let first = parts.next().expect("nonempty module name");
    let bare = if first.starts_with('@') {
        let Some(second) = parts.next() else {
            return Ok(None);
        };
        format!("{first}/{second}")
    } else {
        first.to_owned()
    };
    resolve(&bare, dir).map(|pkg| pkg.manifest()).transpose()
}

#[cfg(test)]
mod patch_inputs_tests {
    use super::*;

    #[test]
    fn local_bundle_reads_use_each_overlay_directory_and_keep_the_original_skip_reason() {
        let root = tempfile::tempdir().unwrap();
        let package = "boot-patch-reader-fixture";
        let dir = root.path().join("node_modules").join(package);
        fs::create_dir_all(dir.join("nested")).unwrap();
        fs::write(dir.join("package.json"),
            r#"{"name":"boot-patch-reader-fixture","dsh":{"bundle":{"patch":["a.yml","nested/b.yml"]}}}"#).unwrap();
        fs::write(dir.join("a.yml"), "- {id: first}").unwrap();
        let second = dir.join("nested/b.yml");
        fs::write(&second, "- &row {name: './[module]~.js'}\n- insert: [*row]").unwrap();
        let read = || {
            crate::desktop_profile::load_layers(
                vec![package.into()],
                root.path(),
                &Exemptions::new(),
                &Value::from("1.0.0"),
            )
        };
        let (layers, skipped) = read();
        assert!(skipped.is_empty(), "{skipped:?}");
        let patches = &layers[0].patches;
        assert_eq!(patches[0]["id"], "first");
        assert_eq!(patches[1]["name"], patches[2]["insert"][0]["name"]);
        assert!(patches[1]["name"]
            .as_str()
            .unwrap()
            .ends_with("/nested/%5Bmodule%5D%7E.js"));
        fs::write(&second, "- insert: [null]").unwrap();
        let (layers, skipped) = read();
        assert!(layers.is_empty());
        assert_eq!(
            skipped,
            [(
                package.to_owned(),
                "TypeError: Cannot read properties of null (reading 'name')".to_owned()
            )]
        );
    }
}
