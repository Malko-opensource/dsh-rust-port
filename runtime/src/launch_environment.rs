//! Host-local launch variables. Origin remains available after a file changes
//! or a workspace switches. The desktop shell and webviews keep their own environment.
mod contract;
mod dotenv;
pub use contract::CONTEXT_KEY;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum Source {
    #[serde(rename = "process")]
    Process,
    #[serde(rename = "project-env")]
    Project,
    #[serde(rename = "user-env")]
    User,
}

pub struct Layer {
    pub source: Source,
    pub path: Option<PathBuf>,
    pub values: Vec<(String, String)>,
}

#[derive(Clone)]
struct IndexedLayer {
    path: Option<PathBuf>,
    values: HashMap<String, String>,
}

#[derive(Serialize)]
pub struct Entry<'a> {
    pub source: Source,
    pub value: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<&'a Path>,
}

fn lookup_key(name: &str, windows: bool) -> String {
    if windows {
        name.to_uppercase()
    } else {
        name.to_owned()
    }
}

#[derive(Clone)]
pub struct Snapshot {
    windows: bool,
    layers: HashMap<Source, IndexedLayer>,
}

impl Snapshot {
    pub fn from_layers(layers: impl IntoIterator<Item = Layer>, windows: bool) -> Self {
        let layers = layers
            .into_iter()
            .map(|layer| {
                let values = layer
                    .values
                    .into_iter()
                    .map(|(k, v)| (lookup_key(&k, windows), v))
                    .collect();
                (
                    layer.source,
                    IndexedLayer {
                        path: layer.path,
                        values,
                    },
                )
            })
            .collect();
        Self { windows, layers }
    }

    pub fn inherited() -> Self {
        Self::from_layers(
            [process_layer(&std::env::vars_os().collect::<Vec<_>>())],
            cfg!(windows),
        )
    }

    pub fn get(&self, name: &str) -> Option<Entry<'_>> {
        self.get_from(name, &contract::ORDER)
    }

    pub fn get_from(&self, name: &str, allowed: &[Source]) -> Option<Entry<'_>> {
        let key = lookup_key(name, self.windows);
        for source in contract::ORDER {
            if !allowed.contains(&source) {
                continue;
            }
            if let Some(layer) = self.layers.get(&source) {
                if let Some(value) = layer.values.get(&key) {
                    return Some(Entry {
                        value,
                        path: layer.path.as_deref(),
                        source,
                    });
                }
            }
        }
        None
    }

    pub fn launched_through_ssh(&self) -> bool {
        contract::SSH_MARKERS.iter().any(|key| {
            self.get_from(key, &[Source::Process])
                .is_some_and(|e| !e.value.is_empty())
        })
    }
}

fn process_layer(raw: &[(OsString, OsString)]) -> Layer {
    Layer {
        source: Source::Process,
        path: None,
        values: raw
            .iter()
            .map(|(k, v)| {
                (
                    k.to_string_lossy().into_owned(),
                    v.to_string_lossy().into_owned(),
                )
            })
            .collect(),
    }
}

pub fn launch_environment_of(snapshot: Option<&Snapshot>) -> std::borrow::Cow<'_, Snapshot> {
    use std::borrow::Cow;
    snapshot
        .map(Cow::Borrowed)
        .unwrap_or_else(|| Cow::Owned(Snapshot::inherited()))
}

pub(crate) fn node_read_error(path: &Path, e: &io::Error) -> String {
    let kind = if e.kind() == io::ErrorKind::PermissionDenied && path.is_dir() {
        io::ErrorKind::IsADirectory
    } else { e.kind() };
    match kind {
        io::ErrorKind::NotFound => format!("Error: ENOENT: no such file or directory, open '{}'", path.display()),
        io::ErrorKind::IsADirectory => {
            "Error: EISDIR: illegal operation on a directory, read".to_owned()
        }
        io::ErrorKind::NotADirectory => {
            format!("Error: ENOTDIR: not a directory, open '{}'", path.display())
        }
        io::ErrorKind::PermissionDenied => format!(
            "Error: EACCES: permission denied, open '{}'",
            path.display()
        ),
        _ => format!("Error: {e}, open '{}'", path.display()),
    }
}

fn read_warning(bin: &str, path: &Path, e: &io::Error) -> String {
    contract::read_warning(bin, &node_read_error(path, e))
}

fn read_layer(
    bin: &str,
    dir: &Path,
    home: &Path,
    source: Source,
    warn: &mut impl FnMut(&str),
) -> Result<Option<Layer>, String> {
    let path = dir.join(".env");
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(e) => {
            if e.kind() != io::ErrorKind::NotFound {
                warn(&read_warning(bin, &path, &e));
            }
            return Ok(None);
        }
    };
    let values = dotenv::parse(&String::from_utf8_lossy(&bytes));
    for (name, _) in &values {
        if !contract::is_bootstrap_only(name) {
            continue;
        }
        let route = contract::is_home_route(name);
        if dir.as_os_str() == home.as_os_str() && route {
            continue;
        }
        return Err(contract::denied(
            bin,
            &path.to_string_lossy(),
            &home.join(".env").to_string_lossy(),
            name,
            &name.to_uppercase(),
            route,
        ));
    }
    Ok(Some(Layer {
        source,
        path: Some(path),
        values,
    }))
}

pub struct HostEnvironment {
    pub snapshot: Snapshot,
    native: Vec<(OsString, OsString)>,
}

impl HostEnvironment {
    pub fn load(
        bin: &str,
        cwd: &Path,
        home: &Path,
        warn: impl FnMut(&str),
    ) -> Result<Self, String> {
        Self::from_inherited(bin, cwd, home, std::env::vars_os().collect(), warn)
    }

    pub fn from_inherited(
        bin: &str,
        cwd: &Path,
        home: &Path,
        mut inherited: Vec<(OsString, OsString)>,
        mut warn: impl FnMut(&str),
    ) -> Result<Self, String> {
        use crate::profile_preflight::absolute;
        let cwd = absolute(cwd, ".")?;
        let home = absolute(home, ".")?;
        let mut layers = vec![process_layer(&inherited)];
        let project = read_layer(bin, &cwd, &home, Source::Project, &mut warn)?;
        let user = if cwd.as_os_str() == home.as_os_str() {
            None
        } else {
            read_layer(bin, &home, &home, Source::User, &mut warn)?
        };
        let windows = cfg!(windows);
        let mut present: HashSet<_> = layers[0]
            .values
            .iter()
            .map(|(k, _)| lookup_key(k, windows))
            .collect();
        for layer in [project, user].into_iter().flatten() {
            for (name, value) in &layer.values {
                // OS environments cannot represent an empty name, embedded NULs, or '=' in a name.
                if !name.is_empty()
                    && !name.contains(['\0', '='])
                    && !value.contains('\0')
                    && present.insert(lookup_key(name, windows))
                {
                    inherited.push((name.into(), value.into()));
                }
            }
            layers.push(layer);
        }
        Ok(Self {
            snapshot: Snapshot::from_layers(layers, windows),
            native: inherited,
        })
    }

    /// The environment a child of the Host inherits, as text (the plugin
    /// root's `process.env`); entries that are not Unicode are left out.
    pub fn process_env(&self) -> std::collections::HashMap<String, String> {
        self.native
            .iter()
            .filter_map(|(name, value)| Some((name.to_str()?.to_owned(), value.to_str()?.to_owned())))
            .collect()
    }

    pub fn configure_child(&self, command: &mut Command) {
        command
            .env_clear()
            .envs(self.native.iter().map(|(k, v)| (k, v)));
    }
}
