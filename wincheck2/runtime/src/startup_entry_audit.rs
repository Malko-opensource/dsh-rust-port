//! Admission of real options from the native desktop profile's root and built-in groups.
use crate::desktop_backend::error::{
    capture_startup_composition, BackendFailure, EntryObservation, ErrorObservation, FiberState,
    StartupEntry, StartupOutcome,
};
use crate::profile_condition::Frame;
use crate::profile_tree::Tree;
use crate::profile_yaml::{LocatedDocument, PathPart, SourcePosition};
use crate::wire::{WireMap, WireText};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::{fs, path::Path};

enum Predicate {
    Text,
    Bool,
    Disabled,
    List,
    Inject,
    Mapping,
}
enum Rule {
    Field {
        key: &'static str,
        expected: &'static str,
        predicate: Predicate,
        required: bool,
        group_only: bool,
    },
    InjectElements,
    IsolateValues,
}
mod source {
    use super::{Predicate, Rule};
    include!("startup_entry_contract.rs");
}

pub(crate) use source::INSERT_ID_DIGITS;

struct RootIssue {
    message: String,
    position: SourcePosition,
}

impl RootIssue {
    fn as_diagnostic(&self, filename: &WireText) -> BackendFailure {
        BackendFailure::object(vec![
            (
                "message",
                BackendFailure::string(WireText::from(self.message.as_str())),
            ),
            (
                "location",
                BackendFailure::object(vec![
                    ("filename", BackendFailure::string(filename.clone())),
                    ("line", BackendFailure::number(self.position.line as f64)),
                    (
                        "column",
                        BackendFailure::number(self.position.column as f64),
                    ),
                ]),
            ),
        ])
    }
}

fn root_failure(
    path: &Path,
    actual_path: &WireText,
    stage: &str,
    issues: &[RootIssue],
    cause: Option<BackendFailure>,
) -> BackendFailure {
    let mut message = format!("failed to {stage} config file {}", path.display());
    for issue in issues {
        use std::fmt::Write;
        let _ = write!(
            message,
            "\n  - {} (at {}:{}:{})",
            issue.message,
            path.display(),
            issue.position.line,
            issue.position.column
        );
    }
    let filename = WireText::from(path.to_string_lossy().as_ref());
    let config_error = BackendFailure::observed(ErrorObservation {
        class: source::ROOT_CONFIG_ERROR.into(),
        name: WireText::from(source::ROOT_CONFIG_ERROR),
        message: WireText::from(message.as_str()),
        stack: None,
        cause: cause.clone(),
        properties: vec![
            (
                WireText::from("stage"),
                BackendFailure::string(WireText::from(stage)),
            ),
            (
                WireText::from("issues"),
                BackendFailure::array(
                    issues
                        .iter()
                        .map(|issue| issue.as_diagnostic(&filename))
                        .collect(),
                ),
            ),
        ],
    });
    let mut detail = format!("{}: {message}", source::ROOT_CONFIG_ERROR);
    if let Some(cause) = cause {
        detail.push('\n');
        detail.push_str(&cause.message_string());
    }
    root_activation_failure(path, actual_path, config_error, &WireText::from(detail.as_str()))
}

fn root_missing(path: &Path, actual_path: &WireText) -> BackendFailure {
    let message = format!("{}{}", source::ROOT_MISSING, path.display());
    let detail = WireText::from(format!("Error: {message}").as_str());
    root_activation_failure(path, actual_path, BackendFailure::error(message), &detail)
}

fn root_loader_base(path: &Path) -> Option<WireText> {
    let directory = path.parent()?;
    let mut base = crate::profile_preflight::patch_inputs::node_file_url(directory).ok()?;
    // win32.dirname retains the separator at a UNC share root.
    #[cfg(windows)]
    if directory.parent().is_none() && !base.ends_with('/') {
        base.push('/');
    }
    base.push_str(source::ROOT_BASE_SUFFIX);
    Some(WireText::from(base.as_str()))
}

