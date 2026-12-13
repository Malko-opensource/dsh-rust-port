//! Profile composition for `dsh --profile <name>`: the shipped bundle patches,
//! the profile and home patch layers, and each `--patch` overlay. Rows keep
//! their `!!js` expressions; the loader evaluates them against each entry's
//! context (`plugin_host::loader`, `plugin_host::expr`).
use crate::plugin_host::RootFacts;
use crate::plugins::PACKAGED_ROOT;
use serde_json::Value;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

pub(crate) struct Profile {
    pub name: String,
    pub home: PathBuf,
    pub cwd: String,
    pub env: HashMap<String, String>,
    /// Composed rows with their expressions unevaluated.
    pub rows: Vec<Value>,
    /// `file:` URL of the root configuration (`ctx.baseUrl`).
    pub base_url: String,
    pub warnings: Vec<String>,
}

impl Profile {
    /// Process facts for the plugin root.
    pub fn facts(&self) -> RootFacts {
        RootFacts {
            home: self.home.clone(),
            cwd: self.cwd.clone(),
            env: self.env.clone(),
            platform: platform(),
            resolve_package: Box::new(resolve_packaged),
        }
    }
}

pub(crate) fn platform() -> &'static str {
    match std::env::consts::OS {
        "windows" => "win32",
        "macos" => "darwin",
        other => other,
    }
}

/// Resolve `@scope/name/<file>` through the packaged manifest index.
pub(crate) fn resolve_packaged(spec: &str) -> Option<String> {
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

pub(crate) fn file_url(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    let mut out = String::from("file://");
    if !text.starts_with('/') {
        out.push('/');
    }
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' | b':' => {
                out.push(byte as char)
            }
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// Compose the named profile.
pub(crate) fn load(
    name: &str,
    template: Option<&str>,
    patches: &[String],
) -> Result<Profile, String> {
    let os_home = std::env::home_dir().ok_or("cannot resolve the home directory")?;
    let configured = std::env::var_os("DSH_HOME").map(PathBuf::from);
    let home = crate::home_paths::resolve_home(&os_home, None, configured.as_deref())?;
    let mut diagnostics = Vec::new();
    let (tree, root) =
        crate::config_dump::compose(&home, name, template, patches, &mut diagnostics)?;
    let cwd = std::env::current_dir()
        .map_err(|e| e.to_string())?
        .to_string_lossy()
        .into_owned();
    let warnings = String::from_utf8_lossy(&diagnostics)
        .lines()
        .map(str::to_owned)
        .collect();
    Ok(Profile {
        name: name.to_owned(),
        home,
        cwd,
        env: std::env::vars().collect(),
        rows: tree.rows().to_vec(),
        base_url: file_url(&root),
        warnings,
    })
}
