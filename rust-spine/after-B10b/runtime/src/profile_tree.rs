use crate::profile_condition::Frame;
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};

type Row = Map<String, Value>;
type Positions = HashMap<String, Vec<usize>>;

pub(crate) fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null | Value::Bool(false)) => false,
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Number(n)) => n.as_f64() != Some(0.0),
        _ => true,
    }
}
fn children(row: &Value) -> Option<&Vec<Value>> {
    truthy(row.get("group"))
        .then(|| row.get("config")?.as_array())
        .flatten()
}

fn visit(list: &[Value], prefix: &mut Vec<usize>, f: &mut impl FnMut(&Value, &[usize])) {
    for (i, row) in list.iter().enumerate() {
        prefix.push(i);
        f(row, prefix);
        if let Some(group) = children(row) {
            visit(group, prefix, f);
        }
        prefix.pop();
    }
}

fn at_mut<'a>(rows: &'a mut [Value], path: &[usize]) -> Option<&'a mut Value> {
    let (&first, tail) = path.split_first()?;
    let row = rows.get_mut(first)?;
    if tail.is_empty() {
        Some(row)
    } else {
        at_mut(row.get_mut("config")?.as_array_mut()?, tail)
    }
}

fn index_rows(positions: &mut Positions, rows: &[Value], prefix: &[usize], base: usize) {
    visit(rows, &mut prefix.to_vec(), &mut |row, path| {
        if let Some(id) = row
            .get("id")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        {
            let mut path = path.to_vec();
            path[prefix.len()] += base;
            positions.insert(id.into(), path);
        }
    });
}

fn id_from_fraction(bits: u64) -> String {
    // A 53-bit binary fraction has an exact hexadecimal representation.
    // Number#toString(16) omits trailing zeroes before the Include slices it.
    let digits = format!("{:014x}", bits << 3);
    digits.trim_end_matches('0').chars()
        .take(crate::startup_entry_audit::INSERT_ID_DIGITS).collect()
}

fn random_id() -> String {
    // The low 53 UUIDv4 bits are outside its fixed version and variant fields.
    let fraction = uuid::Uuid::new_v4().as_u128() as u64 & ((1 << 53) - 1);
    id_from_fraction(fraction)
}

fn ensure_ids(
    list: &mut [Value],
    used: &mut impl FnMut(&str) -> bool,
    draw: &mut impl FnMut() -> String,
) -> Result<(), String> {
    for item in list {
        let row = item.as_object_mut().ok_or("group child must be a mapping")?;
        if !truthy(row.get("id")) {
            let mut id = draw();
            while used(&id) {
                id = draw();
            }
            row.insert("id".into(), Value::String(id));
        }
        if truthy(row.get("group")) {
            if let Some(group) = row.get_mut("config").and_then(Value::as_array_mut) {
                ensure_ids(group, used, draw)?;
            }
        }
    }
    Ok(())
}

pub(crate) struct Tree {
    rows: Vec<Value>,
    positions: Positions,
    pub warnings: Vec<String>,
    pub(crate) editor_root: crate::profile_recomposition::EditorRoot,
}

