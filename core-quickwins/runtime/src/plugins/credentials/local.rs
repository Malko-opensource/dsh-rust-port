//! `credentials-local` (packages/credentials/credentials-local): the
//! file-backed provider over `$DSH_HOME/.credentials.yaml`, layered over the
//! environment in this order:
//!
//! ```text
//! $DSH_HOME/.credentials.yaml   (provider-managed, written by set/unset)
//! > inherited process environment
//! > <invocation cwd>/.env
//! > $DSH_HOME/.env
//! ```
//!
//! Every write re-reads the document under the cross-process writer lock
//! before patching only its own key, so comments and untouched entries
//! survive; external edits hot-publish through the seam's events.
//!
//! Known differences: the watcher polls the document (no native file
//! events); YAML parse failures name the port parser's position but not the
//! `yaml` package's error codes.
use super::{
    credential_ref, inherited_value, launch_environment_of, notify_record_updated, notify_updated,
    parse_credential_key, CredentialInfo, CredentialProvider, CredentialRecord, CredentialRecordEntry,
    CredentialRecordInfo, Credentials, Mutate, ResolvedCredential,
};
use crate::atomic_write::{with_file_lock, write_file_atomic, LockOptions};
use crate::launch_environment::Source;
use crate::plugin_host::{BoxFuture, Context, Plugin, ServiceBridge};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, SystemTime};

/// Basename of the credentials document inside the harness home.
pub const CREDENTIALS_FILENAME: &str = ".credentials.yaml";
/// The document layout this build reads and writes.
pub const DOCUMENT_VERSION: i64 = 1;
/// How long a writer waits for the cross-process document lock.
const DOCUMENT_LOCK_WAIT_MS: u64 = 30_000;
const GROUP_OTHER_BITS: u32 = 0o077;

/// Fully resolved provider parameters.
#[derive(Clone, Debug, PartialEq)]
pub struct Spec {
    pub filename: PathBuf,
    pub watch: bool,
    pub debounce_ms: f64,
}

fn absolute(cwd: &Path, path: &Path) -> PathBuf {
    crate::profile_preflight::absolute(cwd, &path.to_string_lossy())
        .unwrap_or_else(|_| path.to_path_buf())
}

/// `resolveSpec(config)` in this process: relative paths against the
/// process's working directory, `DSH_HOME` from its environment.
pub fn resolve_spec(config: &Value) -> Result<Spec, String> {
    let env_home = std::env::var_os("DSH_HOME").map(PathBuf::from);
    resolve_spec_in(config, &std::env::current_dir().unwrap_or_default(), env_home.as_deref())
}

/// `resolveSpec(config)` for the Host whose working directory is `cwd` and
/// whose `DSH_HOME` is `env_home` (the root's facts; the desktop's Host runs
/// in its profile directory): an explicit `path` wins, otherwise the
/// document lives at `<harness home>/.credentials.yaml`.
pub fn resolve_spec_in(config: &Value, cwd: &Path, env_home: Option<&Path>) -> Result<Spec, String> {
    let filename = match config.get("path").and_then(Value::as_str) {
        Some(path) => absolute(cwd, Path::new(path)),
        None => {
            let os_home = std::env::home_dir().unwrap_or_default();
            let configured = config.get("dshHome").and_then(Value::as_str).map(PathBuf::from);
            let home = crate::home_paths::resolve_home(&os_home, configured.as_deref(), env_home)?;
            absolute(cwd, &home.join(CREDENTIALS_FILENAME))
        }
    };
    Ok(Spec {
        filename,
        watch: config.get("watch").and_then(Value::as_bool).unwrap_or(true),
        debounce_ms: config.get("debounceMs").and_then(Value::as_f64).unwrap_or(100.0),
    })
}

/// One parsed credentials document.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CredentialsDocument {
    pub refs: Map<String, Value>,
    pub records: Vec<(String, CredentialRecord)>,
    pub ignored_keys: Vec<String>,
}

impl CredentialsDocument {
    fn ref_value(&self, name: &str) -> Option<&str> {
        self.refs.get(name).and_then(Value::as_str)
    }
    fn record(&self, key: &str) -> Option<&CredentialRecord> {
        self.records.iter().find(|(k, _)| k == key).map(|(_, r)| r)
    }
}

fn js_stringify(value: &Value) -> String {
    crate::plugins::mcp::wire::js_json::stringify(value)
}

fn path_text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn is_blank(text: &str) -> bool {
    text.trim_start_matches('\u{feff}')
        .lines()
        .all(|line| line.trim().is_empty() || line.trim_start().starts_with('#'))
}

fn parse_yaml(text: &str, filename: &str) -> Result<Value, String> {
    if is_blank(text) {
        return Ok(Value::Null);
    }
    crate::profile_yaml::located_document(text).map(|doc| doc.value).map_err(|error| {
        let at = error
            .position
            .map(|at| format!(" at line {}, column {}", at.line, at.column))
            .unwrap_or_default();
        format!("credentials-local: invalid document at {filename}: YAML_PARSE_ERROR{at}")
    })
}

/// `parseCredentialsDocument(text, filename)`.
pub fn parse_credentials_document(text: &str, filename: &str) -> Result<CredentialsDocument, String> {
    let root = match parse_yaml(text, filename)? {
        Value::Null => Value::Object(Map::new()),
        other => other,
    };
    let Value::Object(fields) = root else {
        return Err(format!("credentials-local: {filename} must be a mapping"));
    };
    if fields.is_empty() {
        return Ok(CredentialsDocument::default());
    }
    if !fields.contains_key("version") {
        let count = fields.len();
        return Err(format!(
            "credentials-local: {filename} uses the pre-release flat layout. Add `version: {DOCUMENT_VERSION}` and nest the existing {count} {} under `refs:`. No values need to change.",
            if count == 1 { "entry" } else { "entries" }
        ));
    }
    if fields["version"].as_f64() != Some(DOCUMENT_VERSION as f64) {
        return Err(format!(
            "credentials-local: {filename} declares version {}; this build reads version {DOCUMENT_VERSION}",
            js_stringify(&fields["version"])
        ));
    }
    Ok(CredentialsDocument {
        refs: parse_refs(fields.get("refs"), filename)?,
        records: parse_records(fields.get("records"), filename)?,
        ignored_keys: fields
            .keys()
            .filter(|key| !matches!(key.as_str(), "version" | "refs" | "records"))
            .cloned()
            .collect(),
    })
}

