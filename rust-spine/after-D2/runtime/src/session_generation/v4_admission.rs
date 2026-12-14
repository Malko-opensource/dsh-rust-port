use super::{object, read, required, text, Fields, RawValue, WireText};
use crate::{
    session_files::{absolute, format_count, Header},
    session_history::{is_known_event_type, Replay, Snapshot},
};
use std::collections::HashSet;

pub(super) fn count(fields: &Fields, key: &str) -> Result<u64, String> {
    format_count(read(fields, key)?).ok_or_else(|| format!("Invalid V4 count: {key}"))
}

pub(super) fn nonempty(fields: &Fields, key: &str) -> Result<WireText, String> {
    text(fields, key)
        .filter(|value| !value.0.is_empty())
        .ok_or_else(|| format!("V4 {key} requires a nonempty string"))
}

pub(super) fn child(fields: &Fields, key: &str) -> Result<Fields, String> {
    object(required(fields, key)?)
}

// Detached artifacts check all structural rows, then seed framing, before any
// producer relationship. Borrow the existing event strings during this pass.
fn check_structure(header: &Header, cut: usize, events: &[String]) -> Result<(), String> {
    if cut > events.len() {
        return Err("format v4 inherited event count exceeds its events".into());
    }
    if !header.seeded && cut != 0 {
        return Err("unseeded format v4 Session has inherited events".into());
    }
    let mut marker = None;
    for (index, event) in events.iter().enumerate() {
        let raw: &RawValue = serde_json::from_str(event).map_err(|error| error.to_string())?;
        let row = object(raw)?;
        let kind: WireText = read(&row, "type")?;
        let known = is_known_event_type(&kind);
        if !known && read::<bool>(&row, "ignorable") != Ok(true) {
            let name = serde_json::to_string(&kind).map_err(|error| error.to_string())?;
            return Err(format!(
                "format v4 contains unknown event type {name} at seq {index}"
            ));
        }
        if read::<f64>(&row, "seq").ok() != Some(index as f64) {
            return Err(format!("format v4 event {index} is not dense"));
        }
        if !known {
            continue;
        }
        let name = String::from_utf16_lossy(&kind.0);
        super::retired_syntax::detached(&name, raw)?;
        if name == "session/end-seed" && child(&row, "data")
            .is_ok_and(|data| read::<bool>(&data, "inherited") == Ok(true)) {
            marker = Some(index);
        }
    }
    if header.seeded && marker != Some(cut) {
        return Err(
            "format v4 seeded header disagrees with its last inherited end-seed marker".into(),
        );
    }
    if !header.seeded && marker.is_some() {
        return Err("format v4 unseeded Session contains an inherited end-seed marker".into());
    }
    Ok(())
}