impl Tree {
    pub fn compose<'a>(patches: impl Iterator<Item = &'a Row>) -> Result<Self, String> {
        let mut tree = Self {
            rows: Vec::new(),
            positions: HashMap::new(),
            warnings: Vec::new(),
            editor_root: Default::default(),
        };
        for patch in patches {
            tree.apply(patch)?;
        }
        Ok(tree)
    }

    pub(crate) fn apply(&mut self, patch: &Row) -> Result<(), String> {
        let id = patch
            .get("id")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty());
        let target = id.and_then(|id| self.positions.get(id)).cloned();
        let display =
            |value: Option<&Value>| value.map_or_else(|| "undefined".to_owned(), Value::to_string);
        if truthy(patch.get("insert")) {
            if truthy(patch.get("id")) && target.is_none() {
                self.warnings.push(format!(
                    "patch insert: entry {} not found",
                    display(patch.get("id"))
                ));
                return Ok(());
            }
            let insert = patch["insert"]
                .as_array()
                .ok_or("patch insert must be an array")?;
            let prefix = target.as_deref().unwrap_or(&[]);
            let list = if let Some(path) = target.as_deref() {
                let row = at_mut(&mut self.rows, path).ok_or("invalid patch target")?;
                if !truthy(row.get("group")) {
                    self.warnings.push(format!(
                        "patch insert: entry {} is not a group",
                        display(patch.get("id"))
                    ));
                    return Ok(());
                }
                if !row["config"].is_array() {
                    row["config"] = Value::Array(Vec::new());
                }
                row["config"].as_array_mut().expect("group list")
            } else {
                &mut self.rows
            };
            index_rows(&mut self.positions, insert, prefix, list.len());
            list.extend(insert.iter().cloned());
            return Ok(());
        }
        let Some(path) = target else {
            self.warnings.push(if truthy(patch.get("id")) {
                format!("patch: entry {} not found", display(patch.get("id")))
            } else {
                "patch: id is required for non-insert patches".into()
            });
            return Ok(());
        };
        let row = at_mut(&mut self.rows, &path).ok_or("invalid patch target")?;
        if truthy(patch.get("name")) && patch.get("name") != row.get("name") {
            self.warnings.push(format!(
                "patch: name mismatch for {} (expected {}, got {}), skipping",
                display(patch.get("id")),
                display(row.get("name")),
                display(patch.get("name"))
            ));
            return Ok(());
        }
        if patch.contains_key("config") {
            if let Some(previous) = children(row) {
                visit(previous, &mut Vec::new(), &mut |item, _| {
                    if let Some(id) = item.get("id").and_then(Value::as_str) {
                        self.positions.remove(id);
                    }
                });
            }
        }
        for (key, value) in patch {
            if !matches!(key.as_str(), "id" | "insert" | "name") {
                row[key] = value.clone();
            }
        }
        if patch.contains_key("config") {
            if truthy(row.get("group")) {
                if let Some(group) = row.get_mut("config").and_then(Value::as_array_mut) {
                    ensure_ids(group, &mut |id| self.positions.contains_key(id), &mut random_id)?;
                }
            }
            if let Some(group) = children(row) {
                index_rows(&mut self.positions, group, &path, 0);
            }
        }
        Ok(())
    }

    /// The root Include prepares insertion IDs before assigning anonymous file
    /// entries, then mounts the file followed by the prepared insertion.
    pub(crate) fn mount_root(&mut self, mut file_rows: Vec<Value>) -> Result<(), String> {
        ensure_ids(&mut self.rows, &mut |_| false, &mut random_id)?;
        let mut used = HashSet::new();
        for rows in [&file_rows, &self.rows] {
            visit(rows, &mut Vec::new(), &mut |row, _| {
                if let Some(id) = row["id"].as_str() {
                    used.insert(id.to_owned());
                }
            });
        }
        ensure_ids(&mut file_rows, &mut |id| !used.insert(id.to_owned()), &mut random_id)?;
        self.editor_root.file_rows.clone_from(&file_rows);
        file_rows.append(&mut self.rows);
        self.rows = file_rows;
        self.positions.clear();
        index_rows(&mut self.positions, &self.rows, &[], 0);
        Ok(())
    }

    pub(crate) fn rows(&self) -> &[Value] {
        &self.rows
    }

    pub(crate) fn remove_rejected(&mut self, removed: &std::collections::HashSet<Vec<usize>>) {
        if removed.is_empty() { return; }
        let ancestors: std::collections::HashSet<&[usize]> = removed.iter()
            .flat_map(|path| (1..path.len()).map(move |length| &path[..length])).collect();
        fn retain(rows: &mut Vec<Value>, path: &mut Vec<usize>, removed: &std::collections::HashSet<Vec<usize>>, ancestors: &std::collections::HashSet<&[usize]>) {
            let mut i = 0;
            rows.retain_mut(|row| {
                path.push(i);
                i += 1;
                let keep = !removed.contains(path);
                if keep && ancestors.contains(path.as_slice()) {
                    if let Some(children) = row.get_mut("config").and_then(Value::as_array_mut) {
                        retain(children, path, removed, ancestors);
                    }
                }
                path.pop();
                keep
            });
        }
        retain(&mut self.rows, &mut Vec::new(), removed, &ancestors);
        self.positions.clear();
        index_rows(&mut self.positions, &self.rows, &[], 0);
    }

    pub(crate) fn rows_mut(&mut self) -> &mut [Value] {
        &mut self.rows
    }

    pub(crate) fn with_entries(rows: Vec<Value>, patches: Option<&Value>) -> Result<Self, String> {
        let mut positions = HashMap::new();
        index_rows(&mut positions, &rows, &[], 0);
        let mut tree = Self {
            rows,
            positions,
            warnings: Vec::new(),
            editor_root: Default::default(),
        };
        if let Some(patches) = patches.filter(|v| !v.is_null()) {
            for patch in patches
                .as_array()
                .ok_or("include patches must be an array")?
            {
                tree.apply(patch.as_object().ok_or("include patch must be a mapping")?)?;
            }
        }
        Ok(tree)
    }

    pub fn service_config(&self, name: &str) -> Result<Option<&Value>, String> {
        self.service_config_for_entry(name, None)
    }

    pub fn service_config_for_entry(&self, name: &str, id: Option<&str>) -> Result<Option<&Value>, String> {
        self.service_row(name, id).map(|row| row.map(|row| &row["config"]))
    }

    pub(crate) fn service_row(&self, name: &str, id: Option<&str>) -> Result<Option<&Value>, String> {
        fn walk<'a>(
            list: &'a [Value],
            name: &str,
            id: Option<&str>,
            parent: &Frame<'_>,
        ) -> Result<Option<&'a Value>, String> {
            let mut unresolved = false;
            for row in list {
                let frame = parent.child(row);
                let disabled = frame.disabled();
                if disabled == Some(true) { continue; }
                if row.get("name").and_then(Value::as_str) == Some(name)
                    && id.is_none_or(|wanted| row.get("id").and_then(Value::as_str) == Some(wanted)) {
                    if disabled == Some(false) {
                        return Ok(Some(row));
                    }
                    unresolved = true;
                }
                if let Some(group) = children(row) {
                    match walk(group, name, id, &frame) {
                        Ok(Some(config)) => return Ok(Some(config)),
                        Err(_) => unresolved = true,
                        Ok(None) => {}
                    }
                }
            }
            if unresolved {
                Err(format!(
                    "{name} has a configuration expression that requires the plugin loader"
                ))
            } else {
                Ok(None)
            }
        }
        walk(&self.rows, name, id, &Frame::desktop())
    }
    /// This adapter has no dynamic Cordis interception layer. If an active
    /// external plugin or service remapping could own a read, defer to the
    /// original renderer's byte path until that provider has a native adapter.
    pub(crate) fn supports_native_file_scope(&self) -> bool {
        self.supports_native_document_scope(None)
    }

    pub(crate) fn supports_native_document_scope(&self, service: Option<(&str, &str)>) -> bool {
        fn walk(rows: &[Value], seen: &mut std::collections::HashSet<String>, service: Option<(&str, &str)>) -> bool {
            for row in rows {
                let flag = row.get("disabled");
                if flag.is_some_and(|x| x.get("__jsExpr").is_none()) && truthy(flag) {
                    continue;
                }
                for key in ["isolate", "intercept"] {
                    if let Some(value) = row.get(key).filter(|v| truthy(Some(v))) {
                        let Some(map) = value.as_object() else {
                            return false;
                        };
                        if map.keys().any(|name| {
                            service.is_some_and(|(key, _)| name == key) || matches!(
                                name.as_str(),
                                "__jsExpr"
                                    | "fs"
                                    | "workspaceFiles"
                                    | "sessions"
                                    | "sessionPersistence"
                                    | "sessionProjectionCache"
                                    | "sessionProjections"
                                    | "sandboxPolicy"
                                    | "workingDirectory"
                                    | "systemPrompt"
                                    | "typert"
                            )
                        }) {
                            return false;
                        }
                    }
                }
                if let Some(group) = children(row) {
                    if !walk(group, seen, service) {
                        return false;
                    }
                }
                let Some(name) = row["name"].as_str() else {
                    if row.get("name").is_some_and(|n| !n.is_null()) {
                        return false;
                    }
                    continue;
                };
                // Includes can replace the filesystem with a provider resolved only by the loader.
                if matches!(
                    name,
                    "cordis:include" | "@deepseek-ai/cordis-plugin-include"
                ) {
                    return false;
                }
                if name == "cordis:group" || (children(row).is_some() && name == "cordis:import") {
                    continue;
                }
                let mut pieces = name.split('/');
                let first = pieces.next().unwrap_or_default();
                let bare = if first.starts_with('@') {
                    format!("{first}/{}", pieces.next().unwrap_or_default())
                } else {
                    first.to_owned()
                };
                if !crate::package_resources::CATALOG
                    .packages
                    .get(&bare)
                    .is_some_and(|p| p.installed)
                {
                    return false;
                }
                if (service.is_some_and(|(_, provider)| name == provider) || matches!(
                    name,
                    "@deepseek-ai/dsh-fs-local"
                        | "@deepseek-ai/dsh-fs-sandbox"
                        | "@deepseek-ai/dsh-fs-ssh"
                        | "@deepseek-ai/dsh-api-workspace-files"
                        | "@deepseek-ai/dsh-sandbox-policy"
                )) && !seen.insert(name.to_owned())
                {
                    return false;
                }
            }
            true
        }
        walk(&self.rows, &mut std::collections::HashSet::new(), service)
    }

    pub fn has_service(&self, name: &str) -> Result<bool, String> {
        Ok(self.service_config(name)?.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn insert_ids_match_hex_fraction_slicing_and_retry_only_existing_store_ids() {
        assert_eq!(id_from_fraction(0), "");
        assert_eq!(id_from_fraction(1 << 52), "8");
        assert_eq!(id_from_fraction(1), "00000000");
        assert_eq!(id_from_fraction((1 << 53) - 1), "ffffffff");
        let mut rows = serde_json::json!([
            {"id":"existing","group":true,"config":[{"id":false},{"id":null},{"id":"named"}]},
            {"id":"","config":[{"name":"data"}]}
        ]);
        let mut draws = ["busy", "new", "new", "tail"].into_iter();
        ensure_ids(rows.as_array_mut().unwrap(), &mut |id| id == "busy", &mut || draws.next().unwrap().into()).unwrap();
        assert_eq!(rows, serde_json::json!([
            {"id":"existing","group":true,"config":[{"id":"new"},{"id":"new"},{"id":"named"}]},
            {"id":"tail","config":[{"name":"data"}]}
        ]));
        assert!(draws.next().is_none());
    }

    #[test]
    fn ordered_group_replacement_removes_old_targets() {
        let input = r#"[{"insert":[{"id":"g","group":true,"config":[{"id":"a","name":"A"}]}]},
          {"id":"g","config":[{"id":"b","name":"B"}]},{"id":"a","disabled":true},
          {"id":"g","insert":[{"id":"c","name":"C"}]},{"id":"c","name":"wrong","disabled":true},
          {"id":"b","disabled":true}]"#;
        let patches: Vec<Row> = serde_json::from_str(input).unwrap();
        let tree = Tree::compose(patches.iter()).unwrap();
        assert_eq!(tree.warnings.len(), 2);
        assert!(!tree.has_service("A").unwrap() && !tree.has_service("B").unwrap());
        assert!(tree.has_service("C").unwrap());
    }
}
