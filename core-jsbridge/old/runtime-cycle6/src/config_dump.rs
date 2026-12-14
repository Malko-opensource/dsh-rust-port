use crate::{
    desktop_profile::{init_profile, load_layers, profile_bundle_names, Layer},
    dump_contracts::{
        LINK_PROJECTION_DIR, PROFILE_PATCH_FILENAME, PROFILE_ROOT_CONFIG, PROFILE_ROOT_FILENAME,
    },
    entry_yaml::{snapshot, stringify_rows},
    package_resources::official_bundles,
    plugin_cli::profile_dir,
    profile_compatibility,
    profile_preflight::{absolute, file_layer},
    profile_tree::Tree,
};
use serde_json::Value;
use std::{
    fs,
    io::{self, ErrorKind, Write},
    path::{Path, PathBuf},
};

fn describe(path: &Path, e: impl std::fmt::Display) -> String {
    format!("{}: {e}", path.display())
}

fn remove_link(path: &Path) -> io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileTypeExt;
        if fs::symlink_metadata(path)?.file_type().is_symlink_dir() {
            return fs::remove_dir(path);
        }
    }
    fs::remove_file(path)
}
pub(crate) fn remove_owned_links(dir: &Path) -> io::Result<()> {
    let owned = dir.join(LINK_PROJECTION_DIR);
    if !owned.try_exists()? {
        return Ok(());
    }
    let root = owned.join("node_modules");
    fn under(modules: &Path, root: &Path, scopes: bool) -> io::Result<()> {
        if !modules.try_exists()? {
            return Ok(());
        }
        for entry in fs::read_dir(modules)? {
            let entry = entry?;
            let path = entry.path();
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                let target = modules.join(fs::read_link(&path)?);
                let Some(parent) = target.parent() else {
                    continue;
                };
                let local = |p: &Path| match dunce::canonicalize(p) {
                    Ok(path) => Ok(Some(path)),
                    Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
                    Err(e) => Err(e),
                };
                if let (Some(parent), Some(root)) = (local(parent)?, local(root)?) {
                    if parent.starts_with(root) {
                        remove_link(&path)?;
                    }
                }
            } else if scopes
                && kind.is_dir()
                && entry.file_name().to_string_lossy().starts_with('@')
            {
                under(&path, root, false)?;
            }
        }
        Ok(())
    }
    under(&dir.join("node_modules"), &root, true)?;
    let ft = fs::symlink_metadata(&owned)?.file_type();
    if ft.is_symlink() {
        remove_link(&owned)
    } else if ft.is_dir() {
        fs::remove_dir_all(&owned)
    } else {
        fs::remove_file(&owned)
    }
}

