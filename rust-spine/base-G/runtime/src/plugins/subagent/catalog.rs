//! Parent-owned durable subagent catalog events and their projection
//! (packages/subagent/subagent/src/catalog.ts).
//!
//! The original keeps the facts in a chunked list for checkpointing; the
//! Rust registry has no persisted checkpoints yet, so the state is the
//! validated facts in event order.
use super::names::is_agent_name;
use crate::plugin_host::registries::projections::ProjectionDefinition;
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;

/// Catalog payload version emitted by local and external child creation.
pub const SUBAGENT_CATALOG_VERSION: u64 = 3;

/// Host fold state for one parent catalog (`SubagentCatalogState`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubagentCatalogState {
    pub inherited_event_count: u64,
    /// Validated catalog payloads in event order, in the schema's key order.
    pub facts: Vec<Value>,
    /// The first own fact the schema rejected; the original's fold throws
    /// there, so every read of this catalog fails.
    pub invalid: Option<String>,
}

impl SubagentCatalogState {
    /// Current direct-child rows in parent catalog event order (`wire.view`).
    pub fn entries(&self) -> Result<Vec<Value>, String> {
        if let Some(error) = &self.invalid {
            return Err(error.clone());
        }
        Ok(self.facts.iter().map(entry_of).collect())
    }
}

fn entry_of(fact: &Value) -> Value {
    let mut map = Map::new();
    map.insert("id".into(), fact["childId"].clone());
    map.insert("createdAt".into(), fact["childCreatedAt"].clone());
    if let Value::Object(fields) = fact {
        for (key, value) in fields {
            if !matches!(key.as_str(), "version" | "childId" | "childCreatedAt") {
                map.insert(key.clone(), value.clone());
            }
        }
    }
    Value::Object(map)
}

/// One arm of the catalog event union.
struct Arm {
    versions: &'static [u64],
    mode: &'static str,
    /// `Some(true)` required, `Some(false)` optional, `None` absent.
    label: Option<bool>,
    named: bool,
}

const ARMS: &[Arm] = &[
    Arm { versions: &[0, 1], mode: "one-shot", label: Some(false), named: false },
    Arm { versions: &[2], mode: "external", label: Some(false), named: false },
    Arm { versions: &[0, 1], mode: "continuable", label: Some(true), named: false },
    Arm { versions: &[1], mode: "unknown", label: Some(false), named: false },
    Arm { versions: &[3], mode: "continuable", label: Some(true), named: true },
    Arm { versions: &[3], mode: "external", label: Some(false), named: true },
];

fn non_negative_int(value: &Value) -> bool {
    value.as_f64().is_some_and(|n| {
        n.is_finite() && n.fract() == 0.0 && n >= 0.0 && n <= super::depth::MAX_SAFE_INTEGER
    })
}

/// Parse one arm; the output keeps the schema's key order.
fn parse_arm(arm: &Arm, data: &Map<String, Value>) -> Option<Value> {
    let mut allowed = vec!["version", "childId", "childCreatedAt", "mode", "label"];
    if arm.named {
        allowed.push("name");
    }
    if data.keys().any(|key| !allowed.contains(&key.as_str())) {
        return None;
    }
    let version = data.get("version")?.as_f64()?;
    if !arm.versions.iter().any(|v| *v as f64 == version) {
        return None;
    }
    let child_id = data.get("childId")?.as_str()?;
    let created = data.get("childCreatedAt")?;
    if !non_negative_int(created) || data.get("mode")?.as_str()? != arm.mode {
        return None;
    }
    let label = match (data.get("label"), arm.label) {
        (Some(Value::String(label)), _) => Some(label.clone()),
        (Some(_), _) | (None, Some(true)) => return None,
        (None, _) => None,
    };
    let name = if arm.named {
        let name = data.get("name")?.as_str()?;
        if !is_agent_name(name) {
            return None;
        }
        Some(name.to_owned())
    } else {
        None
    };
    let mut out = Map::new();
    out.insert("version".into(), data["version"].clone());
    out.insert("childId".into(), child_id.into());
    out.insert("childCreatedAt".into(), created.clone());
    out.insert("mode".into(), arm.mode.into());
    if let Some(label) = label {
        out.insert("label".into(), label.into());
    }
    if let Some(name) = name {
        out.insert("name".into(), name.into());
    }
    Some(Value::Object(out))
}

/// Validate one `subagent/catalog` payload against the versioned union.
pub fn parse_catalog_event(data: &Value) -> Result<Value, String> {
    let Value::Object(fields) = data else {
        return Err(format!("invalid subagent/catalog payload: {data}"));
    };
    ARMS.iter()
        .find_map(|arm| parse_arm(arm, fields))
        .ok_or_else(|| format!("invalid subagent/catalog payload: {data}"))
}

/// `subagentCatalogProjectionDefinition`: own `subagent/catalog` facts.
pub struct SubagentCatalogProjection;

impl ProjectionDefinition for SubagentCatalogProjection {
    type State = SubagentCatalogState;
    fn key(&self) -> &'static str {
        "subagentCatalog"
    }
    fn state_version(&self) -> u32 {
        6
    }
    fn init(&self, _header: &Value, inherited: u64) -> SubagentCatalogState {
        SubagentCatalogState {
            inherited_event_count: inherited,
            ..SubagentCatalogState::default()
        }
    }
    fn apply(&self, state: &mut SubagentCatalogState, event: &Value) {
        if event["type"] != "subagent/catalog"
            || event["seq"].as_u64().unwrap_or(0) < state.inherited_event_count
            || state.invalid.is_some()
        {
            return;
        }
        match parse_catalog_event(&event["data"]) {
            Ok(fact) => state.facts.push(fact),
            Err(error) => state.invalid = Some(error),
        }
    }
}

/// The `subagent/catalog` payload a parent appends for an established
/// local child (`establishCatalogChild`).
pub fn local_catalog_fact(child_id: &str, child_created_at: u64, label: &str, name: &str) -> Value {
    json!({
        "version": SUBAGENT_CATALOG_VERSION,
        "childId": child_id,
        "childCreatedAt": child_created_at,
        "mode": "continuable",
        "label": label,
        "name": name,
    })
}

/// The payload recording an external execution
/// (`establishExternalCatalogChild`), stamped with the current time.
pub fn external_catalog_fact(child_id: &str, label: &str, name: &str) -> Value {
    json!({
        "version": SUBAGENT_CATALOG_VERSION,
        "childId": child_id,
        "childCreatedAt": crate::plugins::now_ms(),
        "mode": "external",
        "label": label,
        "name": name,
    })
}

/// Names recorded in one parent's catalog (`catalogNames`).
pub fn catalog_names(entries: &[Value]) -> BTreeSet<String> {
    entries
        .iter()
        .filter_map(|entry| entry.get("name").and_then(Value::as_str))
        .map(str::to_owned)
        .collect()
}