fn as_section<'a>(section: Option<&'a Value>, name: &str, filename: &str) -> Result<Option<&'a Map<String, Value>>, String> {
    match section {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Object(map)) => Ok(Some(map)),
        Some(_) => Err(format!("credentials-local: \"{name}\" in {filename} must be a mapping")),
    }
}

fn parse_refs(section: Option<&Value>, filename: &str) -> Result<Map<String, Value>, String> {
    let mut entries = Map::new();
    for (key, value) in as_section(section, "refs", filename)?.into_iter().flatten() {
        credential_ref(key)?;
        let Value::String(text) = value else {
            return Err(format!("credentials-local: the value for \"{key}\" in {filename} must be a string"));
        };
        if text.is_empty() {
            return Err(format!("credentials-local: the value for \"{key}\" in {filename} is empty; remove the key instead"));
        }
        entries.insert(key.clone(), value.clone());
    }
    Ok(entries)
}

fn parse_records(section: Option<&Value>, filename: &str) -> Result<Vec<(String, CredentialRecord)>, String> {
    let mut entries = Vec::new();
    for (key, value) in as_section(section, "records", filename)?.into_iter().flatten() {
        parse_credential_key(key)?;
        entries.push((key.clone(), parse_record(key, value, filename)?));
    }
    Ok(entries)
}

fn parse_record(key: &str, value: &Value, filename: &str) -> Result<CredentialRecord, String> {
    let Value::Object(fields) = value else {
        return Err(format!("credentials-local: record \"{key}\" in {filename} must be a mapping"));
    };
    let assert_fields = |allowed: &[&str]| -> Result<(), String> {
        for field in fields.keys() {
            if !allowed.contains(&field.as_str()) {
                return Err(format!("credentials-local: record \"{key}\" in {filename} has unknown field \"{field}\""));
            }
        }
        Ok(())
    };
    match fields.get("kind") {
        Some(Value::String(kind)) if kind == "api-key" => {
            assert_fields(&["kind", "key", "env"])?;
            let api_key = match fields.get("key") {
                None => None,
                Some(Value::String(text)) if !text.is_empty() => Some(text.clone()),
                Some(_) => {
                    return Err(format!("credentials-local: record \"{key}\" in {filename} has a non-string or empty key"))
                }
            };
            let env = match fields.get("env") {
                None => None,
                Some(Value::Object(env)) => {
                    let mut parsed = BTreeMap::new();
                    for (name, value) in env {
                        credential_ref(name)?;
                        match value {
                            Value::String(text) if !text.is_empty() => {
                                parsed.insert(name.clone(), text.clone());
                            }
                            _ => {
                                return Err(format!(
                                    "credentials-local: record \"{key}\" env \"{name}\" in {filename} must be a non-empty string"
                                ))
                            }
                        }
                    }
                    Some(parsed)
                }
                Some(_) => return Err(format!("credentials-local: record \"{key}\" in {filename} has a non-mapping env")),
            };
            Ok(CredentialRecord::ApiKey { key: api_key, env })
        }
        Some(Value::String(kind)) if kind == "grant" => {
            assert_fields(&["kind", "payload"])?;
            let Some(payload) = fields.get("payload") else {
                return Err(format!("credentials-local: record \"{key}\" in {filename} has no payload"));
            };
            Ok(CredentialRecord::Grant { payload: payload.clone() })
        }
        None => Err(format!("credentials-local: record \"{key}\" in {filename} has no kind")),
        Some(kind) => Err(format!(
            "credentials-local: record \"{key}\" in {filename} has unknown kind {}",
            js_stringify(kind)
        )),
    }
}

/// `renderFlatLayoutMigration(text)`: the version-1 layout for a pre-release
/// flat document, or `None` for anything else.
pub fn render_flat_layout_migration(text: &str) -> Option<String> {
    let Ok(Value::Object(flat)) = crate::profile_yaml::document(text) else {
        return None;
    };
    if flat.is_empty() {
        return None;
    }
    if text.split('\n').any(|line| line.starts_with('%') || line.starts_with("---") || line.starts_with("...")) {
        return None;
    }
    for (key, value) in &flat {
        if key == "version" || credential_ref(key).is_err() {
            return None;
        }
        if !value.as_str().is_some_and(|text| !text.is_empty()) {
            return None;
        }
    }
    // Every value must be a scalar node, not an alias resolved to one.
    let doc: yaml_edit::Document = text.parse().ok()?;
    let map = doc.as_mapping()?;
    if flat.keys().any(|key| map.get(key.as_str()).and_then(|node| node.as_scalar().cloned()).is_none()) {
        return None;
    }
    let body = text
        .split('\n')
        .map(|line| if line.is_empty() { String::new() } else { format!("  {line}") })
        .collect::<Vec<_>>()
        .join("\n");
    Some(format!("version: {DOCUMENT_VERSION}\nrefs:\n{body}{}", if text.ends_with('\n') { "" } else { "\n" }))
}

fn assert_storable_api_key(key: &str, record: &CredentialRecord) -> Result<(), String> {
    if let CredentialRecord::ApiKey { key: api_key, env } = record {
        if api_key.as_deref() == Some("") {
            return Err(format!("credentials-local: record \"{key}\" has an empty key; omit the field instead"));
        }
        for (name, value) in env.iter().flatten() {
            credential_ref(name)?;
            if value.is_empty() {
                return Err(format!("credentials-local: record \"{key}\" env \"{name}\" must be a non-empty string"));
            }
        }
    }
    Ok(())
}

// ------------------------------------------------------------ rendering