fn root_activation_failure(
    path: &Path,
    actual_path: &WireText,
    error: BackendFailure,
    detail: &WireText,
) -> BackendFailure {
    let prefix = format!(
        "{}: startup failed: 1 required plugin did not activate\n\nFailed plugins (1):\n  {} (required)\n    Package: {}",
        source::SKIPPED[0], source::ROOT_ID, source::ROOT_MODULE
    );
    let mut message = WireText::from(prefix.as_str());
    for line in detail.0.split(|unit| *unit == 10) {
        message.0.extend("\n    ".encode_utf16());
        message.0.extend_from_slice(line);
    }
    // Include has a fiber but has not created any child entries when its first read fails.
    // Its parent is the root Loader tree. Builtin cordis: specifiers have no package owner.
    let composition = root_loader_base(path).map(|base| {
        let root = EntryObservation {
            id: source::ROOT_ID.into(),
            module: source::ROOT_MODULE.into(),
            source: Some(base),
            version: None,
            disabled: Some(false),
            fiber_state: FiberState::from_code(usize::from(source::ROOT_FAILED_STATE)),
            injections: vec![],
        };
        capture_startup_composition(&[root], &[])
    });
    BackendFailure::startup(
        message,
        vec![StartupEntry {
            id: source::ROOT_ID.into(),
            module: source::ROOT_MODULE.into(),
            required: true,
            fiber_state: Some(source::ROOT_FAILED_STATE),
            outcome: StartupOutcome::Failed { error, phase: None },
        }],
        Some(actual_path.clone()),
        composition,
    )
}

fn invalid_root_entries(
    rows: &[Value],
    document: &LocatedDocument,
    text: &str,
    path: &mut Vec<PathPart>,
    issues: &mut Vec<RootIssue>,
) {
    for (index, row) in rows.iter().enumerate() {
        path.push(PathPart::Index(index));
        if !row.is_object() {
            let position = document
                .position(text, path)
                .unwrap_or(SourcePosition { line: 1, column: 1 });
            issues.push(RootIssue {
                message: source::ROOT_ENTRY_OBJECT.into(),
                position,
            });
        } else if crate::profile_tree::truthy(row.get("group")) {
            if let Some(children) = row["config"].as_array() {
                path.push(PathPart::Key("config".into()));
                invalid_root_entries(children, document, text, path, issues);
                path.pop();
            }
        }
        path.pop();
    }
}

pub(crate) fn mount_root(
    tree: &mut Tree,
    path: &Path,
    actual_path: &WireText,
) -> Result<(), BackendFailure> {
    // The Include opens fileURLToPath(includeConfig.path). URL conversion replaces an
    // unpaired surrogate on Windows, while boot retains the original configurationPath.
    #[cfg(windows)]
    let filesystem_name = path.to_string_lossy();
    #[cfg(windows)]
    let path = Path::new(filesystem_name.as_ref());
    let failure =
        |stage, issues: &[RootIssue], cause| root_failure(path, actual_path, stage, issues, cause);
    let raw = fs::read(path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            root_missing(path, actual_path)
        } else {
            failure("read", &[], Some(BackendFailure::from_native(&error)))
        }
    })?;
    let text = String::from_utf8_lossy(&raw);
    let mut document = crate::profile_yaml::located_document(&text).map_err(|error| {
        if let Some(position) = error.position {
            failure(
                "parse",
                &[RootIssue {
                    message: error.message,
                    position,
                }],
                None,
            )
        } else {
            failure("parse", &[], Some(BackendFailure::error(error.message)))
        }
    })?;
    let Some(rows) = document.value.as_array() else {
        return Err(match document.position(&text, &[]) {
            Some(position) => failure(
                "validate",
                &[RootIssue {
                    message: source::ROOT_TOP_LEVEL.into(),
                    position,
                }],
                None,
            ),
            None => failure(
                "validate",
                &[],
                Some(BackendFailure::observed(ErrorObservation {
                    class: "TypeError".into(),
                    name: WireText::from("TypeError"),
                    message: WireText::from(source::ROOT_TOP_LEVEL),
                    stack: None,
                    cause: None,
                    properties: vec![],
                })),
            ),
        });
    };
    let mut issues = Vec::new();
    invalid_root_entries(rows, &document, &text, &mut Vec::new(), &mut issues);
    if !issues.is_empty() {
        return Err(failure("validate", &issues, None));
    }
    let rows = std::mem::take(
        document
            .value
            .as_array_mut()
            .expect("validated Include root"),
    );
    tree.mount_root(rows)
        .map_err(|error| failure("validate", &[], Some(BackendFailure::error(error))))
}

/// Preserve the profile's declaration order and the original stderr write boundaries.
pub(crate) fn skipped_messages(skipped: &[(String, String)]) -> impl Iterator<Item = String> + '_ {
    let [bin, prefix, between, end] = source::SKIPPED;
    skipped.iter().map(move |(name, reason)| {
        let quoted = Value::String(name.clone());
        format!("{bin}{prefix}{quoted}{between}{reason}{end}")
    })
}

