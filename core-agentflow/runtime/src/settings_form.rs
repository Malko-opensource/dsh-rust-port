//! JSON-facing projections for settings forms and packaged module configuration.
use crate::entry_yaml::ordered_fields;
use indexmap::IndexMap;
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::collections::HashSet;

#[derive(Clone, Copy)]
enum Shape {
    Object,
    Dict,
    Array,
    Sequence,
    Inner,
    Leaf,
}
include!("settings_form_contract.rs");

#[derive(Clone, Copy, PartialEq)]
enum Audience {
    Settings,
    Module,
}

#[derive(Serialize)]
pub struct SecretPosition {
    pub path: Vec<String>,
    pub set: bool,
}

#[derive(Serialize)]
pub struct Redacted {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
    pub secrets: Vec<SecretPosition>,
}

struct Walker {
    audience: Audience,
    positions: IndexMap<Vec<String>, bool>,
    // JSON encodes undefined array positions as null. Keep them distinguishable
    // until every union/intersection arm has visited the same array.
    missing_slots: HashSet<Vec<String>>,
}

/// Stand-in for an inherited method or the null above `Object.prototype`.
static INHERITED_STAND_IN: Value = Value::Null;

/// The schema node `edit_at` reaches through an inherited `dict` member
/// (`Object.prototype` or one of its methods): not a schema, no `meta`.
static INHERITED_NODE: Value = Value::Null;

/// `Object.prototype` as the walker reads it: no own data properties.
fn object_prototype() -> &'static Value {
    static PROTOTYPE: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    PROTOTYPE.get_or_init(|| Value::Object(Map::new()))
}

impl Walker {
    fn new(audience: Audience) -> Self {
        Self {
            audience,
            positions: IndexMap::new(),
            missing_slots: HashSet::new(),
        }
    }

    fn child(
        &mut self,
        node: Option<&Value>,
        value: Option<&Value>,
        path: &mut Vec<String>,
        key: &str,
    ) -> Option<Value> {
        path.push(key.to_owned());
        let value = if self.missing_slots.contains(path) {
            None
        } else {
            value
        };
        let stripped = self.walk(node, value, path);
        path.pop();
        stripped
    }

    fn walk(
        &mut self,
        node: Option<&Value>,
        value: Option<&Value>,
        path: &mut Vec<String>,
    ) -> Option<Value> {
        let Some(node) = node else {
            return value.cloned();
        };
        if node["meta"]["role"].as_str() == Some(SECRET_ROLE) {
            if self.audience == Audience::Settings {
                *self.positions.entry(path.clone()).or_default() |= value.is_some();
            }
            return None;
        }
        let kind = node["type"].as_str().unwrap_or("");
        let shape = match self.audience {
            Audience::Settings => form_shape(kind),
            Audience::Module if value.is_none() => return None,
            Audience::Module => module_shape(kind),
        };
        match shape {
            Shape::Object => {
                let source = value.and_then(Value::as_object);
                if self.audience == Audience::Module && source.is_none() {
                    return value.cloned();
                }
                let fields = node["dict"].as_object();
                let mut result = Map::new();
                if let Some(source) = source {
                    for (key, entry) in ordered_fields(source) {
                        if !fields.is_some_and(|f| f.contains_key(key))
                            && !crate::plugin_config::inherits(key)
                        {
                            result.insert(key.clone(), entry.clone());
                        }
                    }
                }
                if let Some(fields) = fields {
                    for (key, child) in ordered_fields(fields) {
                        let own = source.and_then(|o| o.get(key));
                        // `source?.[key]` also reads an inherited `Object.prototype` member.
                        // A method passes through every shape as itself (a stand-in null
                        // here) and a secret counts it as set; `__proto__` reads
                        // `Object.prototype`, whose own `__proto__` is null. The result is
                        // never an own data property of the rebuilt object.
                        let inherited = own.is_none()
                            && source.is_some()
                            && self.audience == Audience::Settings
                            && crate::plugin_config::inherits(key);
                        if inherited {
                            let at_prototype =
                                value.is_some_and(|v| std::ptr::eq(v, object_prototype()));
                            let read = if key == "__proto__" && !at_prototype {
                                object_prototype()
                            } else {
                                &INHERITED_STAND_IN
                            };
                            self.child(Some(child), Some(read), path, key);
                            continue;
                        }
                        if let Some(clean) = self.child(Some(child), own, path, key) {
                            if key != "__proto__" {
                                result.insert(key.clone(), clean);
                            }
                        }
                    }
                }
                if source.is_none() && result.is_empty() {
                    value.cloned()
                } else {
                    Some(Value::Object(result))
                }
            }
            Shape::Dict => {
                let Some(map) = value.and_then(Value::as_object) else {
                    return value.cloned();
                };
                let mut result = Map::new();
                for (key, entry) in ordered_fields(map) {
                    if let Some(clean) = self.child(node.get("inner"), Some(entry), path, key) {
                        if key != "__proto__" {
                            result.insert(key.clone(), clean);
                        }
                    }
                }
                Some(Value::Object(result))
            }
            Shape::Array => {
                let Some(array) = value.and_then(Value::as_array) else {
                    return value.cloned();
                };
                let mut result = Vec::with_capacity(array.len());
                for (index, entry) in array.iter().enumerate() {
                    let key = index.to_string();
                    if let Some(clean) = self.child(node.get("inner"), Some(entry), path, &key) {
                        result.push(clean);
                    } else if self.audience == Audience::Settings {
                        path.push(key);
                        self.missing_slots.insert(path.clone());
                        path.pop();
                        result.push(Value::Null);
                    }
                }
                Some(Value::Array(result))
            }
            Shape::Sequence => {
                let mut current = value.cloned();
                if let Some(arms) = node["list"].as_array() {
                    for arm in arms {
                        current = self.walk(Some(arm), current.as_ref(), path);
                    }
                }
                current
            }
            Shape::Inner => self.walk(node.get("inner"), value, path),
            Shape::Leaf => value.cloned(),
        }
    }
}