/// Whether the `yaml` package (core schema) would read `text` as a
/// non-string plain scalar.
fn resolves_to_non_string(text: &str) -> bool {
    matches!(
        text,
        "" | "~" | "null" | "Null" | "NULL" | "true" | "True" | "TRUE" | "false" | "False" | "FALSE"
            | ".inf" | ".Inf" | ".INF" | "+.inf" | "+.Inf" | "+.INF" | "-.inf" | "-.Inf" | "-.INF" | ".nan" | ".NaN" | ".NAN"
    ) || regex_is_match(r"^[-+]?[0-9]+$", text)
        || regex_is_match(r"^0o[0-7]+$", text)
        || regex_is_match(r"^0x[0-9a-fA-F]+$", text)
        || regex_is_match(r"^[-+]?(?:\.[0-9]+|[0-9]+(?:\.[0-9]*)?)(?:[eE][-+]?[0-9]+)?$", text)
}

fn regex_is_match(pattern: &str, text: &str) -> bool {
    regex::Regex::new(pattern).map(|re| re.is_match(text)).unwrap_or(false)
}

/// `doubleQuotedString`: `JSON.stringify` read escape by escape (an escaped
/// backslash is consumed whole), with YAML's short `\\u` forms, a space
/// before an escaped newline escaped, and a string of 40 or more JSON
/// characters breaking its escaped newlines over indented lines.
/// Known difference: lines over the 80-column width are not folded.
fn double_quoted(text: &str, pad: &str) -> String {
    const MIN_MULTI_LINE_LENGTH: usize = 40;
    let json: Vec<char> = serde_json::to_string(text).unwrap_or_default().chars().collect();
    let at = |index: usize| json.get(index).copied();
    let mut out = String::new();
    let mut start = 0;
    let mut i = 0;
    while i < json.len() {
        let mut ch = json[i];
        if ch == ' ' && at(i + 1) == Some('\\') && at(i + 2) == Some('n') {
            out.extend(&json[start..i]);
            out.push_str("\\ ");
            i += 1;
            start = i;
            ch = '\\';
        }
        if ch == '\\' {
            match at(i + 1) {
                Some('u') => {
                    out.extend(&json[start..i]);
                    let code: String = json[i + 2..(i + 6).min(json.len())].iter().collect();
                    match code.as_str() {
                        "0000" => out.push_str("\\0"),
                        "0007" => out.push_str("\\a"),
                        "000b" => out.push_str("\\v"),
                        "001b" => out.push_str("\\e"),
                        "0085" => out.push_str("\\N"),
                        "00a0" => out.push_str("\\_"),
                        "2028" => out.push_str("\\L"),
                        "2029" => out.push_str("\\P"),
                        _ if code.starts_with("00") => {
                            out.push_str("\\x");
                            out.push_str(&code[2..]);
                        }
                        _ => out.extend(&json[i..(i + 6).min(json.len())]),
                    }
                    i += 5;
                    start = i + 1;
                }
                Some('n') => {
                    if at(i + 2) == Some('"') || json.len() < MIN_MULTI_LINE_LENGTH {
                        i += 1;
                    } else {
                        out.extend(&json[start..i]);
                        out.push_str("\n\n");
                        while at(i + 2) == Some('\\') && at(i + 3) == Some('n') && at(i + 4) != Some('"') {
                            out.push('\n');
                            i += 2;
                        }
                        out.push_str(pad);
                        if at(i + 2) == Some(' ') {
                            out.push('\\');
                        }
                        i += 1;
                        start = i + 1;
                    }
                }
                _ => i += 1,
            }
        }
        i += 1;
    }
    if start == 0 {
        return json.iter().collect();
    }
    out.extend(&json[start.min(json.len())..]);
    out
}

/// `singleQuotedString` (no implicit key here).
fn single_quoted(text: &str, pad: &str) -> String {
    let around_newline = text.contains(" \n") || text.contains("\t\n") || text.contains("\n ") || text.contains("\n\t");
    if around_newline {
        return double_quoted(text, pad);
    }
    let mut out = String::from("'");
    let escaped = text.replace('\'', "''");
    let mut chars = escaped.chars().peekable();
    while let Some(ch) = chars.next() {
        out.push(ch);
        if ch == '\n' && chars.peek() != Some(&'\n') {
            out.push('\n');
            out.push_str(pad);
        }
    }
    out.push('\'');
    out
}

/// `quotedString`: single quotes for a value with `"` and no `'`.
fn quoted(text: &str, pad: &str) -> String {
    if text.contains('"') && !text.contains('\'') {
        single_quoted(text, pad)
    } else {
        double_quoted(text, pad)
    }
}

/// `blockString` in literal style: the chomping indicator keeps every
/// trailing newline (`|` one, `|+` more or only newlines, `|-` none), and
/// leading spaces add an indentation indicator.
fn block_literal(value: &str, pad: &str) -> String {
    let end_start = value.trim_end_matches(['\n', '\t', ' ']).len();
    let mut end = value[end_start..].to_owned();
    let chomp = match end.find('\n') {
        None => "-",
        Some(position) if value == end || position != end.len() - 1 => "+",
        Some(_) => "",
    };
    let mut body = value;
    if !end.is_empty() {
        body = &value[..end_start];
        if end.ends_with('\n') {
            end.pop();
        }
        // `blockEndNewlines`: a newline run not at the end gets the indent.
        let mut indented = String::new();
        let chars: Vec<char> = end.chars().collect();
        let mut index = 0;
        while index < chars.len() {
            if chars[index] == '\n' {
                let run_start = index;
                while index < chars.len() && chars[index] == '\n' {
                    index += 1;
                }
                indented.extend(&chars[run_start..index]);
                if index < chars.len() {
                    indented.push_str(pad);
                }
            } else {
                indented.push(chars[index]);
                index += 1;
            }
        }
        end = indented;
    }
    let mut start_with_space = false;
    let mut start_nl: Option<usize> = None;
    let mut start_end = 0;
    for (index, ch) in body.char_indices() {
        match ch {
            ' ' => start_with_space = true,
            '\n' => start_nl = Some(index),
            _ => {
                start_end = index;
                break;
            }
        }
        start_end = index + ch.len_utf8();
    }
    let start_len = match start_nl {
        Some(nl) if nl < start_end => nl + 1,
        _ => 0,
    };
    let indent_newlines = |text: &str| -> String {
        let mut out = String::new();
        let mut chars = text.chars().peekable();
        while let Some(ch) = chars.next() {
            out.push(ch);
            if ch == '\n' && chars.peek() != Some(&'\n') {
                out.push_str(pad);
            }
        }
        out
    };
    let start = indent_newlines(&body[..start_len]);
    let rest = indent_newlines(&body[start_len..]);
    let header = format!("{}{chomp}", if start_with_space { "2" } else { "" });
    format!("|{header}\n{pad}{start}{rest}{end}")
}

