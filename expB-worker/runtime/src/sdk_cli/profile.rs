//! Profile composition for `dsh --profile <name>`: the shipped bundle patches,
//! the profile and home patch layers, and each `--patch` overlay, followed by
//! `!!js` evaluation and disabled-row removal. The result is the ordered list
//! of enabled plugin rows that the native services read their configuration from.
use super::js_expr::{self, Js, Scope};
use serde_json::{Map, Value};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

/// Virtual root of packaged (embedded) package files. Paths under it name
/// package resources, never the file system.
pub(crate) const PACKAGED_ROOT: &str = "/$dsh-packaged";

#[derive(Clone, Debug)]
pub(crate) struct PluginRow {
    pub id: Option<String>,
    pub name: String,
    pub config: Value,
}

pub(crate) struct Profile {
    pub name: String,
    pub home: PathBuf,
    pub cwd: String,
    pub env: HashMap<String, String>,
    pub rows: Vec<PluginRow>,
    pub warnings: Vec<String>,
}

impl Profile {
    /// The first enabled row loading `name`.
    pub fn plugin(&self, name: &str) -> Option<&PluginRow> {
        self.rows.iter().find(|row| row.name == name)
    }
    /// Every enabled row loading `name`, in tree order.
    pub fn plugins<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a PluginRow> + 'a {
        self.rows.iter().filter(move |row| row.name == name)
    }
    pub fn has(&self, name: &str) -> bool {
        self.plugin(name).is_some()
    }
    /// A configuration field of the first row loading `name`.
    pub fn config(&self, name: &str, field: &str) -> Option<&Value> {
        self.plugin(name)
            .and_then(|row| row.config.get(field))
            .filter(|value| !value.is_null())
    }
}

fn platform() -> &'static str {
    match std::env::consts::OS {
        "windows" => "win32",
        "macos" => "darwin",
        other => other,
    }
}

/// Resolve `@scope/name/<file>` through the packaged manifest index.
fn resolve_packaged(spec: &str) -> Option<String> {
    let (package, file) = match spec.strip_prefix('@') {
        Some(rest) => {
            let mut parts = rest.splitn(3, '/');
            let scope = parts.next()?;
            let name = parts.next()?;
            (
                format!("@{scope}/{name}"),
                parts.next().unwrap_or("package.json").to_owned(),
            )
        }
        None => {
            let (name, file) = spec.split_once('/')?;
            (name.to_owned(), file.to_owned())
        }
    };
    let record = crate::package_resources::CATALOG.packages.get(&package)?;
    let dir = Path::new(&record.manifest)
        .parent()?
        .to_string_lossy()
        .into_owned();
    Some(format!("{PACKAGED_ROOT}/{dir}/{file}"))
}

fn collect(
    rows: &[Value],
    scope: &Scope<'_>,
    out: &mut Vec<PluginRow>,
    warnings: &mut Vec<String>,
) {
    for row in rows {
        let Some(map) = row.as_object() else { continue };
        let mut errors = Vec::new();
        let disabled = map
            .get("disabled")
            .map(|value| js_expr::resolve_tree(value, scope, &mut errors));
        if crate::profile_tree::truthy(disabled.as_ref()) {
            continue;
        }
        let group = crate::profile_tree::truthy(map.get("group"));
        if group {
            if let Some(children) = map.get("config").and_then(Value::as_array) {
                collect(children, scope, out, warnings);
            }
            continue;
        }
        let Some(name) = map.get("name").and_then(Value::as_str) else {
            continue;
        };
        let config = map
            .get("config")
            .map(|value| js_expr::resolve_tree(value, scope, &mut errors))
            .unwrap_or_else(|| Value::Object(Map::new()));
        for error in errors {
            warnings.push(format!("{name}: {error}"));
        }
        out.push(PluginRow {
            id: map.get("id").and_then(Value::as_str).map(str::to_owned),
            name: name.to_owned(),
            config,
        });
    }
}

/// Compose and evaluate the named profile.
pub(crate) fn load(
    name: &str,
    template: Option<&str>,
    patches: &[String],
) -> Result<Profile, String> {
    let os_home = std::env::home_dir().ok_or("cannot resolve the home directory")?;
    let configured = std::env::var_os("DSH_HOME").map(PathBuf::from);
    let home = crate::home_paths::resolve_home(&os_home, None, configured.as_deref())?;
    let mut diagnostics = Vec::new();
    let tree = crate::config_dump::compose(&home, name, template, patches, &mut diagnostics)?;
    let cwd = std::env::current_dir()
        .map_err(|e| e.to_string())?
        .to_string_lossy()
        .into_owned();
    let env: HashMap<String, String> = std::env::vars().collect();
    let home_text = home.to_string_lossy().into_owned();
    let scope = Scope {
        env: &env,
        cwd: &cwd,
        home: &home_text,
        profile: name,
        platform: platform(),
        resolve_package: &resolve_packaged,
    };
    let mut rows = Vec::new();
    let mut warnings: Vec<String> = String::from_utf8_lossy(&diagnostics)
        .lines()
        .map(str::to_owned)
        .collect();
    collect(tree.rows(), &scope, &mut rows, &mut warnings);
    Ok(Profile {
        name: name.to_owned(),
        home,
        cwd,
        env,
        rows,
        warnings,
    })
}

/// Evaluate one stand-alone expression in a profile's scope (tests and diagnostics).
#[allow(dead_code)]
pub(crate) fn evaluate(profile: &Profile, text: &str) -> Result<Js, String> {
    let home = profile.home.to_string_lossy().into_owned();
    js_expr::evaluate(
        text,
        &Scope {
            env: &profile.env,
            cwd: &profile.cwd,
            home: &home,
            profile: &profile.name,
            platform: platform(),
            resolve_package: &resolve_packaged,
        },
    )
}