/// Record a secret's configured state and omit its value. Missing and null
/// produce different configured-state bits, including for an empty root path.
pub fn redact(schema: &Value, value: Option<&Value>) -> Redacted {
    let mut walker = Walker::new(Audience::Settings);
    let value = walker.walk(Some(schema), value, &mut Vec::new());
    let secrets = walker
        .positions
        .into_iter()
        .map(|(path, set)| SecretPosition { path, set })
        .collect();
    Redacted { value, secrets }
}

pub(crate) fn published_value(schema: &Value, value: &Value) -> Option<Value> {
    Walker::new(Audience::Module).walk(Some(schema), Some(value), &mut Vec::new())
}

fn plain_schema(schema: &Value) -> Value {
    let mut plain = schema.clone();
    if let Some(meta) = plain.get_mut("meta").and_then(Value::as_object_mut) {
        meta.shift_remove("volatile");
        if meta.get("role").and_then(Value::as_str) == Some(SECRET_ROLE) {
            meta.shift_remove("required");
            meta.shift_remove("default");
        } else if let Some(default) = meta.get("default") {
            match redact(schema, Some(default)).value {
                Some(clean) => {
                    meta.insert("default".into(), clean);
                }
                None => {
                    meta.shift_remove("default");
                }
            }
        }
    }
    if let Some(fields) = plain.get_mut("dict").and_then(Value::as_object_mut) {
        for child in fields.values_mut() {
            *child = plain_schema(child);
        }
    }
    if let Some(child) = plain.get_mut("inner") {
        *child = plain_schema(child);
    }
    if let Some(list) = plain.get_mut("list").and_then(Value::as_array_mut) {
        for child in list {
            *child = plain_schema(child);
        }
    }
    plain
}

pub fn volatile_form(schema: &Value) -> Option<Value> {
    if schema["meta"]["volatile"] == true {
        return Some(plain_schema(schema));
    }
    if schema["type"] != "object" {
        return None;
    }
    let fields = schema["dict"].as_object()?;
    let dict: Map<_, _> = ordered_fields(fields)
        .into_iter()
        .filter_map(|(key, node)| volatile_form(node).map(|field| (key.clone(), field)))
        .collect();
    (!dict.is_empty()).then(|| json!({"type":"object","dict":dict,"meta":{"default":{}}}))
}

/// `isVolatilePath`. A path step naming an `Object.prototype` member the schema's `dict` does
/// not own reads that member, which has no `meta`: the original throws there, and so does this.
pub fn is_volatile_path(schema: &Value, path: &[String]) -> Result<bool, String> {
    if schema["meta"]["volatile"] == true {
        return Ok(true);
    }
    let Some((head, rest)) = path.split_first() else {
        return Ok(false);
    };
    match schema["dict"].get(head) {
        Some(child) => is_volatile_path(child, rest),
        None if schema["dict"].is_object() && crate::plugin_config::inherits(head) => {
            Err("Cannot read properties of undefined (reading 'volatile')".into())
        }
        None => Ok(false),
    }
}