/// A string scalar as the `yaml` package writes a block-mapping value.
/// Known difference: lines over the 80-column width are neither folded
/// (plain, quoted) nor written in folded block style; the value read back
/// is the same.
fn scalar_text(text: &str, indent: usize) -> String {
    let control = text.chars().any(|c| matches!(c, '\u{0}'..='\u{8}' | '\u{b}'..='\u{1f}' | '\u{7f}'..='\u{9f}'));
    let pad = " ".repeat(indent);
    if control {
        return double_quoted(text, &pad);
    }
    if text.contains('\n') {
        let trailing_space_line = text.rfind('\n').is_some_and(|at| {
            let tail = &text[at + 1..];
            !tail.is_empty() && tail.chars().all(|c| c == ' ' || c == '\t')
        });
        if trailing_space_line {
            return quoted(text, &pad);
        }
        return block_literal(text, &pad);
    }
    let first = text.chars().next();
    let needs_quotes = text.is_empty()
        || resolves_to_non_string(text)
        || first.is_some_and(|c| ",[]{}#&*!|>'\"%@`\t ".contains(c))
        || ((text.starts_with('-') || text.starts_with('?') || text.starts_with(':'))
            && (text.len() == 1 || text[1..].starts_with(' ')))
        || text.ends_with(' ')
        || text.ends_with(':')
        || text.contains(": ")
        || text.contains(" #")
        || text.chars().any(|c| c.is_control());
    if needs_quotes {
        quoted(text, &pad)
    } else {
        text.to_owned()
    }
}

/// A JSON value as a block-style YAML node under a key at `indent`.
fn render_value(value: &Value, indent: usize) -> String {
    let pad = " ".repeat(indent + 2);
    match value {
        Value::Null => "null".into(),
        Value::Bool(flag) => flag.to_string(),
        Value::Number(number) => number
            .as_f64()
            .map(crate::plugins::mcp::wire::js_json::number_text)
            .unwrap_or_else(|| number.to_string()),
        Value::String(text) => scalar_text(text, indent + 2),
        Value::Array(items) if items.is_empty() => "[]".into(),
        Value::Object(map) if map.is_empty() => "{}".into(),
        Value::Array(items) => items
            .iter()
            .map(|item| match item {
                Value::Object(map) if !map.is_empty() => {
                    let inner = render_entries(map, indent + 4);
                    format!("\n{pad}- {}", inner.trim_start_matches(' '))
                }
                other => format!("\n{pad}- {}", render_value(other, indent + 2)),
            })
            .collect(),
        Value::Object(map) => format!("\n{}", render_entries(map, indent + 2)),
    }
}

fn render_entries(map: &Map<String, Value>, indent: usize) -> String {
    let pad = " ".repeat(indent);
    map.iter()
        .map(|(key, value)| {
            let rendered = render_value(value, indent);
            let separator = if rendered.starts_with('\n') { "" } else { " " };
            format!("{pad}{}:{separator}{rendered}", scalar_text(key, indent))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// One top-level section entry as document text (`  <key>: <value>`).
fn render_entry(key: &str, value: &Value) -> String {
    let mut single = Map::new();
    single.insert(key.to_owned(), value.clone());
    render_entries(&single, 2)
}

fn mutable_document(text: Option<&str>) -> Result<yaml_edit::Document, String> {
    let source = match text {
        Some(text) if !is_blank(text) => text.to_owned(),
        Some(text) => {
            let base = if text.is_empty() || text.ends_with('\n') { text.to_owned() } else { format!("{text}\n") };
            format!("{base}{}version: {DOCUMENT_VERSION}\n", if base.is_empty() { "" } else { "\n" })
        }
        None => format!("version: {DOCUMENT_VERSION}\n"),
    };
    let document: yaml_edit::Document = source
        .parse()
        .map_err(|_| "credentials-local: the document cannot be edited".to_owned())?;
    document
        .as_mapping()
        .ok_or("credentials-local: the document cannot be edited")?
        .set("version", DOCUMENT_VERSION);
    Ok(document)
}

fn entry_node(key: &str, value: &Value) -> Result<yaml_edit::YamlNode, String> {
    let text = render_entry(key, value);
    let parsed: yaml_edit::Document = format!("x:\n{text}\n")
        .parse()
        .map_err(|_| "credentials-local: the entry cannot be rendered".to_owned())?;
    parsed
        .as_mapping()
        .and_then(|map| map.get_mapping("x"))
        .and_then(|map| map.get(key))
        .ok_or_else(|| "credentials-local: the entry cannot be rendered".to_owned())
}

/// Drop the blank and comment lines directly above a section entry: in the
/// original's YAML library they are the entry key's `spaceBefore` and
/// `commentBefore`, so they leave with the entry.
fn without_entry_annotation(document: yaml_edit::Document, section: &str, key: &str) -> Result<yaml_edit::Document, String> {
    let Some(start) = document
        .as_mapping()
        .and_then(|root| root.get_mapping(section))
        .and_then(|map| map.find_entry_by_key(key))
        .map(|entry| entry.byte_range().start as usize)
    else {
        return Ok(document);
    };
    let text = document.to_string();
    let line_start = |at: usize| text[..at].rfind('\n').map_or(0, |newline| newline + 1);
    let entry_line = line_start(start);
    let mut cut = entry_line;
    while cut > 0 {
        let previous = line_start(cut - 1);
        let line = text[previous..cut].trim();
        if !(line.is_empty() || line.starts_with('#')) {
            break;
        }
        cut = previous;
    }
    if cut == entry_line {
        return Ok(document);
    }
    format!("{}{}", &text[..cut], &text[entry_line..])
        .parse()
        .map_err(|_| "credentials-local: the document cannot be edited".to_owned())
}

/// Render the next document with one section entry written or deleted.
fn render_section(text: Option<&str>, section: &str, key: &str, value: Option<&Value>) -> Result<String, String> {
    let mut document = mutable_document(text)?;
    if value.is_none() {
        document = without_entry_annotation(document, section, key)?;
    }
    let root = document.as_mapping().ok_or("credentials-local: the document cannot be edited")?;
    match value {
        None => {
            if let Some(map) = root.get_mapping(section) {
                map.remove(key);
            }
        }
        Some(value) => match root.get_mapping(section) {
            Some(map) => map.set(key, entry_node(key, value)?),
            None => {
                let map = yaml_edit::Mapping::new();
                map.set(key, entry_node(key, value)?);
                root.set(section, map);
            }
        },
    }
    Ok(document.to_string())
}

/// Render with one reference set or deleted (`renderRef`).
pub fn render_ref(text: Option<&str>, reference: &str, value: Option<&str>) -> Result<String, String> {
    render_section(text, "refs", reference, value.map(|value| Value::String(value.to_owned())).as_ref())
}

/// Render with one record written or deleted (`renderRecord`).
pub fn render_record(text: Option<&str>, key: &str, record: Option<&CredentialRecord>) -> Result<String, String> {
    render_section(text, "records", key, record.map(CredentialRecord::to_json).as_ref())
}

/// `maskCredential(value)`.
pub fn mask_credential(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let provider_end = chars.iter().position(|c| *c == '-' || *c == '_').map_or(0, |at| at + 1);
    let hidden = chars.len() as isize - provider_end as isize - 5 - 4;
    if hidden < 8 {
        return "•".repeat(chars.len());
    }
    let head: String = chars[..provider_end + 5].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}{}{tail}", "•".repeat(hidden as usize))
}

// ------------------------------------------------------------ the provider

fn is_not_found(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::NotFound
}

fn io_text(error: &io::Error, path: &Path) -> String {
    format!("{error}: {}", path_text(path))
}

/// `assertOwnerOnly(filename)`.
fn assert_owner_only(filename: &Path) -> Result<(), String> {
    match std::fs::metadata(filename) {
        Ok(metadata) => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = metadata.permissions().mode();
                if mode & GROUP_OTHER_BITS != 0 {
                    let name = path_text(filename);
                    return Err(format!(
                        "credentials-local: {name} is readable beyond its owner (mode {:o}); run \"chmod 600 {name}\" before starting again",
                        mode & 0o777
                    ));
                }
            }
            #[cfg(not(unix))]
            let _ = metadata;
            Ok(())
        }
        Err(error) if is_not_found(&error) => Ok(()),
        Err(error) => Err(io_text(&error, filename)),
    }
}

