//! The durable subagent-child descriptor
//! (packages/subagent/subagent/src/descriptor.ts): the versioned,
//! model-hidden `subagent/descriptor` session event that identifies every
//! session-backed subagent, including historical one-shot records.
use serde_json::{Map, Value};

/// The current descriptor format version.
pub const SUBAGENT_DESCRIPTOR_VERSION: u64 = 3;

/// A tool restriction recorded by a historical continuable descriptor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolFilter {
    pub allow: Option<Vec<String>>,
    pub deny: Option<Vec<String>>,
}

impl ToolFilter {
    pub fn to_json(&self) -> Value {
        let mut map = Map::new();
        if let Some(allow) = &self.allow {
            map.insert("allow".into(), allow.clone().into());
        }
        if let Some(deny) = &self.deny {
            map.insert("deny".into(), deny.clone().into());
        }
        Value::Object(map)
    }
}

/// `ContinuableSubagentDescriptorData`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ContinuableDescriptor {
    pub provider: String,
    pub label: String,
    pub agent_provider: Option<String>,
    pub agent_model: Option<String>,
    pub agent_reasoning_effort: Option<String>,
    pub persona: Option<String>,
    pub tool_filter: Option<ToolFilter>,
}

/// The supported durable subagent identity (`SubagentDescriptorData`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Descriptor {
    OneShot { provider: String, label: Option<String> },
    Continuable(ContinuableDescriptor),
}

impl Descriptor {
    /// The persisted payload, in the original's key order.
    pub fn to_json(&self) -> Value {
        let mut map = Map::new();
        map.insert("version".into(), SUBAGENT_DESCRIPTOR_VERSION.into());
        match self {
            Descriptor::OneShot { provider, label } => {
                map.insert("mode".into(), "one-shot".into());
                map.insert("provider".into(), provider.clone().into());
                if let Some(label) = label {
                    map.insert("label".into(), label.clone().into());
                }
            }
            Descriptor::Continuable(d) => {
                map.insert("mode".into(), "continuable".into());
                map.insert("provider".into(), d.provider.clone().into());
                map.insert("label".into(), d.label.clone().into());
                let optional = [
                    ("agentProvider", &d.agent_provider),
                    ("agentModel", &d.agent_model),
                    ("agentReasoningEffort", &d.agent_reasoning_effort),
                    ("persona", &d.persona),
                ];
                for (key, value) in optional {
                    if let Some(value) = value {
                        map.insert(key.into(), value.clone().into());
                    }
                }
                if let Some(filter) = &d.tool_filter {
                    map.insert("toolFilter".into(), filter.to_json());
                }
            }
        }
        Value::Object(map)
    }
}

const ONE_SHOT_KEYS: &[&str] = &["version", "mode", "provider", "label"];
const CONTINUABLE_KEYS: &[&str] = &[
    "version",
    "mode",
    "provider",
    "label",
    "agentProvider",
    "agentModel",
    "agentReasoningEffort",
    "persona",
    "toolFilter",
];

fn assert_known_keys(value: &Map<String, Value>, keys: &[&str], path: &str) -> Result<(), String> {
    match value.keys().find(|key| !keys.contains(&key.as_str())) {
        Some(unknown) => Err(format!(
            "persisted subagent descriptor {path} has unknown field \"{unknown}\""
        )),
        None => Ok(()),
    }
}

fn optional_string(value: &Map<String, Value>, key: &str) -> Result<Option<String>, String> {
    match value.get(key) {
        None => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(format!("persisted subagent descriptor {key} must be a string")),
    }
}

fn optional_string_array(value: &Map<String, Value>, key: &str) -> Result<Option<Vec<String>>, String> {
    let error = || format!("persisted subagent descriptor toolFilter.{key} must be an array of strings");
    match value.get(key) {
        None => Ok(None),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| item.as_str().map(str::to_owned).ok_or_else(error))
            .collect::<Result<Vec<_>, _>>()
            .map(Some),
        Some(_) => Err(error()),
    }
}

fn parse_tool_filter(value: &Value) -> Result<ToolFilter, String> {
    let Value::Object(value) = value else {
        return Err("persisted subagent descriptor toolFilter must be an object".into());
    };
    assert_known_keys(value, &["allow", "deny"], "toolFilter")?;
    let allow = optional_string_array(value, "allow")?;
    let deny = optional_string_array(value, "deny")?;
    if allow.is_none() && deny.is_none() {
        return Err("persisted subagent descriptor toolFilter must declare allow and/or deny".into());
    }
    Ok(ToolFilter { allow, deny })
}

/// Validate one persisted descriptor payload; `Ok(None)` for another version.
pub fn parse_subagent_descriptor(value: &Value) -> Result<Option<Descriptor>, String> {
    let Value::Object(value) = value else {
        return Err("persisted subagent descriptor payload must be an object".into());
    };
    let Some(version) = value.get("version").and_then(Value::as_f64) else {
        return Err("persisted subagent descriptor version must be a number".into());
    };
    if version != SUBAGENT_DESCRIPTOR_VERSION as f64 {
        return Ok(None);
    }
    let mode = match value.get("mode").and_then(Value::as_str) {
        Some(mode @ ("one-shot" | "continuable")) => mode,
        _ => return Err("persisted subagent descriptor mode must be \"one-shot\" or \"continuable\"".into()),
    };
    assert_known_keys(
        value,
        if mode == "one-shot" { ONE_SHOT_KEYS } else { CONTINUABLE_KEYS },
        "payload",
    )?;
    let Some(provider) = value.get("provider").and_then(Value::as_str) else {
        return Err("persisted subagent descriptor provider must be a string".into());
    };
    let provider = provider.to_owned();
    if mode == "one-shot" {
        let label = optional_string(value, "label")?;
        return Ok(Some(Descriptor::OneShot { provider, label }));
    }
    let Some(label) = value.get("label").and_then(Value::as_str) else {
        return Err("persisted subagent descriptor label must be a string".into());
    };
    let agent_provider = optional_string(value, "agentProvider")?;
    let agent_model = optional_string(value, "agentModel")?;
    let agent_reasoning_effort = optional_string(value, "agentReasoningEffort")?;
    let persona = optional_string(value, "persona")?;
    let tool_filter = value.get("toolFilter").map(parse_tool_filter).transpose()?;
    Ok(Some(Descriptor::Continuable(ContinuableDescriptor {
        provider,
        label: label.to_owned(),
        agent_provider,
        agent_model,
        agent_reasoning_effort,
        persona,
        tool_filter,
    })))
}

/// `snapshotSubagentDescriptor({ mode: 'continuable', provider, label })`.
pub fn snapshot_subagent_descriptor(provider: &str, label: &str) -> Descriptor {
    Descriptor::Continuable(ContinuableDescriptor {
        provider: provider.to_owned(),
        label: label.to_owned(),
        ..ContinuableDescriptor::default()
    })
}

/// Fold a persisted child log to its supported descriptor: the first
/// `subagent/descriptor` event is authoritative.
pub fn fold_subagent_descriptor<'a>(
    events: impl IntoIterator<Item = &'a Value>,
) -> Result<Option<Descriptor>, String> {
    match events.into_iter().find(|event| event["type"] == "subagent/descriptor") {
        None => Ok(None),
        Some(event) => parse_subagent_descriptor(&event["data"]),
    }
}
