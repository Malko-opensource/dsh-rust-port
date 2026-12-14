//! Port of `src/host/shared-tools.ts`: the tools a share tier admits and the paths each call names.

use serde_json::{Map, Value};

use crate::experimental::liveshare_protocol::js_json::{deep_clone_map, dispose, JsJson};

/// The PTC transport tool.
pub const RUN_CODE_NAME: &str = "run_code";

/// Tier a shared tool belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SharedToolTier {
    View,
    Write,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CallShape {
    FilePath,
    SearchPath,
    PresentedFiles,
    NoFile,
}

/// One shared tool's profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SharedToolProfile {
    pub name: &'static str,
    pub tier: SharedToolTier,
    pub no_file_effect: bool,
    pub defaults_to_workspace: bool,
    shape: CallShape,
}

const fn profile(
    name: &'static str,
    tier: SharedToolTier,
    no_file_effect: bool,
    defaults_to_workspace: bool,
    shape: CallShape,
) -> SharedToolProfile {
    SharedToolProfile {
        name,
        tier,
        no_file_effect,
        defaults_to_workspace,
        shape,
    }
}

use CallShape::*;
use SharedToolTier::{View, Write};

/// Every shared tool, in the original's order.
pub const SHARED_TOOL_PROFILES: [SharedToolProfile; 12] = [
    profile("read", View, false, false, FilePath),
    profile("read_image", View, false, false, FilePath),
    profile("glob", View, false, true, SearchPath),
    profile("grep", View, false, true, SearchPath),
    profile("present", View, false, false, PresentedFiles),
    profile("todo_write", View, true, false, NoFile),
    profile("skill", View, true, false, NoFile),
    profile("web_search", View, true, false, NoFile),
    profile("web_fetch", View, true, false, NoFile),
    profile(RUN_CODE_NAME, View, true, false, NoFile),
    profile("edit", Write, false, false, FilePath),
    profile("write", Write, false, false, FilePath),
];

/// One parsed call: the paths it names and the original arguments it rewrites.
#[derive(Clone, Debug, PartialEq)]
pub struct SharedToolCall {
    pub paths: Vec<String>,
    shape: CallShape,
    /// The arguments as held JSON (a JSON object).
    args: JsJson,
}

impl SharedToolCall {
    /// The arguments with each named path replaced by its canonical form, in the original key
    /// order, as held JSON ([`JsJson::into_plain`] gives the host's form back).
    pub fn rewrite(&self, canonical: &[String]) -> JsJson {
        let mut out = self.args.clone();
        let Value::Object(args) = out.held_mut() else {
            return out;
        };
        let at = |i: usize| {
            canonical.get(i).map_or(Value::Null, |path| {
                JsJson::from_plain(Value::String(path.clone())).into_held()
            })
        };
        match self.shape {
            // Each replaced value is dropped without recursion: a file entry's other fields can
            // be any depth.
            FilePath => {
                if let Some(old) = args.insert("file_path".into(), at(0)) {
                    dispose(old);
                }
            }
            SearchPath => {
                if let Some(old) = args.insert("path".into(), at(0)) {
                    dispose(old);
                }
            }
            PresentedFiles => {
                let files = args
                    .get("files")
                    .and_then(Value::as_array)
                    .map(|files| {
                        files
                            .iter()
                            .enumerate()
                            .map(|(index, file)| {
                                let mut file =
                                    file.as_object().map(deep_clone_map).unwrap_or_default();
                                if let Some(old) = file.insert("path".into(), at(index)) {
                                    dispose(old);
                                }
                                Value::Object(file)
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                if let Some(old) = args.insert("files".into(), Value::Array(files)) {
                    dispose(old);
                }
            }
            NoFile => {}
        }
        out
    }
}

impl SharedToolProfile {
    /// Parse one call's arguments, or `None` when its paths cannot be established.
    pub fn call(&self, args: &Map<String, Value>) -> Option<SharedToolCall> {
        let paths = match self.shape {
            FilePath => vec![non_empty(args.get("file_path"))?],
            SearchPath => match args.get("path") {
                None => vec![],
                path => vec![non_empty(path)?],
            },
            PresentedFiles => {
                let mut paths = Vec::new();
                for file in args.get("files")?.as_array()? {
                    paths.push(non_empty(file.as_object()?.get("path"))?);
                }
                paths
            }
            NoFile => vec![],
        };
        Some(SharedToolCall {
            paths,
            shape: self.shape,
            args: JsJson::from_plain(Value::Object(deep_clone_map(args))),
        })
    }
}

fn non_empty(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

/// Arguments of one shared `edit` call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SharedEditArguments {
    pub file_path: String,
    pub old_string: String,
    pub new_string: String,
    pub replace_all: bool,
}

/// Read one `edit` call's arguments, or `None` when the edit names nothing to change.
pub fn shared_edit_arguments(args: &Value) -> Option<SharedEditArguments> {
    let empty = Map::new();
    let input = args.as_object().unwrap_or(&empty);
    let file_path = non_empty(input.get("file_path"))?;
    let old_string = non_empty(input.get("old_string"))?;
    let new_string = input.get("new_string")?.as_str()?.to_owned();
    if old_string == new_string {
        return None;
    }
    Some(SharedEditArguments {
        file_path,
        old_string,
        new_string,
        replace_all: input.get("replace_all") == Some(&Value::Bool(true)),
    })
}

/// The profile named `name`.
pub fn shared_tool_profile(name: &str) -> Option<&'static SharedToolProfile> {
    SHARED_TOOL_PROFILES.iter().find(|p| p.name == name)
}

/// Tool names a tier admits, in profile order.
pub fn shared_tool_names(tier: SharedToolTier) -> Vec<&'static str> {
    SHARED_TOOL_PROFILES
        .iter()
        .filter(|p| p.tier == View || tier == Write)
        .map(|p| p.name)
        .collect()
}

/// Paths one shared tool call names: `paths` is `None` when they cannot be established.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SharedToolPaths {
    pub paths: Option<Vec<String>>,
    pub no_file_effect: bool,
}

/// Describe one call's filesystem effect.
pub fn describe_shared_tool(name: &str, args: &Value) -> SharedToolPaths {
    let unknown = SharedToolPaths {
        paths: None,
        no_file_effect: false,
    };
    let Some(profile) = shared_tool_profile(name) else {
        return unknown;
    };
    if profile.no_file_effect {
        return SharedToolPaths {
            paths: Some(vec![]),
            no_file_effect: true,
        };
    }
    match args.as_object().and_then(|args| profile.call(args)) {
        Some(call) => SharedToolPaths {
            paths: Some(call.paths),
            no_file_effect: false,
        },
        None => unknown,
    }
}

/// A search with no path of its own searches the workspace.
pub fn with_default_search_root(
    described: SharedToolPaths,
    name: &str,
    workspace: &str,
) -> SharedToolPaths {
    let defaults = shared_tool_profile(name).is_some_and(|p| p.defaults_to_workspace);
    match &described.paths {
        Some(paths) if defaults && paths.is_empty() => SharedToolPaths {
            paths: Some(vec![workspace.to_owned()]),
            no_file_effect: false,
        },
        _ => described,
    }
}
