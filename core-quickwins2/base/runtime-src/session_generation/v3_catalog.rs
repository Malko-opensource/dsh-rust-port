use super::{is, object, read, required, text, Fields, RawValue, WireText};
use crate::session_files::{format_count, Header};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum Mode {
    Continuable,
    OneShot,
    External,
    Unknown,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct CatalogFact {
    version: u64,
    child_id: WireText,
    child_created_at: u64,
    mode: Mode,
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<WireText>,
}

/// Discovery fields derived from a validated, direct historical child log.
pub struct HistoricalChild {
    parent_id: WireText,
    id: WireText,
    created_at: u64,
    descriptor_fact: Option<CatalogFact>,
    source_path: Option<String>,
}

fn count(fields: &Fields, key: &str) -> Result<u64, String> {
    format_count(read(fields, key)?).ok_or_else(|| format!("Invalid catalog count: {key}"))
}

fn mode(fields: &Fields) -> Option<Mode> {
    match read::<String>(fields, "mode").ok()?.as_str() {
        "continuable" => Some(Mode::Continuable),
        "one-shot" => Some(Mode::OneShot),
        "external" => Some(Mode::External),
        "unknown" => Some(Mode::Unknown),
        _ => None,
    }
}

fn label(fields: &Fields, mode: Mode, subject: &str) -> Result<Option<WireText>, String> {
    if mode == Mode::Continuable || fields.contains_key("label") {
        return text(fields, "label")
            .map(Some)
            .ok_or_else(|| format!("{subject} requires a string catalog label"));
    }
    Ok(None)
}

fn existing_fact(raw: &RawValue) -> Result<CatalogFact, String> {
    let fields = object(raw)?;
    let subject = "subagent/catalog";
    let invalid = || format!("{subject} requires a supported versioned catalog fact");
    let version = count(&fields, "version")?;
    let mode = mode(&fields).ok_or_else(invalid)?;
    if version > 2
        || (version == 2) != (mode == Mode::External)
        || (version == 0 && mode == Mode::Unknown)
    {
        return Err(invalid());
    }
    Ok(CatalogFact {
        version,
        child_id: text(&fields, "childId").ok_or_else(invalid)?,
        child_created_at: count(&fields, "childCreatedAt")?,
        mode,
        label: label(&fields, mode, subject)?,
    })
}

pub(super) fn native_catalog_identity(
    raw: &RawValue,
) -> Result<(WireText, Option<WireText>), String> {
    let fields = object(raw)?;
    if read::<f64>(&fields, "version") != Ok(3.0) {
        return Ok((existing_fact(raw)?.child_id, None));
    }
    let subject = "subagent/catalog";
    let invalid = || format!("{subject} requires a supported versioned catalog fact");
    let mode = mode(&fields)
        .filter(|mode| matches!(mode, Mode::Continuable | Mode::External))
        .ok_or_else(invalid)?;
    let name: String = read(&fields, "name")?;
    let bytes = name.as_bytes();
    if name == "lead"
        || bytes.len() > 32
        || !bytes.first().is_some_and(u8::is_ascii_lowercase)
        || !bytes
            .iter()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-')
    {
        return Err(invalid());
    }
    count(&fields, "childCreatedAt")?;
    label(&fields, mode, subject)?;
    Ok((
        text(&fields, "childId").ok_or_else(invalid)?,
        Some(WireText::from(name.as_str())),
    ))
}

impl HistoricalChild {
    fn subject(&self) -> String {
        let id = String::from_utf16_lossy(&self.id.0);
        match &self.source_path {
            Some(path) => format!("Session {id} (raw log: {path})"),
            None => format!("Session {id}"),
        }
    }

    pub(crate) fn unavailable(header: &Header, source_path: &str) -> Result<Self, String> {
        let parent_id = header
            .parent
            .as_ref()
            .filter(|_| header.origin.as_deref() == Some("subagent"))
            .ok_or("Catalog migration requires a subagent child with a direct parent")?;
        Ok(Self {
            parent_id: parent_id.clone(),
            id: header.id.clone(),
            created_at: header.created_at,
            descriptor_fact: None,
            source_path: Some(source_path.to_owned()),
        })
    }

    /// Run after decoding the historical child artifact with its exact inherited cut.
    pub fn collect(
        header: &Header,
        inherited_count: usize,
        events: &[String],
        source_path: Option<&str>,
    ) -> Result<Self, String> {
        let parent_id = header
            .parent
            .as_ref()
            .filter(|_| header.origin.as_deref() == Some("subagent"))
            .ok_or("Catalog migration requires a subagent child with a direct parent")?;
        let mut child = Self {
            parent_id: parent_id.clone(),
            id: header.id.clone(),
            created_at: header.created_at,
            descriptor_fact: None,
            source_path: source_path.map(str::to_owned),
        };
        let own = events
            .get(inherited_count..)
            .ok_or("Child inherited cut exceeds its log")?;
        let mut descriptor = None;
        for event in own {
            let raw: Box<RawValue> =
                serde_json::from_str(event).map_err(|error| error.to_string())?;
            let event = object(&raw)?;
            if is(&event, "type", "subagent/descriptor") {
                if descriptor.is_some() {
                    return Ok(child);
                }
                descriptor = Some(required(&event, "data")?.to_owned());
            }
        }
        if let Some(fields) = descriptor.as_deref().and_then(|raw| object(raw).ok()) {
            child.descriptor_fact = child.read_descriptor(&fields)?;
        }
        Ok(child)
    }

    fn read_descriptor(&self, fields: &Fields) -> Result<Option<CatalogFact>, String> {
        let Ok(version @ 1..=3) = count(fields, "version") else {
            return Ok(None);
        };
        let subject = self.subject();
        if text(fields, "provider").is_none() {
            return Err(format!(
                "{subject} has an invalid subagent descriptor provider"
            ));
        }
        let mode = if version == 1 {
            Mode::Continuable
        } else {
            mode(fields)
                .filter(|mode| matches!(mode, Mode::Continuable | Mode::OneShot))
                .ok_or_else(|| format!("{subject} has an invalid subagent descriptor mode"))?
        };
        Ok(Some(CatalogFact {
            version: 0,
            child_id: self.id.clone(),
            child_created_at: self.created_at,
            mode,
            label: label(fields, mode, &subject)?,
        }))
    }
}

pub(super) fn append_catalogs(
    parent_id: &WireText,
    events: &mut Vec<String>,
    last_time: &RawValue,
    own_catalogs: &[Box<RawValue>],
    children: &[HistoricalChild],
) -> Result<(), String> {
    let mut existing = HashMap::new();
    for raw in own_catalogs {
        let fact = existing_fact(raw)?;
        let id = fact.child_id.clone();
        if existing.insert(id.clone(), fact).is_some() {
            return Err(format!(
                "Duplicate catalog child {}",
                String::from_utf16_lossy(&id.0)
            ));
        }
    }
    let mut children: Vec<_> = children.iter().collect();
    children.sort_by(|a, b| {
        a.created_at
            .cmp(&b.created_at)
            .then_with(|| a.id.0.cmp(&b.id.0))
    });
    for child in children {
        if &child.parent_id != parent_id {
            return Err(format!(
                "{} is not a direct child of this Session",
                child.subject()
            ));
        }
        if let Some(fact) = existing.get(&child.id) {
            if fact.child_created_at != child.created_at
                || child
                    .descriptor_fact
                    .as_ref()
                    .is_some_and(|known| known.mode != fact.mode || known.label != fact.label)
            {
                return Err(format!(
                    "{} conflicts with its parent catalog",
                    child.subject()
                ));
            }
            continue;
        }
        let unknown;
        let fact = match &child.descriptor_fact {
            Some(fact) => fact,
            None => {
                unknown = CatalogFact {
                    version: 1,
                    child_id: child.id.clone(),
                    child_created_at: child.created_at,
                    mode: Mode::Unknown,
                    label: None,
                };
                &unknown
            }
        };
        #[derive(Serialize)]
        struct Row<'a> {
            #[serde(rename = "type")]
            kind: &'static str,
            seq: usize,
            time: &'a RawValue,
            data: &'a CatalogFact,
        }
        events.push(
            serde_json::to_string(&Row {
                kind: "subagent/catalog",
                seq: events.len(),
                time: last_time,
                data: fact,
            })
            .map_err(|error| error.to_string())?,
        );
        existing.insert(child.id.clone(), fact.clone());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    #[test]
    fn reconciles_only_own_descriptor_and_rejects_conflicting_parent_fact() {
        let parent = WireText::from("parent");
        let header = Header {
            version: 4,
            stored_version: 3,
            id: WireText::from("child"),
            created_at: 2,
            cwd: None,
            parent: Some(parent.clone()),
            seeded: true,
            origin: Some("subagent".into()),
            delegation_depth: 1,
            agent_preset: None,
        };
        let source = [
            json!({"type":"subagent/descriptor","seq":0,"time":0,"data":{
                "version":3,"provider":"fork","mode":"one-shot"
            }}),
            json!({"type":"session/end-seed","seq":1,"time":1,"data":{"inherited":true}}),
            json!({"type":"subagent/descriptor","seq":2,"time":2,"data":{
                "version":1,"provider":"fork","label":"own"
            }}),
        ]
        .map(|event| event.to_string());
        let child = HistoricalChild::collect(&header, 1, &source, None).unwrap();
        let time = serde_json::value::to_raw_value(&4).unwrap();
        let mut out = Vec::new();
        append_catalogs(&parent, &mut out, &time, &[], std::slice::from_ref(&child)).unwrap();
        let row: Value = serde_json::from_str(&out[0]).unwrap();
        assert_eq!(
            row,
            json!({"type":"subagent/catalog","seq":0,"time":4,"data":{
                "version":0,"childId":"child","childCreatedAt":2,"mode":"continuable","label":"own"
            }})
        );
        let stale = serde_json::value::to_raw_value(&json!({
            "version":0,"childId":"child","childCreatedAt":2,"mode":"one-shot"
        }))
        .unwrap();
        assert!(
            append_catalogs(&parent, &mut out, &time, &[stale], &[child])
                .unwrap_err()
                .contains("conflicts")
        );
    }
}