fn read_text(filename: &Path) -> Result<Option<String>, String> {
    match std::fs::read(filename) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(error) if is_not_found(&error) => Ok(None),
        Err(error) => Err(io_text(&error, filename)),
    }
}

#[derive(Default)]
struct State {
    text: Option<String>,
    document: CredentialsDocument,
}

type Operation = Box<dyn FnOnce() + Send>;

/// One change notification an operation produced on the worker thread.
enum Notice {
    Reference(String),
    Record(String),
}

/// `LocalCredentialProvider`.
pub struct LocalCredentialProvider {
    ctx: Context,
    /// The host's `hostMailbox`, read at `apply` on the host thread.
    host: Option<crate::mailbox::Mailbox>,
    /// Notices the worker produced, in operation order, not yet delivered.
    notices: Mutex<Vec<Notice>>,
    /// Whether a delivery is draining `notices`.
    delivering: AtomicBool,
    spec: Spec,
    state: Mutex<State>,
    closed: AtomicBool,
    queue: Mutex<Option<mpsc::Sender<Operation>>>,
    worker: Mutex<Option<std::thread::JoinHandle<()>>>,
    watcher: Mutex<Option<std::thread::JoinHandle<()>>>,
}

fn lock_error(error: crate::atomic_write::LockError) -> String {
    error.to_string()
}

impl LocalCredentialProvider {
    fn new(ctx: &Context, spec: Spec) -> Arc<Self> {
        let (sender, receiver) = mpsc::channel::<Operation>();
        let worker = std::thread::Builder::new()
            .name("dsh-credentials-local".into())
            .spawn(move || {
                for operation in receiver {
                    operation();
                }
            })
            .expect("credentials-local worker");
        Arc::new(Self {
            ctx: ctx.clone(),
            host: ctx.get::<crate::mailbox::Mailbox>("hostMailbox").map(|mailbox| (*mailbox).clone()),
            notices: Mutex::default(),
            delivering: AtomicBool::new(false),
            spec,
            state: Mutex::default(),
            closed: AtomicBool::new(false),
            queue: Mutex::new(Some(sender)),
            worker: Mutex::new(Some(worker)),
            watcher: Mutex::default(),
        })
    }

    fn filename(&self) -> String {
        path_text(&self.spec.filename)
    }

    fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }

    /// Queue one exclusive document operation behind every earlier one.
    /// Its change notifications reach the listeners on the host thread
    /// before the returned future resolves.
    fn enqueue<T: Send + 'static>(
        self: &Arc<Self>,
        operation: impl FnOnce(&Arc<Self>) -> Result<T, String> + Send + 'static,
    ) -> BoxFuture<'static, Result<T, String>> {
        let (sender, receiver) = tokio::sync::oneshot::channel();
        let queued = self.submit(move |me| {
            // With a host mailbox the worker also schedules delivery, so a
            // future dropped after this send strands nothing (a delivery
            // finding the queue drained does nothing). Without one, the
            // awaiting caller delivers, unless it already stopped waiting.
            if sender.send(operation(me)).is_err() || me.host.is_some() {
                me.deliver();
            }
        });
        let me = self.clone();
        Box::pin(async move {
            if !queued {
                return Err("credentials-local: the operation queue is closed".into());
            }
            let result = receiver
                .await
                .map_err(|_| "credentials-local: the operation was dropped".to_owned())?;
            me.deliver();
            result
        })
    }

    /// Queue an operation nobody awaits; its notices are delivered from
    /// the worker.
    fn enqueue_detached(self: &Arc<Self>, operation: impl FnOnce(&Arc<Self>) + Send + 'static) {
        self.submit(move |me| {
            operation(me);
            me.deliver();
        });
    }

    fn submit(self: &Arc<Self>, job: impl FnOnce(&Arc<Self>) + Send + 'static) -> bool {
        let me = self.clone();
        self.queue
            .lock()
            .unwrap()
            .as_ref()
            .is_some_and(|queue| queue.send(Box::new(move || job(&me))).is_ok())
    }

    fn notice(&self, notice: Notice) {
        self.notices.lock().unwrap().push(notice);
    }

    /// Fan the pending notices out on the host thread, oldest first: inline
    /// when the caller is there (or no host mailbox is composed: a test
    /// root, a bare embedding), else through the host's `hostMailbox`.
    /// Listeners are host state (`Context::listeners` asserts the runtime
    /// thread). Every delivery drains one shared queue in operation order,
    /// so an awaited write's own notices (and any earlier ones) have been
    /// fanned out when its future resolves.
    fn deliver(self: &Arc<Self>) {
        if self.notices.lock().unwrap().is_empty() {
            return;
        }
        match self.host.as_ref().filter(|_| !crate::host_thread::is_host_thread()) {
            Some(mailbox) => {
                let me = self.clone();
                if let Err(error) = mailbox.post(move |_| me.fan_out()) {
                    eprintln!("dsh: credentials-local: {error}");
                }
            }
            None => self.fan_out(),
        }
    }

    /// Drain the queue one notice at a time. A delivery that starts while
    /// another runs (a listener driving a credential write to completion)
    /// leaves its notices to the running one, which keeps the order.
    fn fan_out(&self) {
        while !self.delivering.swap(true, Ordering::SeqCst) {
            loop {
                let next = {
                    let mut notices = self.notices.lock().unwrap();
                    (!notices.is_empty()).then(|| notices.remove(0))
                };
                match next {
                    Some(Notice::Reference(reference)) => notify_updated(&self.ctx, &reference),
                    Some(Notice::Record(key)) => notify_record_updated(&self.ctx, &key),
                    None => break,
                }
            }
            self.delivering.store(false, Ordering::SeqCst);
            // A notice queued after the last check and before the release
            // found the guard held: go round again for it.
            if self.notices.lock().unwrap().is_empty() {
                break;
            }
        }
    }

    fn write_locked<T>(&self, operation: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        let parent = self.spec.filename.parent().unwrap_or(Path::new("/"));
        crate::atomic_write::mkdir(parent, Some(0o700)).map_err(|error| io_text(&error, parent))?;
        let outcome: Result<Result<T, String>, LockFailure> = with_file_lock(
            &self.spec.filename,
            LockOptions {
                wait: Some(Duration::from_millis(DOCUMENT_LOCK_WAIT_MS)),
                signal: None,
            },
            || Ok(operation()),
        );
        outcome.map_err(|failure| failure.0)?
    }

    fn persist(&self, text: &str) -> Result<(), String> {
        write_file_atomic(&self.spec.filename, text.as_bytes(), 0o600, Some(0o700))
            .map_err(|error| io_text(&error, &self.spec.filename))
    }

    /// `loadInitial()`.
    fn load_initial(&self) -> Result<(), String> {
        assert_owner_only(&self.spec.filename)?;
        let Some(mut text) = read_text(&self.spec.filename)? else {
            return Ok(());
        };
        if render_flat_layout_migration(&text).is_some() {
            text = self.migrate_flat_document()?;
        }
        let document = parse_credentials_document(&text, &self.filename())?;
        self.warn_ignored_keys(&document);
        let mut state = self.state.lock().unwrap();
        state.document = document;
        state.text = Some(text);
        Ok(())
    }

    /// `migrateFlatDocument()`.
    fn migrate_flat_document(&self) -> Result<String, String> {
        self.write_locked(|| {
            let current = read_text(&self.spec.filename)?.unwrap_or_default();
            let Some(migrated) = render_flat_layout_migration(&current) else {
                return Ok(current);
            };
            self.persist(&migrated)?;
            Ok(migrated)
        })
    }

    /// `reconcileFromDisk()`.
    fn reconcile_from_disk(&self) -> Result<(), String> {
        assert_owner_only(&self.spec.filename)?;
        let text = read_text(&self.spec.filename)?;
        let (changed_refs, changed_records) = {
            let mut state = self.state.lock().unwrap();
            if text == state.text || self.is_closed() {
                return Ok(());
            }
            let next = match &text {
                None => CredentialsDocument::default(),
                Some(text) => parse_credentials_document(text, &self.filename())?,
            };
            self.warn_ignored_keys(&next);
            let previous = &state.document;
            let mut refs: Vec<String> = previous.refs.keys().chain(next.refs.keys()).cloned().collect();
            dedupe(&mut refs);
            refs.retain(|key| previous.ref_value(key) != next.ref_value(key));
            let mut records: Vec<String> =
                previous.records.iter().chain(next.records.iter()).map(|(key, _)| key.clone()).collect();
            dedupe(&mut records);
            records.retain(|key| previous.record(key) != next.record(key));
            state.text = text;
            state.document = next;
            (refs, records)
        };
        for reference in changed_refs {
            self.notice(Notice::Reference(reference));
        }
        for key in changed_records {
            self.notice(Notice::Record(key));
        }
        Ok(())
    }

    fn refresh(&self) {
        if self.is_closed() {
            return;
        }
        if let Err(error) = self.reconcile_from_disk() {
            self.ctx.warn(format!(
                "credentials-local: reload failed at {}; keeping the last good document",
                self.filename()
            ));
            self.ctx.warn(error);
        }
    }

    fn queue_refresh(self: &Arc<Self>) {
        self.enqueue_detached(|me| me.refresh());
    }

    fn warn_ignored_keys(&self, document: &CredentialsDocument) {
        if document.ignored_keys.is_empty() {
            return;
        }
        let keys: Vec<String> = document.ignored_keys.iter().map(|key| js_stringify(&Value::String(key.clone()))).collect();
        self.ctx.warn(format!(
            "credentials-local: ignoring unknown top-level keys {} in {}; only `refs` and `records` entries resolve",
            keys.join(", "),
            self.filename()
        ));
    }

    /// A queued line edit of one reference (`write`).
    fn write(self: &Arc<Self>, reference: &str, value: Option<String>) -> BoxFuture<'static, Result<(), String>> {
        let verb = if value.is_none() { "unset" } else { "set" };
        if self.is_closed() {
            let message = format!("credentials-local is disposed: cannot {verb} \"{reference}\"");
            return Box::pin(async move { Err(message) });
        }
        let reference = reference.to_owned();
        self.enqueue(move |me| {
            if me.is_closed() {
                return Err(format!("credentials-local was disposed before the queued \"{reference}\" {verb} ran"));
            }
            me.write_locked(|| {
                me.reconcile_from_disk()?;
                let (text, existing) = {
                    let state = me.state.lock().unwrap();
                    (state.text.clone(), state.document.ref_value(&reference).is_some())
                };
                if value.is_none() && !existing {
                    return Ok(());
                }
                let next = render_ref(text.as_deref(), &reference, value.as_deref())?;
                me.persist(&next)?;
                {
                    let mut state = me.state.lock().unwrap();
                    state.text = Some(next);
                    match &value {
                        None => {
                            state.document.refs.remove(&reference);
                        }
                        Some(value) => {
                            state.document.refs.insert(reference.clone(), Value::String(value.clone()));
                        }
                    }
                }
                me.notice(Notice::Reference(reference.clone()));
                Ok(())
            })
        })
    }

    fn inherited(&self, reference: &str) -> Option<String> {
        inherited_value(&launch_environment_of(&self.ctx), reference)
    }

    fn dotenv_fallback(&self, reference: &str) -> Option<(String, &'static str)> {
        let snapshot = launch_environment_of(&self.ctx);
        let entry = snapshot.get_from(reference, &[Source::Project, Source::User])?;
        if entry.value.is_empty() {
            return None;
        }
        let source = match entry.source {
            Source::Project => "project-env",
            Source::User => "user-env",
            Source::Process => "env",
        };
        Some((entry.value.to_owned(), source))
    }

    fn stored(&self, reference: &str) -> Option<String> {
        self.state.lock().unwrap().document.ref_value(reference).map(str::to_owned)
    }

    /// Start the polling watcher: a change that stays put for `debounceMs`
    /// queues one reload; one reconcile runs once the watcher is ready.
    fn start_watcher(self: &Arc<Self>) {
        let weak = Arc::downgrade(self);
        let path = self.spec.filename.clone();
        let settle = Duration::from_millis(self.spec.debounce_ms.max(0.0) as u64);
        let poll = Duration::from_millis((self.spec.debounce_ms.clamp(1.0, 10.0) as u64).max(1) * 5);
        // The stamp includes a content hash: a same-size rewrite that keeps
        // the modification time is still a change.
        let stamp = move || -> Option<(u64, Option<SystemTime>, u64)> {
            let metadata = std::fs::metadata(&path).ok()?;
            let bytes = std::fs::read(&path).ok()?;
            use std::hash::{Hash, Hasher};
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            bytes.hash(&mut hasher);
            Some((metadata.len(), metadata.modified().ok(), hasher.finish()))
        };
        // Sleep in short slices so `close()` never waits out a long debounce.
        let rest = {
            let weak = weak.clone();
            move |total: Duration| -> bool {
                let deadline = std::time::Instant::now() + total;
                loop {
                    match weak.upgrade() {
                        Some(me) if !me.is_closed() => {}
                        _ => return false,
                    }
                    let now = std::time::Instant::now();
                    if now >= deadline {
                        return true;
                    }
                    std::thread::sleep((deadline - now).min(Duration::from_millis(10)));
                }
            }
        };
        let handle = std::thread::Builder::new()
            .name("dsh-credentials-watch".into())
            .spawn(move || {
                let mut seen = stamp();
                match weak.upgrade() {
                    Some(me) if !me.is_closed() => me.queue_refresh(),
                    _ => return,
                }
                loop {
                    if !rest(poll) {
                        return;
                    }
                    let now = stamp();
                    if now == seen {
                        continue;
                    }
                    // awaitWriteFinish: wait until the file stops changing.
                    let mut last = now;
                    loop {
                        if !rest(settle.max(poll)) {
                            return;
                        }
                        let again = stamp();
                        if again == last {
                            break;
                        }
                        last = again;
                    }
                    seen = last;
                    match weak.upgrade() {
                        Some(me) if !me.is_closed() => me.queue_refresh(),
                        _ => return,
                    }
                }
            })
            .expect("credentials-local watcher");
        *self.watcher.lock().unwrap() = Some(handle);
    }

    /// Disposal: refuse new operations, stop the watcher, drain the queue.
    fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
        if let Some(watcher) = self.watcher.lock().unwrap().take() {
            let _ = watcher.join();
        }
        self.queue.lock().unwrap().take();
        if let Some(worker) = self.worker.lock().unwrap().take() {
            let _ = worker.join();
        }
    }
}