fn index_of(key: &str) -> Option<usize> {
    if key == "0" {
        return Some(0);
    }
    if key.starts_with('0') || !key.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    key.parse().ok()
}

pub fn project_form(schema: &Value, value: &Value) -> Value {
    // Own data always projects to a value.
    project_source(schema, Source::Data(value), None).unwrap_or(Value::Null)
}

/// `projectForm` keeping the functions an inherited member read reaches, each
/// as the string `marker`, so that `edit` can reject them where the original's
/// `cloneJsonShaped` does.
fn project_form_with_functions(schema: &Value, value: &Value, marker: &str) -> Value {
    project_source(schema, Source::Data(value), Some(marker)).unwrap_or(Value::Null)
}

/// `Array.prototype` methods: the functions a `Reflect.get` on an array reaches.
fn array_method(key: &str) -> bool {
    matches!(
        key,
        "at" | "concat"
            | "copyWithin"
            | "entries"
            | "every"
            | "fill"
            | "filter"
            | "find"
            | "findIndex"
            | "findLast"
            | "findLastIndex"
            | "flat"
            | "flatMap"
            | "forEach"
            | "includes"
            | "indexOf"
            | "join"
            | "keys"
            | "lastIndexOf"
            | "map"
            | "pop"
            | "push"
            | "reduce"
            | "reduceRight"
            | "reverse"
            | "shift"
            | "slice"
            | "some"
            | "sort"
            | "splice"
            | "toLocaleString"
            | "toReversed"
            | "toSorted"
            | "toSpliced"
            | "toString"
            | "unshift"
            | "values"
            | "with"
    )
}

/// A value reached by `Reflect.get`: own data, one of the two prototypes a
/// `__proto__` read reaches from JSON-shaped data, or an inherited method.
#[derive(Clone, Copy)]
enum Source<'a> {
    Data(&'a Value),
    /// `Array.prototype`: `length` 0, its own `__proto__` is `Object.prototype`.
    ArrayPrototype,
    /// `Object.prototype`: no data properties, its `__proto__` is `null`.
    ObjectPrototype,
    /// An array's `length`.
    Length(usize),
    /// An inherited method (`constructor`, `toString`, `map`, ...): a function.
    Function,
}

impl<'a> Source<'a> {
    fn get(self, key: &str) -> Option<Source<'a>> {
        let inherited = crate::plugin_config::inherits;
        match self {
            Source::Data(value) => {
                if let Some(array) = value.as_array() {
                    return match key {
                        "length" => Some(Source::Length(array.len())),
                        "__proto__" => Some(Source::ArrayPrototype),
                        _ => match index_of(key) {
                            Some(index) => array.get(index).map(Source::Data),
                            None if array_method(key) || inherited(key) => Some(Source::Function),
                            None => None,
                        },
                    };
                }
                match value.as_object()?.get(key) {
                    None if key == "__proto__" => Some(Source::ObjectPrototype),
                    None if inherited(key) => Some(Source::Function),
                    own => own.map(Source::Data),
                }
            }
            Source::ArrayPrototype if key == "length" => Some(Source::Length(0)),
            Source::ArrayPrototype if key == "__proto__" => Some(Source::ObjectPrototype),
            Source::ArrayPrototype if array_method(key) || inherited(key) => Some(Source::Function),
            Source::ObjectPrototype if key == "__proto__" => Some(Source::Data(&Value::Null)),
            Source::ObjectPrototype if inherited(key) => Some(Source::Function),
            Source::ArrayPrototype
            | Source::ObjectPrototype
            | Source::Length(_)
            | Source::Function => None,
        }
    }

    /// The JSON value; a function is `marker`, or absent without one.
    fn value(self, marker: Option<&str>) -> Option<Value> {
        match self {
            Source::Data(value) => Some(value.clone()),
            Source::ArrayPrototype => Some(Value::Array(Vec::new())),
            Source::ObjectPrototype => Some(Value::Object(Map::new())),
            Source::Length(length) => Some(Value::from(length)),
            Source::Function => marker.map(Value::from),
        }
    }
}