fn replace_profile(dir: &Path, name: &str, from: &str, err: &mut impl Write) -> Result<(), String> {
    let templates = &official_bundles().profile_templates;
    let quoted = Value::from(name);
    let template = templates.get(from).ok_or_else(|| {
        let mut keys: Vec<_> = templates
            .keys()
            .map(|s| Value::from(s.as_str()).to_string())
            .collect();
        keys.sort();
        format!(
            "dsh: unknown default profile {}; expected one of {}",
            Value::from(from),
            keys.join(", ")
        )
    })?;
    if let Some(key) = templates.keys().find(|s| s.eq_ignore_ascii_case(name)) {
        return Err(format!("dsh: profile {quoted} names shipped profile {} and cannot be a custom profile target; omit --from-default-profile to use it",Value::from(key.as_str())));
    }
    let parent = dir.parent().ok_or("missing profiles directory")?;
    fs::create_dir_all(parent).map_err(|e| describe(parent, e))?;
    let stage = tempfile::Builder::new()
        .prefix(&format!(".{name}.staging-"))
        .tempdir_in(parent)
        .map_err(|e| describe(parent, e))?;
    let backup = stage.path().join("previous");
    let fresh = stage.path().join("new").join(name);
    init_profile(&fresh, name, &template.bundles)?;
    let moved = match fs::rename(dir, &backup) {
        Ok(()) => true,
        Err(e) if e.kind() == ErrorKind::NotFound => false,
        Err(e) => return Err(describe(dir, e)),
    };
    if let Err(e) = fs::rename(&fresh, dir) {
        if dir.exists() {
            return Err(format!(
                "dsh: profile {quoted} was recreated concurrently at {}",
                dir.display()
            ));
        }
        if moved && fs::rename(&backup, dir).is_err() {
            let _ = stage.keep();
            return Err(format!(
                "dsh: profile replacement failed and {} could not be restored from {}",
                dir.display(),
                backup.display()
            ));
        }
        return Err(describe(dir, e));
    }
    let path = stage.path().to_owned();
    if let Err(e) = stage.close() {
        writeln!(
            err,
            "dsh: replaced profile {quoted} but could not remove {}: {e}",
            path.display()
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn prepare(
    home: &Path,
    name: &str,
    default_only: bool,
    from: Option<&str>,
    err: &mut impl Write,
) -> Result<(PathBuf, Vec<Layer>), String> {
    let dir = profile_dir(home, name)?;
    if let Some(from) = from {
        replace_profile(&dir, name, from, err)?;
    }
    let manifest = dir.join("package.json");
    if !manifest.try_exists().map_err(|e| describe(&manifest, e))? {
        let template=official_bundles().profile_templates.get(name).ok_or_else(|| format!(
            "dsh: profile {} does not exist; create it with 'dsh plugin --profile {name} add <package>'",Value::from(name)
        ))?;
        init_profile(&dir, name, &template.bundles)?;
    }
    remove_owned_links(&dir).map_err(|e| describe(&dir, e))?;
    let names = profile_bundle_names(&manifest, Some(name))?;
    let exemptions = profile_compatibility::bundle_exemptions(&dir, &names);
    let (mut layers, skipped) = load_layers(
        names,
        &dir,
        &exemptions,
        &Value::String(profile_compatibility::runtime_version()?),
    );
    if !default_only {
        if let Some(layer) = file_layer(&dir.join(PROFILE_PATCH_FILENAME), true, "overlay")? {
            layers.push(layer);
        }
    }
    for message in crate::startup_entry_audit::skipped_messages(&skipped) {
        err.write_all(message.as_bytes()).map_err(|e| e.to_string())?;
    }
    let root = dir.join(PROFILE_ROOT_FILENAME);
    fs::write(&root, PROFILE_ROOT_CONFIG).map_err(|e| describe(&root, e))?;
    Ok((root, layers))
}

fn render(
    base: Vec<Value>,
    base_label: &str,
    layers: &[Layer],
    err: &mut impl Write,
) -> Result<String, String> {
    let mut origins = vec![(base_label, Vec::new()); base.len()];
    let mut tree = Tree::with_entries(base, None)?;
    for layer in layers {
        let before: Vec<_> = tree.rows().iter().map(snapshot).collect();
        for patch in &layer.patches {
            tree.apply(patch)?;
        }
        for warning in tree.warnings.drain(..) {
            writeln!(err, "dsh: [{}] {warning}", layer.package).map_err(|e| e.to_string())?;
        }
        for (i, row) in tree.rows().iter().enumerate() {
            if i >= before.len() {
                origins.push((&layer.package, Vec::new()));
            } else if before[i] != snapshot(row) {
                origins[i].1.push(layer.package.as_str());
            }
        }
    }
    let labels: Vec<_> = origins
        .into_iter()
        .map(|(source, by)| {
            if by.is_empty() {
                source.to_owned()
            } else {
                format!("{source}, patched by {}", by.join(", "))
            }
        })
        .collect();
    let mut parts = Vec::new();
    let mut start = 0;
    while start < labels.len() {
        let end = start
            + labels[start..]
                .iter()
                .take_while(|l| **l == labels[start])
                .count();
        parts.push(format!(
            "# == {}\n{}",
            labels[start],
            stringify_rows(&tree.rows()[start..end]).trim_end()
        ));
        start = end;
    }
    Ok(parts.join("\n") + "\n")
}

pub(crate) fn run(
    home: &Path,
    name: &str,
    default_only: bool,
    from: Option<&str>,
    paths: &[String],
    out: &mut impl Write,
    err: &mut impl Write,
) -> Result<(), String> {
    let (root, mut layers) = prepare(home, name, default_only, from, err)?;
    if !default_only {
        if let Some(layer) = file_layer(&home.join(PROFILE_PATCH_FILENAME), true, "patches")? {
            layers.push(layer);
        }
        let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
        for path in paths {
            let path = absolute(&cwd, path)?;
            layers.extend(file_layer(&path, false, "overlay")?);
        }
    }
    let text = fs::read_to_string(&root).map_err(|e| describe(&root, e))?;
    let Value::Array(base) =
        crate::profile_yaml::document(&text).map_err(|e| describe(&root, e))?
    else {
        return Err(format!(
            "dsh: config {} must be a top-level YAML array of entries",
            root.display()
        ));
    };
    let yaml = render(base, PROFILE_ROOT_FILENAME, &layers, err)?;
    out.write_all(yaml.as_bytes()).map_err(|e| e.to_string())
}

/// Compose the launch tree from the same layers `run` renders: bundles, the
/// profile patch, the home patch, then each overlay in command-line order.
pub(crate) fn compose(
    home: &Path,
    name: &str,
    from: Option<&str>,
    paths: &[String],
    err: &mut impl Write,
) -> Result<(Tree, PathBuf), String> {
    let (root, mut layers) = prepare(home, name, false, from, err)?;
    if let Some(layer) = file_layer(&home.join(PROFILE_PATCH_FILENAME), true, "patches")? {
        layers.push(layer);
    }
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    for path in paths {
        let path = absolute(&cwd, path)?;
        layers.extend(file_layer(&path, false, "overlay")?);
    }
    let text = fs::read_to_string(&root).map_err(|e| describe(&root, e))?;
    let Value::Array(base) =
        crate::profile_yaml::document(&text).map_err(|e| describe(&root, e))?
    else {
        return Err(format!(
            "dsh: config {} must be a top-level YAML array of entries",
            root.display()
        ));
    };
    let mut tree = Tree::with_entries(base, None)?;
    for layer in &layers {
        for patch in &layer.patches {
            tree.apply(patch)?;
        }
        for warning in tree.warnings.drain(..) {
            writeln!(err, "dsh: [{}] {warning}", layer.package).map_err(|e| e.to_string())?;
        }
    }
    Ok((tree, root))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn replaced_groups_keep_one_id_across_later_layer_comparisons() {
        let make = |label: &str, patches: Value| Layer {
            package: label.into(),
            patches: serde_json::from_value(patches).unwrap(),
        };
        let layers = [
            make("source", json!([{"insert":[{"id":"g","group":true}]}])),
            make(
                "replacement",
                json!([{"id":"g","config":[{"group":true,"config":[{"name":"nested"}]}]}]),
            ),
            make(
                "noop",
                json!([{"id":"g","group":true},{"id":"absent","insert":[]}]),
            ),
        ];
        let mut warnings = Vec::new();
        let result = render(vec![], "root", &layers, &mut warnings).unwrap();
        assert_eq!(
            warnings,
            b"dsh: [noop] patch insert: entry \"absent\" not found\n"
        );
        assert!(result.starts_with("# == source, patched by replacement\n"));
        let rows = crate::profile_yaml::document(&result).unwrap();
        for pointer in ["/0/config/0/id", "/0/config/0/config/0/id"] {
            let id = rows.pointer(pointer).unwrap().as_str().unwrap();
            assert_eq!(id.len(), 8);
            assert!(id
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
        }
    }
}