struct LockFailure(String);
impl From<crate::atomic_write::LockError> for LockFailure {
    fn from(error: crate::atomic_write::LockError) -> Self {
        LockFailure(lock_error(error))
    }
}

fn dedupe(keys: &mut Vec<String>) {
    let mut seen = std::collections::HashSet::new();
    keys.retain(|key| seen.insert(key.clone()));
}

fn ready<T: Send + 'static>(value: T) -> BoxFuture<'static, T> {
    Box::pin(async move { value })
}

/// The provider as a service: the methods run on the provider's own state.
struct Service(Arc<LocalCredentialProvider>);

impl CredentialProvider for Service {
    fn resolve(&self, reference: &str) -> BoxFuture<'static, Result<Option<ResolvedCredential>, String>> {
        let me = &self.0;
        let resolved = if let Some(value) = me.stored(reference) {
            Some(ResolvedCredential { value, source: "file".into() })
        } else if let Some(value) = me.inherited(reference) {
            Some(ResolvedCredential { value, source: "env".into() })
        } else {
            me.dotenv_fallback(reference)
                .map(|(value, source)| ResolvedCredential { value, source: source.into() })
        };
        ready(Ok(resolved))
    }

    fn describe(&self, reference: &str) -> BoxFuture<'static, Result<CredentialInfo, String>> {
        let me = &self.0;
        let info = if let Some(value) = me.stored(reference) {
            CredentialInfo { configured: true, source: Some("file".into()), writable: true, masked: Some(mask_credential(&value)) }
        } else if me.inherited(reference).is_some() {
            CredentialInfo { configured: true, source: Some("env".into()), writable: true, masked: None }
        } else if let Some((_, source)) = me.dotenv_fallback(reference) {
            CredentialInfo { configured: true, source: Some(source.into()), writable: true, masked: None }
        } else {
            CredentialInfo { configured: false, source: None, writable: true, masked: None }
        };
        ready(Ok(info))
    }

    fn set(&self, reference: &str, value: &str) -> BoxFuture<'static, Result<(), String>> {
        if value.is_empty() {
            return ready(Err(format!("credentials-local: an empty value cannot be stored for \"{reference}\"; use unset")));
        }
        self.0.write(reference, Some(value.to_owned()))
    }

    fn unset(&self, reference: &str) -> BoxFuture<'static, Result<(), String>> {
        self.0.write(reference, None)
    }

    fn read_record(&self, key: &str) -> BoxFuture<'static, Result<Option<CredentialRecord>, String>> {
        ready(Ok(self.0.state.lock().unwrap().document.record(key).cloned()))
    }

    fn describe_record(&self, key: &str) -> BoxFuture<'static, Result<CredentialRecordInfo, String>> {
        let info = match self.0.state.lock().unwrap().document.record(key) {
            None => CredentialRecordInfo { configured: false, kind: None, writable: true },
            Some(record) => CredentialRecordInfo { configured: true, kind: Some(record.kind()), writable: true },
        };
        ready(Ok(info))
    }

    fn list_records(&self) -> BoxFuture<'static, Result<Vec<CredentialRecordEntry>, String>> {
        let entries = self
            .0
            .state
            .lock()
            .unwrap()
            .document
            .records
            .iter()
            .map(|(key, record)| CredentialRecordEntry { key: key.clone(), kind: record.kind() })
            .collect();
        ready(Ok(entries))
    }

    fn modify_record(&self, key: &str, mutate: Mutate) -> BoxFuture<'static, Result<Option<CredentialRecord>, String>> {
        if self.0.is_closed() {
            return ready(Err(format!("credentials-local is disposed: cannot modify \"{key}\"")));
        }
        let key = key.to_owned();
        self.0.enqueue(move |me| {
            if me.is_closed() {
                return Err(format!("credentials-local was disposed before the queued \"{key}\" modify ran"));
            }
            me.write_locked(|| {
                me.reconcile_from_disk()?;
                let (text, current) = {
                    let state = me.state.lock().unwrap();
                    (state.text.clone(), state.document.record(&key).cloned())
                };
                // The caller's decision may do network I/O while the lock is held.
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|error| error.to_string())?;
                let Some(next) = runtime.block_on(mutate(current.clone()))? else {
                    return Ok(current);
                };
                assert_storable_api_key(&key, &next)?;
                let rendered = render_record(text.as_deref(), &key, Some(&next))?;
                me.persist(&rendered)?;
                {
                    let mut state = me.state.lock().unwrap();
                    state.text = Some(rendered);
                    match state.document.records.iter_mut().find(|(k, _)| *k == key) {
                        Some(entry) => entry.1 = next.clone(),
                        None => state.document.records.push((key.clone(), next.clone())),
                    }
                }
                me.notice(Notice::Record(key.clone()));
                Ok(Some(next))
            })
        })
    }

    fn delete_record(&self, key: &str) -> BoxFuture<'static, Result<(), String>> {
        if self.0.is_closed() {
            return ready(Err(format!("credentials-local is disposed: cannot delete \"{key}\"")));
        }
        let key = key.to_owned();
        self.0.enqueue(move |me| {
            if me.is_closed() {
                return Err(format!("credentials-local was disposed before the queued \"{key}\" delete ran"));
            }
            me.write_locked(|| {
                me.reconcile_from_disk()?;
                let text = {
                    let state = me.state.lock().unwrap();
                    if state.document.record(&key).is_none() {
                        return Ok(());
                    }
                    state.text.clone()
                };
                let rendered = render_record(text.as_deref(), &key, None)?;
                me.persist(&rendered)?;
                {
                    let mut state = me.state.lock().unwrap();
                    state.text = Some(rendered);
                    state.document.records.retain(|(k, _)| *k != key);
                }
                me.notice(Notice::Record(key.clone()));
                Ok(())
            })
        })
    }
}

struct Opaque;
impl ServiceBridge for Opaque {}

/// The `credentials-local` plugin.
pub struct LocalCredentialsPlugin;

impl Plugin for LocalCredentialsPlugin {
    fn name(&self) -> &str {
        "credentials-local"
    }

    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let config = crate::plugin_config::resolve(
            "packages/credentials/credentials-local/src/index.ts",
            "LocalCredentialProvider.Config",
            Some(&config),
        )?
        .unwrap_or(Value::Object(Map::new()));
        // The Host's process facts: the root's working directory and environment.
        let facts = ctx.facts();
        let env_home = facts.env.get("DSH_HOME").map(PathBuf::from);
        let spec = resolve_spec_in(&config, Path::new(&facts.cwd), env_home.as_deref())?;
        let provider = LocalCredentialProvider::new(ctx, spec);
        {
            let provider = provider.clone();
            ctx.effect(move || provider.close())?;
        }
        provider.load_initial()?;
        ctx.provide("credentials", Arc::new(Credentials(Arc::new(Service(provider.clone())))), Some(Arc::new(Opaque)))?;
        if provider.spec.watch {
            provider.start_watcher();
        }
        Ok(())
    }
}