/// Validate released structural admission and producer metadata for detached V4 rows.
/// Lifecycle and cross-event relationships are a separate validation pass.
pub(super) fn restore_v4_admission(
    header: &Header,
    cut: usize,
    events: &[String],
) -> Result<Snapshot, String> {
    if header.version != 4
        || format_count(header.created_at as f64).is_none()
        || format_count(header.delegation_depth as f64).is_none()
        || header.cwd.as_ref().is_some_and(|cwd| !absolute(cwd))
        || header
            .origin
            .as_deref()
            .is_some_and(|origin| !matches!(origin, "subagent" | "side"))
    {
        return Err("Invalid V4 Session header".into());
    }

    check_structure(header, cut, events)?;
    let mut replay = Replay::default();
    let mut adoption_error = None;
    let mut catalog_ids = HashSet::new();
    let mut catalog_names = HashSet::new();
    for (index, event) in events.iter().enumerate() {
        let raw: &RawValue = serde_json::from_str(event).map_err(|error| error.to_string())?;
        let row = object(raw)?;
        let kind: WireText = read(&row, "type")?;
        if is_known_event_type(&kind) {
            let name = String::from_utf16_lossy(&kind.0);
            super::message_owners::check_payload(&name, row.get("data").map(Box::as_ref), true)?;
            let data = required(&row, "data")?;
            if name == "session-log-deepseek/delivery-accepted" {
                let fields = object(data)?;
                let version = if fields.contains_key("sessionFormatVersion") {
                    count(&fields, "sessionFormatVersion")?
                } else {
                    0
                };
                if version == 4 {
                    if count(&fields, "throughSeq")? >= index as u64 {
                        return Err("V4 delivery throughSeq must precede its marker".into());
                    }
                    let id = nonempty(&fields, "sessionId")?;
                    if index >= cut && id != header.id {
                        return Err("V4 delivery marker names the wrong Session".into());
                    }
                }
            }
            if name == "subagent/catalog" && index >= cut {
                let (id, name) = super::v3_catalog::native_catalog_identity(data)?;
                if !catalog_ids.insert(id) || name.is_some_and(|name| !catalog_names.insert(name)) {
                    return Err("Duplicate V4 child catalog id or name".into());
                }
            }
        }
        if adoption_error.is_none() {
            adoption_error = replay.logical(row).err();
        }
    }
    if let Some(error) = adoption_error {
        return Err(error);
    }
    replay.finish_sqlite(header.seeded, cut as u64, events.len() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header() -> Header {
        Header {
            version: 4,
            stored_version: 4,
            id: WireText::from("current"),
            created_at: 0,
            cwd: None,
            parent: None,
            seeded: false,
            origin: None,
            delegation_depth: 0,
            agent_preset: None,
        }
    }

    #[test]
    fn detached_result_checks_density_then_native_message_before_relationships() {
        let invalid = r#"{"type":"tool/result","seq":0,"time":0,"data":{"message":{"id":"","role":"developer","source":{"kind":"plugin"}}}}"#;
        let message = restore_v4_admission(&header(), 0, &[invalid.into()])
            .err()
            .unwrap();
        assert_eq!(
            message,
            "format v4 tool/result at seq 0 requires a first-class message with a string id"
        );
        let gap = invalid.replace(r#""seq":0"#, r#""seq":3"#);
        assert_eq!(
            restore_v4_admission(&header(), 0, &[gap]).err().unwrap(),
            "format v4 event 0 is not dense"
        );

        let fork = r#"{"type":"tool/result","seq":0,"time":0,"surfaceOp":"append","data":{"message":{"id":"forked-tool-result-c-7","source":{"kind":"tool","callId":"c"},"role":"tool","toolCallId":"c","isError":true,"content":[{"type":"text","text":""}]},"error":{"name":"ToolNotStartedError","code":"TOOL_NOT_STARTED"}}}"#;
        assert_eq!(
            restore_v4_admission(&header(), 0, &[fork.into()])
                .err()
                .unwrap(),
            "invalid V4 not-started fork result"
        );
    }

    #[test]
    fn later_structural_failure_precedes_earlier_invalid_developer_metadata() {
        let developer = r#"{"type":"developer/message","seq":0,"time":0,"data":{"turn":0,"step":1,"message":{"role":"developer"}}}"#;
        let result = r#"{"type":"tool/result","seq":1,"time":1,"data":null}"#;
        let failure = restore_v4_admission(&header(), 0, &[developer.into(), result.into()])
            .err()
            .unwrap();
        assert_eq!(failure, "format v4 tool/result at seq 1 data must be an object");
    }

    #[test]
    fn detached_retired_syntax_interprets_only_installed_message_slots() {
        let opaque = r#"{"type":"fixture/unknown","seq":0,"time":0,"ignorable":true,"data":{"content":[{"type":"tool-result"}]}}"#;
        let wrapper = r#"{"type":"team/message/queued","seq":1,"time":1,"data":{"message":{"content":[{"type":"tool-result"}]}}}"#;
        let error = restore_v4_admission(&header(), 0, &[opaque.into(), wrapper.into()]).err().unwrap();
        assert_eq!(error, "format v4 team/message/queued at seq 1 content must not contain a released tool-result wrapper");
        let hole = wrapper.replace(r#""seq":1"#, r#""seq":7"#);
        assert_eq!(restore_v4_admission(&header(), 0, &[opaque.into(), hole]).err().unwrap(), "format v4 event 1 is not dense");
        restore_v4_admission(&header(), 0, &[opaque.into()]).unwrap();
    }

    #[test]
    fn structural_admission_keeps_opaque_references_and_checks_delivery_owner() {
        let header = header();
        let opaque = r#"{"type":"plugin:legacy","seq":0,"time":0,"data":null,"ignorable":true,"sourceEventSeqs":{"extension":true},"surfaceOp":"opaque"}"#;
        let foreign_delivery = r#"{"type":"session-log-deepseek/delivery-accepted","seq":1,"time":1,"data":{"sessionId":"foreign","sessionFormatVersion":4,"throughSeq":0}}"#;
        restore_v4_admission(&header, 0, &[opaque.into()]).unwrap();
        let physical = format!("{opaque}\n");
        crate::session_history::restore(physical.as_bytes(), 0, None, false).unwrap();
        let err = restore_v4_admission(&header, 0, &[opaque.into(), foreign_delivery.into()])
            .err()
            .unwrap();
        assert!(err.contains("wrong Session"), "{err}");
    }
}
