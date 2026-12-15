//! Device shortcut preference format and conflict rules shared by the desktop shell.
use crate::shortcut_contract as contract;
use indexmap::{IndexMap, IndexSet};
use serde::Serialize;
use serde_json::Value;
use contract::COMMAND;

#[derive(Clone, Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Binding {
    pub code: String,
    pub modifiers: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub second_code: Option<String>,
}

#[derive(Clone, Eq, PartialEq, Hash, Debug)]
pub struct PhysicalBinding {
    first: usize,
    second: Option<usize>,
    modifiers: u8,
}

impl PhysicalBinding {
    pub fn code(&self) -> &'static str {
        contract::KEYS[self.first]
    }
    pub fn second_code(&self) -> Option<&'static str> {
        self.second.map(|i| contract::KEYS[i])
    }
    fn overlaps(&self, other: &Self) -> bool {
        if self.modifiers != other.modifiers {
            return false;
        }
        if self.second.is_some() && other.second.is_some() {
            return self == other;
        }
        self.first == other.first
            || Some(self.first) == other.second
            || self.second == Some(other.first)
    }
    fn issue(&self, profile: usize) -> Option<&'static str> {
        let row = contract::TABLES[profile][self.first][usize::from(self.second.is_some())];
        let reason = contract::ROWS[row as usize][self.modifiers as usize];
        (reason != 0).then(|| contract::REASONS[reason as usize])
    }
    pub fn from_input(code: &str, second: Option<&str>, modifiers: u8) -> Option<Self> {
        if modifiers > 15 {
            return None;
        }
        let mut first = contract::KEYS.binary_search(&code).ok()?;
        let mut pair = None;
        if let Some(next) = second {
            let i = contract::KEYS.binary_search(&next).ok()?;
            if i == first {
                return None;
            }
            pair = Some(first.max(i));
            first = first.min(i);
        }
        Some(Self {
            first,
            second: pair,
            modifiers,
        })
    }
}

fn parse_binding(input: &Value) -> Result<Option<Binding>, String> {
    if input.is_null() {
        return Ok(None);
    }
    let obj = input.as_object().ok_or("Invalid shortcut binding")?;
    if obj
        .keys()
        .any(|k| !matches!(k.as_str(), "code" | "modifiers" | "secondCode"))
    {
        return Err("Invalid shortcut binding".into());
    }
    let code = input["code"].as_str().ok_or("Invalid shortcut binding")?;
    let second_code = obj
        .get("secondCode")
        .map(|v| v.as_str().ok_or("Invalid shortcut binding"))
        .transpose()?;
    let mut modifiers = Vec::new();
    for item in input["modifiers"]
        .as_array()
        .ok_or("Invalid shortcut binding")?
    {
        let modifier = item.as_str().ok_or("Invalid shortcut binding")?;
        if modifier != "primary" && !contract::MODIFIERS.contains(&modifier) {
            return Err("Invalid shortcut binding".into());
        }
        modifiers.push(modifier.to_owned());
    }
    for key in std::iter::once(code).chain(second_code) {
        if contract::KEYS.binary_search(&key).is_err() {
            return Err(format!("Unsupported shortcut code: {key}"));
        }
    }
    if Some(code) == second_code {
        return Err("Shortcut keys must be distinct".into());
    }
    Ok(Some(Binding {
        code: code.into(),
        modifiers,
        second_code: second_code.map(str::to_owned),
    }))
}

impl Binding {
    fn normalized(&self, profile: usize) -> PhysicalBinding {
        let primary = if contract::PROFILES[profile].ends_with(":macos") {
            "meta"
        } else {
            "control"
        };
        let mask = self.modifiers.iter().fold(0, |bits, m| {
            let modifier = if m == "primary" { primary } else { m.as_str() };
            bits | 1
                << contract::MODIFIERS
                    .iter()
                    .position(|v| *v == modifier)
                    .unwrap()
        });
        PhysicalBinding::from_input(&self.code, self.second_code.as_deref(), mask).unwrap()
    }
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Document {
    pub schema_version: u8,
    profiles: IndexMap<String, IndexMap<String, Option<Binding>>>,
}
impl Default for Document {
    fn default() -> Self {
        Self {
            schema_version: 1,
            profiles: IndexMap::new(),
        }
    }
}

impl Document {
    pub fn read(raw: Option<&str>) -> Result<Self, &'static str> {
        let Some(raw) = raw else {
            return Ok(Self::default());
        };
        let data: Value = serde_json::from_str(raw).map_err(|_| "invalid")?;
        let version = data["schemaVersion"].as_f64().ok_or("invalid")?;
        if version > 2.0 {
            return Err("future");
        }
        if !matches!(version, 1.0 | 2.0) || data.as_object().is_none_or(|o| o.len() != 2) {
            return Err("invalid");
        }
        let mut profiles = IndexMap::new();
        for (name, values) in data["profiles"].as_object().ok_or("invalid")? {
            if !contract::PROFILES.contains(&name.as_str()) {
                return Err("invalid");
            }
            let mut overrides = IndexMap::new();
            for (id, raw) in values.as_object().ok_or("invalid")? {
                if !COMMAND.test_str(id) {
                    return Err("invalid");
                }
                let bind = parse_binding(raw).map_err(|_| "invalid")?;
                if version == 1.0 && bind.as_ref().is_some_and(|v| v.second_code.is_some()) {
                    return Err("invalid");
                }
                overrides.insert(id.clone(), bind);
            }
            profiles.insert(name.clone(), overrides);
        }
        Ok(Self {
            schema_version: version as u8,
            profiles,
        })
    }