struct Issue {
    message: String,
    path: Vec<Value>,
}
fn expression(v: &Value) -> bool {
    v.get("__jsExpr").and_then(Value::as_str).is_some()
}
fn plain(v: &Value) -> bool {
    v.is_object() && !expression(v)
}

fn entries(v: &Value) -> Vec<(&str, &Value)> {
    let Some(map) = v.as_object() else {
        return Vec::new();
    };
    let mut keys = WireMap::default();
    for (k, v) in map {
        keys.insert(WireText::from(k.as_str()), (k.as_str(), v));
    }
    keys.entries().into_iter().map(|(_, kv)| *kv).collect()
}

fn issues(row: &Value) -> Vec<Issue> {
    if !plain(row) {
        return vec![Issue {
            message: "entry must be an object".into(),
            path: vec![],
        }];
    }
    let mut out = Vec::new();
    for rule in source::RULES {
        match rule {
            Rule::Field {
                key,
                expected,
                predicate,
                required,
                group_only,
            } => {
                if *group_only && row.get("group") != Some(&Value::Bool(true)) {
                    continue;
                }
                let value = &row[*key];
                let message = if value.is_null() {
                    if !required {
                        continue;
                    }
                    format!("{key} is required")
                } else {
                    let valid = match predicate {
                        Predicate::Text => value.is_string(),
                        Predicate::Bool => value.is_boolean(),
                        Predicate::Disabled => value.is_boolean() || expression(value),
                        Predicate::List => value.is_array(),
                        Predicate::Inject => value.is_array() || plain(value),
                        Predicate::Mapping => plain(value),
                    };
                    if valid {
                        continue;
                    }
                    format!("{key} must be {expected}")
                };
                out.push(Issue {
                    message,
                    path: vec![Value::from(*key)],
                });
            }
            Rule::InjectElements => {
                if let Some(values) = row["inject"].as_array() {
                    for (i, v) in values.iter().enumerate() {
                        if !v.is_string() {
                            out.push(Issue {
                                message: format!("inject.{i} must be a string"),
                                path: vec![Value::from("inject"), Value::from(i)],
                            });
                        }
                    }
                }
            }
            Rule::IsolateValues => {
                if plain(&row["isolate"]) {
                    for (k, v) in entries(&row["isolate"]) {
                        if !v.is_string() && v != true {
                            out.push(Issue {
                                message: format!("isolate.{k} must be true or a string"),
                                path: vec![Value::from("isolate"), Value::from(k)],
                            });
                        }
                    }
                }
            }
        }
    }
    out
}

pub(crate) fn json_text(v: &Value) -> String {
    match v {
        Value::Number(n) => crate::scalar_ops::number_text(n.as_f64().unwrap_or(f64::NAN)),
        Value::Object(_) => format!(
            "{{{}}}",
            entries(v)
                .into_iter()
                .map(|(k, v)| format!("{}:{}", Value::from(k), json_text(v)))
                .collect::<Vec<_>>()
                .join(",")
        ),
        Value::Array(v) => format!(
            "[{}]",
            v.iter().map(json_text).collect::<Vec<_>>().join(",")
        ),
        _ => v.to_string(),
    }
}

struct Rejected {
    options: Value,
    id: String,
    module: String,
    issues: Vec<Issue>,
}
impl Rejected {
    fn message(&self) -> String {
        let mut s = String::from("invalid entry options:");
        for issue in &self.issues {
            s.push_str("\n  - ");
            s.push_str(&issue.message);
            if !issue.path.is_empty() {
                s.push_str(" (at ");
                s.push_str(
                    &issue
                        .path
                        .iter()
                        .map(|v| {
                            v.as_str()
                                .map(str::to_owned)
                                .unwrap_or_else(|| v.to_string())
                        })
                        .collect::<Vec<_>>()
                        .join("."),
                );
                s.push(')');
            }
        }
        s
    }
    fn required(&self) -> bool {
        source::REQUIRED.contains(&self.id.as_str())
    }
    fn entry(&self) -> StartupEntry {
        let issues = self
            .issues
            .iter()
            .map(|i| {
                BackendFailure::object(vec![
                    (
                        "message",
                        BackendFailure::string(WireText::from(i.message.as_str())),
                    ),
                    (
                        "path",
                        BackendFailure::array(
                            i.path
                                .iter()
                                .map(|v| {
                                    v.as_str()
                                        .map(|s| BackendFailure::string(WireText::from(s)))
                                        .unwrap_or_else(|| {
                                            BackendFailure::number(
                                                v.as_f64().expect("issue array index"),
                                            )
                                        })
                                })
                                .collect(),
                        ),
                    ),
                ])
            })
            .collect();
        let error = BackendFailure::observed(ErrorObservation {
            class: "EntryValidationError".into(),
            name: WireText::from("EntryValidationError"),
            message: WireText::from(self.message().as_str()),
            stack: None,
            cause: None,
            properties: vec![(WireText::from("issues"), BackendFailure::array(issues))],
        });
        StartupEntry {
            id: WireText::from(self.id.as_str()),
            module: WireText::from(self.module.as_str()),
            required: self.required(),
            fiber_state: None,
            outcome: StartupOutcome::Failed {
                phase: Some(WireText::from("invalid entry options")),
                error,
            },
        }
    }
    fn detail(&self) -> String {
        format!(
            "invalid entry options: EntryValidationError: {}",
            self.message()
        )
    }
}

