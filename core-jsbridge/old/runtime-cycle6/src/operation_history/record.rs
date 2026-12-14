//! Diagnostic projection shared by the transport and durable history reader.
use super::{contract, safe_integer};
use crate::wire::{JsonKind, WireText};
use crate::wire_json::{JsonRef, WireJson};
use regex::Regex;
use serde::Serialize;
use std::sync::LazyLock;

static UUID: LazyLock<Regex> = LazyLock::new(|| Regex::new(contract::UUID).unwrap());
static DATETIME: LazyLock<Regex> = LazyLock::new(|| Regex::new(contract::DATETIME).unwrap());

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OperationRecord {
    pub run_id: String,
    pub operation: Operation,
    pub transport_dropped: u64,
}

// Declared order determines both JSON.stringify output and the report admission budget.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Operation {
    pub id: String,
    pub time: String,
    pub reason: &'static str,
    pub target: Option<WireText>,
    pub stage: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<WireText>,
    pub phase: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restart_reason: Option<&'static str>,
}

fn checked_string(value: JsonRef<'_>, rule: &Regex) -> Option<String> {
    let value = String::from_utf16(&value.text()?.0).ok()?;
    rule.is_match(&value).then_some(value)
}

fn bounded_text(value: JsonRef<'_>, limit: usize) -> Option<WireText> {
    let text = value.text()?;
    (text.0.len() <= limit).then(|| text.clone())
}

fn tag(value: JsonRef<'_>, allowed: &'static [&str]) -> Option<&'static str> {
    let units = &value.text()?.0;
    allowed
        .iter()
        .copied()
        .find(|tag| units.iter().copied().eq(tag.encode_utf16()))
}

fn optional<T>(
    obj: JsonRef<'_>,
    key: &str,
    parse: impl FnOnce(JsonRef<'_>) -> Option<T>,
) -> Option<Option<T>> {
    match obj.member(key) {
        None => Some(None),
        Some(value) => parse(value).map(Some),
    }
}

/// Node decodes complete lines as UTF-8 with replacement before JSON.parse.
/// WireJson preserves duplicate-key last wins, lone surrogates and Number rounding.
pub fn parse_plugin_operation_record(line: &[u8]) -> Option<OperationRecord> {
    let text = String::from_utf8_lossy(line);
    let doc: WireJson = serde_json::from_str(&text).ok()?;
    let root = doc.root();
    let run_id = checked_string(root.member("runId")?, &UUID)?;
    let dropped = root.member("transportDropped")?.number()?;
    if !safe_integer(dropped) || dropped < 0.0 {
        return None;
    }
    let obj = root.member("operation")?;
    let target = obj.member("target")?;
    let phase = tag(obj.member("phase")?, contract::PHASE)?;
    let mut operation = Operation {
        id: checked_string(obj.member("id")?, &UUID)?,
        time: checked_string(obj.member("time")?, &DATETIME)?,
        reason: tag(obj.member("reason")?, contract::REASON)?,
        target: if matches!(target.kind(), JsonKind::Null) {
            None
        } else {
            Some(bounded_text(target, contract::TARGET_UNITS)?)
        },
        stage: tag(obj.member("stage")?, contract::STAGE)?,
        enabled: optional(obj, "enabled", |v| v.boolean())?,
        version: optional(obj, "version", |v| bounded_text(v, contract::VERSION_UNITS))?,
        phase,
        application: None,
        changed: None,
        error_code: None,
        restart_reason: None,
    };
    if phase == "settled" {
        operation.application = Some(tag(obj.member("application")?, contract::APPLICATION)?);
        operation.changed = Some(obj.member("changed")?.boolean()?);
        operation.error_code = optional(obj, "errorCode", |v| tag(v, contract::ERROR_CODE))?;
        operation.restart_reason =
            optional(obj, "restartReason", |v| tag(v, contract::RESTART_REASON))?;
    }
    Some(OperationRecord {
        run_id,
        operation,
        transport_dropped: dropped as u64,
    })
}