/// `projectForm`. A field whose value is a function is kept as `marker` when
/// one is given, and dropped otherwise (as `JSON.stringify` drops it).
fn project_source(schema: &Value, source: Source<'_>, marker: Option<&str>) -> Option<Value> {
    let (container, expression) = match source {
        Source::Data(value) => (
            value.is_array() || value.is_object(),
            value
                .as_object()
                .is_some_and(|o| o.len() == 1 && o.get("__jsExpr").is_some_and(Value::is_string)),
        ),
        Source::ArrayPrototype | Source::ObjectPrototype => (true, false),
        Source::Length(_) | Source::Function => (false, false),
    };
    if schema["type"] != "object" || !container || expression {
        return source.value(marker);
    }
    let mut result = Map::new();
    if let Some(fields) = schema["dict"].as_object() {
        for (key, child) in ordered_fields(fields) {
            if let Some(entry) = source.get(key) {
                if let Some(projected) = project_source(child, entry, marker) {
                    result.insert(key.clone(), projected);
                }
            }
        }
    }
    Some(Value::Object(result))
}

/// `cloneJsonShaped`'s rejection of a function: the first `marker` in
/// property order, reported at its `$.a.b[0]` path.
fn reject_functions(value: &Value, marker: &str, path: &str) -> Result<(), String> {
    match value {
        Value::String(text) if text == marker => Err(format!("Config {path} contains a function")),
        Value::Array(items) => items.iter().enumerate().try_for_each(|(index, item)| {
            reject_functions(item, marker, &format!("{path}[{index}]"))
        }),
        Value::Object(map) => ordered_fields(map)
            .into_iter()
            .try_for_each(|(key, item)| reject_functions(item, marker, &format!("{path}.{key}"))),
        _ => Ok(()),
    }
}

#[derive(serde::Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum PathOp {
    Set { path: Vec<String>, value: Value },
    Unset { path: Vec<String> },
}

impl PathOp {
    fn path(&self) -> &[String] {
        match self {
            Self::Set { path, .. } | Self::Unset { path } => path,
        }
    }
}

// A field's schema default participates only when the raw value is missing.
fn edit_at(
    raw: Option<&Value>,
    node: Option<&Value>,
    path: &[String],
    replacement: Option<&Value>,
) -> Result<Option<Value>, String> {
    let Some((head, rest)) = path.split_first() else {
        return Ok(replacement.cloned());
    };
    // `input === undefined ? node?.meta.default : input`: an inherited member
    // standing in for a schema node has no `meta`.
    let value = match raw {
        Some(raw) => Some(raw),
        None if node.is_some_and(|s| std::ptr::eq(s, &INHERITED_NODE)) => {
            return Err("Cannot read properties of undefined (reading 'default')".into());
        }
        None => node.and_then(|s| s["meta"].get("default")),
    };
    if let Some(items) = value.and_then(Value::as_array) {
        let index = index_of(head)
            .filter(|&n| {
                n < items.len() || (n == items.len() && rest.is_empty() && replacement.is_some())
            })
            .ok_or_else(|| index_error(head))?;
        let mut result = items.clone();
        if rest.is_empty() && replacement.is_none() {
            result.remove(index);
        } else {
            let next = edit_at(
                items.get(index),
                node.and_then(|s| s.get("inner")),
                rest,
                replacement,
            )?
            .unwrap_or(Value::Null);
            if index == items.len() {
                result.push(next);
            } else {
                result[index] = next;
            }
        }
        return Ok(Some(Value::Array(result)));
    }
    let mut result = value
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    // `node?.dict?.[head] ?? node?.inner`: a `dict` without an own `head`
    // still yields an inherited `Object.prototype` member.
    let field = node.and_then(|s| match s.get("dict").and_then(Value::as_object) {
        Some(dict) => dict
            .get(head)
            .or_else(|| crate::plugin_config::inherits(head).then_some(&INHERITED_NODE))
            .or_else(|| s.get("inner")),
        None => s.get("inner"),
    });
    match edit_at(result.get(head), field, rest, replacement)? {
        Some(next) => {
            result.insert(head.clone(), next);
        }
        None => {
            result.shift_remove(head);
        }
    }
    Ok(Some(Value::Object(result)))
}

fn own_member(value: &Value, key: &str) -> Option<Value> {
    if let Some(array) = value.as_array() {
        if key == "length" {
            return Some(Value::from(array.len()));
        }
        return array.get(index_of(key)?).cloned();
    }
    value.as_object()?.get(key).cloned()
}

fn own_at(value: &Value, path: &[String]) -> Option<Value> {
    path.iter()
        .try_fold(value.clone(), |v, key| own_member(&v, key))
}

fn at(value: &Value, path: &[String]) -> Option<Value> {
    path.iter()
        .try_fold(Source::Data(value), |v, key| v.get(key))
        .and_then(|source| source.value(None))
}