fn collect(
    rows: &[Value],
    parent: &Frame<'_>,
    path: &mut Vec<usize>,
    remove: &mut HashSet<Vec<usize>>,
    failures: &mut Vec<Rejected>,
) {
    // EntryGroup creates only the final options for each id. Its audit still inspects all options.
    let mut last = HashMap::new();
    for (i, row) in rows.iter().enumerate() {
        if let Some(id) = row.get("id").filter(|v| !v.is_null()) {
            let key = property_key(id);
            if let Some(prev) = last.insert(key, i) {
                path.push(prev);
                remove.insert(path.clone());
                path.pop();
            }
        }
        let issues = issues(row);
        if !issues.is_empty() {
            failures.push(Rejected {
                options: row.clone(),
                id: row
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or("(no id)")
                    .to_owned(),
                module: row
                    .get("name")
                    .map(|n| {
                        n.as_str()
                            .map(str::to_owned)
                            .unwrap_or_else(|| json_text(n))
                    })
                    .unwrap_or_else(|| "undefined".into()),
                issues,
            });
            path.push(i);
            remove.insert(path.clone());
            path.pop();
        }
    }
    for (i, row) in rows.iter().enumerate() {
        path.push(i);
        let builtin = matches!(
            row.get("name").and_then(Value::as_str),
            Some("cordis:group" | "@deepseek-ai/cordis-plugin-group")
        );
        let no_requirements = match row.get("inject") {
            None | Some(Value::Null) => true,
            Some(Value::Array(v)) => v.is_empty(),
            Some(Value::Object(m)) => m.is_empty(),
            _ => false,
        };
        if !remove.contains(path) && builtin && no_requirements {
            let frame = parent.child(row);
            if frame.disabled() == Some(false) {
                if let Some(children) = row["config"].as_array() {
                    collect(children, &frame, path, remove, failures);
                }
            }
        }
        path.pop();
    }
}
fn property_key(id: &Value) -> String {
    match id {
        Value::String(s) => s.clone(),
        Value::Object(_) => "[object Object]".into(),
        Value::Array(values) => values
            .iter()
            .map(|v| {
                if v.is_null() {
                    String::new()
                } else {
                    property_key(v)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        other => json_text(other),
    }
}

fn collect_rejected(tree: &mut Tree) -> Vec<Rejected> {
    let mut failures = Vec::new();
    let mut remove = HashSet::new();
    collect(
        tree.rows(),
        &Frame::desktop(),
        &mut Vec::new(),
        &mut remove,
        &mut failures,
    );
    tree.remove_rejected(&remove);
    failures
}

fn observed_rejection(failure: &Rejected) -> crate::profile_recomposition::Inactive {
    crate::profile_recomposition::Inactive {
        id: failure.id.clone(),
        entry: None,
        fiber: None,
        options: failure.options.clone(),
        diagnostic: format!("{} ({}): {}", failure.id, failure.module, failure.detail()),
        pending: false,
    }
}

pub(crate) fn rejected_reload_options(tree: &mut Tree) -> Vec<crate::profile_recomposition::Inactive> {
    collect_rejected(tree).iter().map(observed_rejection).collect()
}

pub(crate) fn audit(tree: &mut Tree, path: WireText) -> Result<Option<String>, BackendFailure> {
    let failures = collect_rejected(tree);
    tree.editor_root.observe(failures.iter().map(observed_rejection));
    if failures.is_empty() {
        return Ok(None);
    }
    let required = failures.iter().filter(|f| f.required()).count();
    if required == 0 {
        let noun = if failures.len() == 1 {
            "entry"
        } else {
            "entries"
        };
        return Ok(Some(format!(
            "dsh: warning: {} {noun} did not activate\n{}",
            failures.len(),
            failures
                .iter()
                .map(|f| format!("{} ({}): {}", f.id, f.module, f.detail()))
                .collect::<Vec<_>>()
                .join("\n")
        )));
    }
    let noun = if required == 1 { "plugin" } else { "plugins" };
    let mut lines = vec![
        format!("dsh: startup failed: {required} required {noun} did not activate"),
        String::new(),
        format!("Failed plugins ({}):", failures.len()),
    ];
    for f in &failures {
        lines.push(format!(
            "  {}{}",
            f.id,
            if f.required() { " (required)" } else { "" }
        ));
        lines.push(format!("    Package: {}", f.module));
        lines.extend(f.detail().lines().map(|line| format!("    {line}")));
    }
    Err(BackendFailure::startup(
        WireText::from(lines.join("\n").as_str()),
        failures.iter().map(Rejected::entry).collect(),
        Some(path),
        None,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[cfg(windows)]
    #[test]
    fn loader_base_compares_drive_and_share_roots_without_opening_them() {
        use std::os::windows::ffi::OsStringExt;
        use std::process::Command;

        let mut files: Vec<_> = [
            r"C:\cordis.yml",
            r"c:\한[~] #\cordis.yml",
            r"\\localhost\share\cordis.yml",
            r"\\EXAMPLE\s h\cordis.yml",
        ].into_iter().map(WireText::from).collect();
        let mut isolated = WireText::from(r"c:\profile");
        isolated.0.push(0xd800);
        isolated.0.extend(r"\cordis.yml".encode_utf16());
        files.push(isolated);
        let script = "const {dirname}=require('node:path'),{pathToFileURL}=require('node:url'); \
            const files=JSON.parse(process.argv[1]); \
            process.stdout.write(JSON.stringify(files.map(x=>pathToFileURL(dirname(x)).href+'/')));";
        let output = Command::new("node").arg("-e").arg(script)
            .arg(serde_json::to_string(&files).unwrap()).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let expected: Vec<WireText> = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(files.len(), expected.len());
        for (file, href) in files.into_iter().zip(expected) {
            let path = std::ffi::OsString::from_wide(&file.0);
            assert_eq!(root_loader_base(Path::new(&path)), Some(href));
        }
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "Windows root Include and Node file URL comparison")]
    fn root_failure_compares_runtime_observation_to_boot_before_teardown() {
        let folder = tempfile::tempdir().unwrap();
        let dir = folder.path().join("root [한]~ #");
        fs::create_dir(&dir).unwrap();
        let inputs: Vec<(String, Option<String>, Option<String>)> = serde_json::from_str(
            include_str!("../../tools/root-include-failure-cases.json")
        ).unwrap();
        let mut paths = vec![];
        for (name, content, _) in inputs {
            let path = dir.join(format!("{name}.yml"));
            if let Some(content) = content {
                fs::write(&path, content).unwrap();
            }
            paths.push(path);
        }
        let script = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../tools/reference-root-include-failure.mjs");
        let output = std::process::Command::new("node").arg(script).args(&paths).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let expected: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(expected.len(), paths.len());
        for (path, result) in paths.iter().zip(expected) {
            let filename = WireText(crate::workspaces::path_units(path).unwrap());
            let patch = json!({"insert": [{"name": "unmounted", "config": {"private": "secret"}}]});
            let mut tree = Tree::compose([patch.as_object().unwrap()].into_iter()).unwrap();
            let error = mount_root(&mut tree, path, &filename).unwrap_err();
            let report = String::from_utf16_lossy(&error.format_fatal_diagnostic().0);
            let position = report.find("--- startup composition ---").expect("pre-disposal snapshot");
            assert_eq!(&report[position..], result["section"].as_str().unwrap());
            let summary = error.message_string();
            assert!(summary.contains("include (required)"), "{summary}");
            if result["stage"] == "parse" {
                assert!(summary.contains("ConfigFileError: failed to parse config file"), "{summary}");
            } else {
                let message = result["message"].as_str().unwrap().replace('\n', "\n    ");
                let name = result["error"].as_str().unwrap();
                assert!(summary.contains(&format!("{name}: {message}")), "{summary}");
            }
        }
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "Windows Include location comparison")]
    fn root_include_reports_pinned_yaml_shape_locations() {
        #[derive(serde::Deserialize)]
        struct Case {
            yaml: String,
            issues: Vec<(usize, usize)>,
        }
        let cases: Vec<Case> =
            serde_json::from_str(include_str!("../../tools/root-include-location-cases.json"))
                .unwrap();
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("cordis.yml");
        let wire_path = WireText(crate::workspaces::path_units(&path).unwrap());
        for case in cases {
            fs::write(&path, case.yaml).unwrap();
            let mut tree = Tree::compose(std::iter::empty()).unwrap();
            let failure = mount_root(&mut tree, &path, &wire_path).unwrap_err();
            let message = failure.message_string();
            let measured = message.matches(" (at ").count();
            assert_eq!(measured, case.issues.len(), "{message}");
            if case.issues.is_empty() {
                assert!(message.contains(source::ROOT_TOP_LEVEL), "{message}");
            }
            for (line, column) in case.issues {
                assert!(
                    message.contains(&format!("(at {}:{line}:{column})", path.display())),
                    "{message}"
                );
            }
        }
    }

    // Pure validation: runs on every OS (needs node and the typescript package).
    #[test]
    fn compare_loader_validation_with_the_pinned_typescript() {
        let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../tools/reference-startup-entry-audit.mjs");
        let output = std::process::Command::new("node")
            .arg(script)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(rows.len(), 12);
        for row in rows {
            let actual = issues(&row["input"]);
            let rendered = actual
                .iter()
                .map(|v| json!({"message":v.message,"path":v.path}))
                .collect::<Vec<_>>();
            assert_eq!(json!(rendered), row["issues"]);
            let rejection = Rejected {
                options: row["input"].clone(),
                id: String::new(),
                module: String::new(),
                issues: actual,
            };
            let message = (!rejection.issues.is_empty()).then(|| rejection.message());
            assert_eq!(json!(message), row["message"]);
        }
    }

    #[test]
    fn rejected_optional_replacement_is_unavailable_to_native_readers() {
        let mut tree = Tree::with_entries(
            vec![
                json!({"id":"a","name":"test","config":{"old":true}}),
                json!({"id":"a","name":"test","inject":["valid",0],"isolate":{"12":false,"2":4}}),
                json!({"id":"ok","name":"keep","config":{"present":true}}),
            ],
            None,
        )
        .unwrap();
        let w = audit(&mut tree, WireText::from("config.yml"))
            .unwrap()
            .unwrap();
        assert!(w.starts_with("dsh: warning: 1 entry did not activate\na (test): invalid entry options: EntryValidationError: invalid entry options:"));
        assert!(w.find("inject.1").unwrap() < w.find("isolate.2").unwrap());
        assert!(w.find("isolate.2").unwrap() < w.find("isolate.12").unwrap());
        assert!(tree.service_config("test").unwrap().is_none());
        assert!(tree.service_config("keep").unwrap().is_some());
    }

    #[test]
    fn nested_builtin_failure_joins_optional_rejections_in_typed_host_startup_error() {
        let mut tree=Tree::with_entries(vec![
            json!({"id":"bad","name":false}),
            json!({"id":"builtins","name":"cordis:group","group":true,"config":[{"id":"modules","name":"render","disabled":"no"}]}),
        ],None).unwrap();
        let failure = audit(&mut tree, WireText::from("C:\\profile\\cordis.yml")).unwrap_err();
        let summary = failure.to_string();
        assert!(summary.starts_with("dsh: startup failed: 1 required plugin did not activate"));
        assert!(summary.contains("Failed plugins (2):\n  bad\n    Package: false"));
        assert!(summary.contains("  modules (required)\n    Package: render"));
        let text = BackendFailure::host_fatal(failure)
            .host_diagnostic()
            .unwrap();
        let diagnostic = String::from_utf16_lossy(&text.0);
        assert!(diagnostic.contains("cordis.yml"));
        assert!(!diagnostic.contains("disabled\":\"no"));
    }

    #[test]
    fn custom_group_children_unobserved_and_valid_disabled_required_not_failures() {
        let mut tree=Tree::with_entries(vec![
            json!({"id":"modules","name":"render","disabled":true}),
            json!({"id":"custom","name":"external","group":true,"config":[{"id":"acp","name":false}]}),
        ],None).unwrap();
        assert!(audit(&mut tree, WireText::from("config.yml"))
            .unwrap()
            .is_none());
        assert_eq!(tree.rows().len(), 2);
    }
}