    pub(super) fn edited(&self, edit: &Edit, profile: usize) -> Self {
        let mut next = self.clone();
        let name = contract::PROFILES[profile];
        if matches!(name, "desktop:windows" | "desktop:macos") {
            next.schema_version = 2;
        }
        let overrides = next.profiles.entry(name.into()).or_default();
        match edit {
            Edit::Set(id, binding) => {
                overrides.insert(id.clone(), binding.clone());
            }
            Edit::Reset(id) => {
                overrides.shift_remove(id);
            }
            Edit::ResetAll => overrides.clear(),
        }
        next
    }
}

pub struct Definition {
    pub id: String,
    defaults: IndexMap<String, Binding>,
    fixed: Vec<Binding>,
}
impl Definition {
    pub fn fixed(&self) -> bool {
        !self.fixed.is_empty()
    }
}

pub fn definitions(input: &Value) -> Result<Vec<Definition>, String> {
    let mut seen = IndexSet::new();
    let mut defs = Vec::new();
    for entry in input.as_array().ok_or("Invalid shortcut catalog")? {
        let id = entry["id"].as_str().ok_or("Invalid shortcut definition")?;
        let obj = entry.as_object().ok_or("Invalid shortcut definition")?;
        if !COMMAND.test_str(id)
            || !seen.insert(id)
            || obj
                .keys()
                .any(|k| !matches!(k.as_str(), "id" | "defaults" | "fixed"))
        {
            return Err("Invalid shortcut definition".into());
        }
        let values = entry["defaults"]
            .as_object()
            .ok_or("Invalid shortcut definition")?;
        let mut fixed = Vec::new();
        if let Some(bindings) = obj.get("fixed") {
            let bindings = bindings
                .as_array()
                .filter(|b| !b.is_empty() && values.is_empty())
                .ok_or("Invalid fixed shortcut definition")?;
            for bind in bindings {
                fixed.push(parse_binding(bind)?.ok_or("Invalid fixed shortcut binding")?);
            }
        }
        let mut defaults = IndexMap::new();
        for (name, raw) in values {
            if !contract::PROFILES.contains(&name.as_str()) {
                return Err("Invalid shortcut profile".into());
            }
            defaults.insert(
                name.clone(),
                parse_binding(raw)?.ok_or("Invalid shortcut default")?,
            );
        }
        defs.push(Definition {
            id: id.into(),
            defaults,
            fixed,
        });
    }
    for (i, name) in contract::PROFILES.iter().enumerate() {
        let mut assigned: Vec<PhysicalBinding> = Vec::new();
        for def in &defs {
            if let Some(binding) = def.defaults.get(*name) {
                let bind = binding.normalized(i);
                if bind.issue(i).is_some() || assigned.iter().any(|prev| prev.overlaps(&bind)) {
                    return Err("Conflicting or reserved shortcut default".into());
                }
                assigned.push(bind);
            }
        }
    }
    Ok(defs)
}

pub enum Edit {
    Set(String, Option<Binding>),
    Reset(String),
    ResetAll,
}
impl Edit {
    pub fn parse(input: &Value) -> Result<Self, String> {
        let obj = input.as_object().ok_or("Invalid shortcut edit")?;
        if input["type"] == "reset-all" && obj.len() == 1 {
            return Ok(Self::ResetAll);
        }
        let id = input["id"]
            .as_str()
            .filter(|v| COMMAND.test_str(v))
            .ok_or("Invalid shortcut command")?;
        match (input["type"].as_str(), obj.len()) {
            (Some("reset"), 2) => Ok(Self::Reset(id.into())),
            (Some("set"), 3) => Ok(Self::Set(
                id.into(),
                parse_binding(obj.get("binding").ok_or("Invalid shortcut binding")?)?,
            )),
            _ => Err("Invalid shortcut edit".into()),
        }
    }
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::Set(id, _) | Self::Reset(id) => Some(id),
            Self::ResetAll => None,
        }
    }
}

pub struct Row {
    pub id: String,
    pub binding: Option<PhysicalBinding>,
    pub issue: Option<&'static str>,
    pub conflicts: Vec<String>,
    modified: bool,
}

pub fn effective(definitions: &[Definition], document: &Document, profile: usize) -> Vec<Row> {
    let name = contract::PROFILES[profile];
    let overrides = document.profiles.get(name);
    let mut rows = Vec::new();
    let mut fixed = Vec::new();
    for def in definitions {
        if def.fixed() {
            fixed.extend(def.fixed.iter().map(|b| (&def.id, b.normalized(profile))));
            continue;
        }
        let item = overrides.and_then(|values| values.get(&def.id));
        let binding = match item {
            Some(value) => value.as_ref(),
            None => def.defaults.get(name),
        }
        .map(|b| b.normalized(profile));
        let issue = binding.as_ref().and_then(|b| b.issue(profile));
        rows.push(Row {
            id: def.id.clone(),
            binding,
            issue,
            conflicts: Vec::new(),
            modified: item.is_some(),
        });
    }
    for i in 0..rows.len() {
        let row = &rows[i];
        let Some(binding) = &row.binding else {
            continue;
        };
        let mut conflicts = IndexSet::new();
        for other in &rows {
            if other.id != row.id
                && other.issue.is_none()
                && (!row.modified || other.modified)
                && other.binding.as_ref().is_some_and(|b| b.overlaps(binding))
            {
                conflicts.insert(other.id.clone());
            }
        }
        for (id, other) in &fixed {
            if other.overlaps(binding) {
                conflicts.insert((*id).clone());
            }
        }
        rows[i].conflicts = conflicts.into_iter().collect();
    }
    rows
}
