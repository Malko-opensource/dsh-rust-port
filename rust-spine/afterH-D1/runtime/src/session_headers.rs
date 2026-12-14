//! Header-only dispatch for the installed released catalog. Physical codecs
//! reject malformed input before an adjacent migration can see the metadata.
use crate::session_files::{absolute, Header};
use crate::session_format_json::{count, inspect_version};
use crate::wire::WireText;
use crate::wire_json::{JsonRef, WireJson};
use serde::Serialize;

/// An original JSON object, borrowed after the released object guard succeeds.
#[derive(Clone, Copy)]
pub struct ReleasedRecord<'a>(JsonRef<'a>);
impl<'a> ReleasedRecord<'a> {
    pub fn value(self) -> JsonRef<'a> { self.0 }
}

include!("session_header_contract.rs");

#[derive(Debug, Serialize)]
#[serde(
    tag = "status",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum HeaderRead {
    Current {
        stored_version: u64,
        target_version: u64,
        header: Header,
    },
    MigrationRequired {
        stored_version: u64,
        target_version: u64,
        header: Header,
    },
    Unsupported {
        stored_version: u64,
        target_version: u64,
        reason: WireText,
    },
    Malformed {
        #[serde(skip_serializing_if = "Option::is_none")]
        stored_version: Option<u64>,
        target_version: u64,
        reason: WireText,
    },
}
impl HeaderRead {
    pub fn stored_version(&self) -> Option<u64> {
        match self {
            Self::Current { stored_version, .. }
            | Self::MigrationRequired { stored_version, .. }
            | Self::Unsupported { stored_version, .. } => Some(*stored_version),
            Self::Malformed { stored_version, .. } => *stored_version,
        }
    }
    pub fn into_header(self) -> Option<Header> {
        match self {
            Self::Current { header, .. } | Self::MigrationRequired { header, .. } => Some(header),
            _ => None,
        }
    }
}

fn matches_text(text: &WireText, word: &str) -> bool {
    text.0.iter().copied().eq(word.encode_utf16())
}

fn validate_keys(root: JsonRef<'_>, label: &str, legacy: bool) -> Result<(), WireText> {
    if legacy {
        let label = WireText::from(label);
        let record = f_releasedV0Record(Some(root), &label).map_err(|e| e.message)?;
        return f_assertReleasedV0Keys(record, OLD_REQUIRED, Some(OLD_OPTIONAL), &label)
            .map_err(|e| e.message);
    }
    if let Some(name) = MODERN_REQUIRED.iter().find(|name| root.member(name).is_none()) {
        return Err(WireText::from(format!("{label} lacks {name}").as_str()));
    }
    let keys = root.keys().expect("inspect_version admitted an object");
    if let Some(extra) = keys.into_iter().find(|key| {
        !MODERN_REQUIRED.iter().chain(MODERN_OPTIONAL).any(|name| matches_text(key, name))
    }) {
        let mut message = WireText::from(format!("{label} has unexpected field ").as_str());
        message.0.extend_from_slice(&extra.0);
        return Err(message);
    }
    Ok(())
}
fn physical(value: &WireJson, stored: u64) -> Result<Header, WireText> {
    let root = value.root();
    // V3 and V4 delegate validation of the physical fields to V2. V3
    // snapshots the source before delegating. V4 admits one additional origin.
    let codec = stored.min(2);
    let label = format!("released v{codec} physical header");
    let field_label = format!("released v{codec} header");
    if !value.is_lossless() {
        let subject = if stored == 3 {
            "format v3 physical header"
        } else {
            &label
        };
        return Err(WireText::from(
            format!("{subject} is not lossless JSON").as_str(),
        ));
    }
    validate_keys(root, &label, codec < 2)?;
    let text = |key| root.member(key).and_then(JsonRef::text);
    if !text("type").is_some_and(|t| matches_text(t, "session")) {
        return Err(WireText::from(
            format!("expected released v{codec} physical Session header").as_str(),
        ));
    }
    let required_text = |key: &str| {
        root.member(key)
            .and_then(JsonRef::text)
            .cloned()
            .ok_or_else(|| WireText::from(format!("{field_label} {key} must be a string").as_str()))
    };
    let number = |key: &str| {
        count(
            root.member(key),
            &WireText::from(format!("{field_label} {key}").as_str()).0,
        )
        .map_err(|e| e.message)
    };
    let id = required_text("id")?;
    let created_at = number("createdAt")?;
    let delegation_depth = number("delegationDepth")?;
    let seeded = if codec < 2 {
        if root.member("seedLength").is_some() {
            number("seedLength")?;
            true
        } else {
            false
        }
    } else {
        root.member("isSeeded")
            .and_then(JsonRef::boolean)
            .ok_or_else(|| WireText::from("released v2 header isSeeded must be boolean"))?
    };
    let optional = |key: &str| root.member(key).map(|_| required_text(key)).transpose();
    let cwd = optional("cwd")?;
    let parent = optional("parentSession")?;
    let agent_preset = optional("agentPreset")?;
    let origin = match root.member("origin") {
        None => None,
        Some(v) if v.text().is_some_and(|t| matches_text(t, "subagent")) => {
            Some("subagent".to_string())
        }
        Some(v) if stored == 4 && v.text().is_some_and(|t| matches_text(t, "side")) => {
            Some("side".to_string())
        }
        Some(_) => {
            return Err(WireText::from(
                format!("{field_label} origin must be \"subagent\"").as_str(),
            ))
        }
    };
    if cwd.as_ref().is_some_and(|p| !absolute(p)) {
        return Err(WireText::from(
            format!("format v{codec} header cwd must be absolute").as_str(),
        ));
    }
    Ok(Header {
        version: stored,
        stored_version: stored,
        id,
        created_at,
        cwd,
        parent,
        seeded,
        origin,
        delegation_depth,
        agent_preset,
    })
}

pub fn read_header(value: &WireJson) -> HeaderRead {
    let stored = match inspect_version(value.root()) {
        Ok(v) => v,
        Err(e) => {
            return HeaderRead::Malformed {
                stored_version: None,
                target_version: CURRENT,
                reason: e.message,
            }
        }
    };
    if stored > CURRENT {
        return HeaderRead::Unsupported {
            stored_version: stored,
            target_version: CURRENT,
            reason: WireText::from(
                format!("stored Session uses newer format v{stored}; this build writes v{CURRENT}")
                    .as_str(),
            ),
        };
    }
    let mut header = match physical(value, stored) {
        Ok(h) => h,
        Err(reason) => {
            return HeaderRead::Malformed {
                stored_version: Some(stored),
                target_version: CURRENT,
                reason,
            }
        }
    };
    if stored == CURRENT {
        return HeaderRead::Current {
            stored_version: stored,
            target_version: CURRENT,
            header,
        };
    }
    while header.version < CURRENT {
        advance(&mut header);
    }
    HeaderRead::MigrationRequired {
        stored_version: stored,
        target_version: CURRENT,
        header,
    }
}