pub fn merge_layers(under: &Value, over: &Value) -> Value {
    let (Some(base), Some(patch)) = (under.as_object(), over.as_object()) else {
        return over.clone();
    };
    let mut merged = base.clone();
    for (key, value) in ordered_fields(patch) {
        let next = merged
            .get(key)
            .map_or_else(|| value.clone(), |before| merge_layers(before, value));
        merged.insert(key.clone(), next);
    }
    Value::Object(merged)
}

fn strip_editable(
    schema: &Value,
    form: &Value,
    mut value: Map<String, Value>,
    path: &mut Vec<String>,
) -> Map<String, Value> {
    // Paths here are built from the form's own `dict` keys, which the schema owns, so
    // `is_volatile_path` cannot reach an inherited member and fail.
    let volatile = |path: &[String]| is_volatile_path(schema, path).unwrap_or(false);
    if volatile(path) {
        return Map::new();
    }
    if let Some(fields) = form["dict"].as_object() {
        for (key, child) in ordered_fields(fields) {
            path.push(key.clone());
            if volatile(path) {
                value.shift_remove(key);
            } else if let Some(entry) = value.get_mut(key).and_then(Value::as_object_mut) {
                *entry = strip_editable(schema, child, std::mem::take(entry), path);
            }
            path.pop();
        }
    }
    value
}

fn validate_fields(
    schema: &Value,
    form: &Value,
    map: &Map<String, Value>,
    path: &mut Vec<String>,
) -> Result<(), String> {
    for (key, child) in ordered_fields(map) {
        path.push(key.clone());
        if !is_volatile_path(schema, path)? {
            match (child.as_object(), form["dict"].get(key)) {
                (Some(map), Some(field)) => validate_fields(schema, field, map, path)?,
                _ => return Err(field_error(&path.join("."))),
            }
        }
        path.pop();
    }
    Ok(())
}

pub enum Edit<'a> {
    Update(&'a Value),
    Replace(&'a Value),
    Mutate(&'a [PathOp]),
}

// Read and edit only a detached snapshot while the profile editor owns the transaction.
pub fn edit(
    schema: &Value,
    ns: &str,
    raw: &Value,
    inherited: &Value,
    operation: Edit<'_>,
) -> Result<Value, String> {
    if matches!(operation, Edit::Update(v) | Edit::Replace(v) if !v.is_object()) {
        return Err("Config $ contains a non-plain root".into());
    }
    let form = volatile_form(schema).ok_or_else(|| no_live_fields(ns))?;
    // A projection can read an inherited method (a schema key such as
    // `constructor`): the original carries that function into the edit and
    // `cloneJsonShaped` rejects it if it survives. It is carried here as a
    // string no JSON input holds.
    let marker = format!("\u{0}function:{}", uuid::Uuid::new_v4());
    let current = project_form_with_functions(&form, raw, &marker);
    let base = project_form_with_functions(&form, inherited, &marker);
    let next = match operation {
        Edit::Update(patch) | Edit::Replace(patch) => {
            let layer = if matches!(operation, Edit::Update(_)) {
                &current
            } else {
                &base
            };
            merge_layers(layer, patch)
        }
        Edit::Mutate(ops) => mutate_fields(schema, current, &base, ops)?,
    };
    reject_functions(&next, &marker, "$")?;
    let map = next.as_object().ok_or(ROOT_ERROR)?;
    validate_fields(schema, &form, map, &mut Vec::new())?;
    let untouched = strip_editable(
        schema,
        &form,
        raw.as_object().cloned().ok_or(ROOT_ERROR)?,
        &mut Vec::new(),
    );
    Ok(merge_layers(&Value::Object(untouched), &next))
}

fn mutate_fields(
    schema: &Value,
    mut next: Value,
    base: &Value,
    ops: &[PathOp],
) -> Result<Value, String> {
    for op in ops {
        if !op.path().is_empty() && !is_volatile_path(schema, op.path())? {
            return Err(field_error(&op.path().join(".")));
        }
    }
    for op in ops {
        let path = op.path();
        let value = match op {
            PathOp::Set { value, .. } => Some(value.clone()),
            PathOp::Unset { .. } => {
                let parent = at(&next, &path[..path.len().saturating_sub(1)]);
                if parent.is_some_and(|p| p.is_array()) {
                    None
                } else {
                    // Pinned `member(node, key, true)`: own properties only, so an absent
                    // `__proto__` stays absent instead of reading `Object.prototype`.
                    own_at(base, path)
                }
            }
        };
        next = edit_at(Some(&next), Some(schema), path, value.as_ref())?
            .filter(Value::is_object)
            .ok_or(ROOT_ERROR)?;
    }
    Ok(next)
}
