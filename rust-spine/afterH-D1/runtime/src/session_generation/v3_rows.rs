use super::{is, namespaced, object, read, required, set, text, Fields, RawValue, WireText};
use crate::session_files::{format_count, Header};

/// Migrated logical rows awaiting released V4 artifact validation.
pub struct V3Rows {
    pub events: Vec<String>,
    pub inherited_event_count: usize,
    pub source_inherited_event_count: usize,
}

fn count(fields: &Fields, key: &str) -> Result<usize, String> {
    format_count(read(fields, key)?)
        .and_then(|value| usize::try_from(value).ok())
        .ok_or_else(|| format!("Invalid V3 count: {key}"))
}

pub(super) fn remap(row: &mut Fields, event: &str, mapping: &[usize]) -> Result<(), String> {
    remap_references(row, event, ["startSeq", "endSeq"], |index| {
        mapping.get(index).copied()
    })
}

pub(super) fn remap_references(
    row: &mut Fields,
    event: &str,
    surface_fields: [&str; 2],
    lookup: impl Fn(usize) -> Option<usize>,
) -> Result<(), String> {
    let reference = |value: &RawValue| {
        serde_json::from_str::<f64>(value.get())
            .ok()
            .and_then(format_count)
            .and_then(|index| usize::try_from(index).ok())
            .and_then(&lookup)
            .ok_or_else(|| "Reference must name an earlier source event".to_owned())
    };
    let references = |fields: &Fields, key: &str| -> Result<Vec<usize>, String> {
        let values: Vec<Box<RawValue>> = read(fields, key)?;
        values.iter().map(|value| reference(value)).collect()
    };
    let remap_fields = |fields: &mut Fields, keys: &[&str]| -> Result<(), String> {
        for key in keys {
            let value = reference(required(fields, key)?)?;
            set(fields, key, value)?;
        }
        Ok(())
    };

    if row.contains_key("sourceEventSeqs") {
        let values = references(row, "sourceEventSeqs")?;
        set(row, "sourceEventSeqs", values)?;
    }
    if let Some(raw) = row
        .get("surfaceOp")
        .filter(|_| !is(row, "surfaceOp", "append"))
    {
        let mut range = object(raw)?;
        remap_fields(&mut range, &surface_fields)?;
        set(row, "surfaceOp", range)?;
    }
    if !matches!(
        event,
        "command/done"
            | "compaction/summary"
            | "compaction/prune"
            | "session/title"
            | "session/title-llm-request"
            | "image/offload"
    ) {
        return Ok(());
    }

    let mut data = object(required(row, "data")?)?;
    match event {
        "command/done" => {
            if data.contains_key("sourceEventSeq") {
                remap_fields(&mut data, &["sourceEventSeq"])?;
            }
        }
        "compaction/summary" | "compaction/prune" => {
            let mut range = object(required(&data, "shadowedRange")?)?;
            remap_fields(&mut range, &["start", "end"])?;
            let values = references(&data, "shadowedSeqs")?;
            set(&mut data, "shadowedRange", range)?;
            set(&mut data, "shadowedSeqs", values)?;
        }
        "session/title" | "session/title-llm-request" => {
            let values = references(&data, "messageSeqs")?;
            set(&mut data, "messageSeqs", values)?;
        }
        "image/offload" => {
            let targets: Vec<Box<RawValue>> = read(&data, "targets")?;
            let targets = targets
                .iter()
                .map(|target| {
                    let mut fields = object(target)?;
                    remap_fields(&mut fields, &["seq"])?;
                    Ok(fields)
                })
                .collect::<Result<Vec<_>, String>>()?;
            set(&mut data, "targets", targets)?;
        }
        _ => unreachable!(),
    }
    set(row, "data", data)
}

pub fn convert_v3_rows(
    header: &Header,
    declared_source_cut: Option<usize>,
    events: &[String],
    historical_children: &[super::HistoricalChild],
) -> Result<V3Rows, String> {
    if header.stored_version != 3 {
        return Err("Expected a format V3 Session".into());
    }
    let mut last_time =
        serde_json::value::to_raw_value(&header.created_at).map_err(|error| error.to_string())?;
    let mut cut = (!header.seeded).then_some((0, 0));
    let mut own_catalogs = Vec::new();
    let mut foreign_delivery = None;
    let mut mapping = Vec::with_capacity(events.len());
    let mut output = Vec::with_capacity(events.len());
    let mut turn: Option<f64> = None;
    let mut step_open = false;
    let mut next_turn_spliced = false;

    for (source, event) in events.iter().enumerate() {
        let raw =
            serde_json::from_str::<Box<RawValue>>(event).map_err(|error| error.to_string())?;
        let mut row = object(&raw)?;
        if count(&row, "seq")? != source {
            return Err("V3 source events must be dense".into());
        }
        let time: f64 = read(&row, "time")?;
        if time.fract() != 0.0 || time.abs() > 9_007_199_254_740_991.0 {
            return Err("V3 event time must be a safe integer".into());
        }
        last_time = required(&row, "time")?.to_owned();
        let kind: WireText = read(&row, "type")?;
        let event_name = String::from_utf16(&kind.0).unwrap_or_default();
        let data_raw = required(&row, "data")?;
        let data = object(data_raw).ok();
        let data_turn = data
            .as_ref()
            .and_then(|fields| read::<f64>(fields, "turn").ok());
        if event_name == "turn/start" && !step_open && next_turn_spliced {
            if let Some(previous) = turn.filter(|turn| data_turn == Some(turn + 1.0)) {
                output.push(
                    serde_json::json!({
                        "type": "turn/end", "seq": output.len(), "time": time as i64,
                        "data": {"turn": previous, "reason": {"kind": "interrupted"}}
                    })
                    .to_string(),
                );
            }
        }
        next_turn_spliced = event_name == "agent/inbox/spliced"
            && data.as_ref().is_some_and(|data| {
                is(data, "target", "next-turn")
                    && read::<Vec<Box<RawValue>>>(data, "inserted")
                        .is_ok_and(|entries| !entries.is_empty())
            });
        match event_name.as_str() {
            "turn/start" if data_turn.is_some() => turn = data_turn,
            "turn/end" => turn = None,
            "step/start" => step_open = true,
            "step/end" => step_open = false,
            _ => {}
        }

        let target = output.len();
        if event_name == "session/end-seed"
            && data
                .as_ref()
                .is_some_and(|data| read::<bool>(data, "inherited") == Ok(true))
        {
            if !header.seeded {
                return Err("Unseeded V3 Session contains an inherited seed marker".into());
            }
            cut = Some((source, target));
            own_catalogs.clear();
        } else if event_name == "subagent/catalog" {
            own_catalogs.push(data_raw.to_owned());
        }

        if event_name == "session-log-deepseek/delivery-accepted" {
            let fields = data.as_ref().ok_or("Delivery data must be an object")?;
            let version = if fields.contains_key("sessionFormatVersion") {
                count(fields, "sessionFormatVersion")?
            } else {
                0
            };
            if version == 4 {
                return Err("V3 delivery marker claims V4".into());
            }
            if version == 3 {
                if count(fields, "throughSeq")? >= source {
                    return Err("Delivery throughSeq must precede its marker".into());
                }
                let id = text(fields, "sessionId")
                    .filter(|id| !id.0.is_empty())
                    .ok_or("Delivery requires a nonempty Session id")?;
                if id.0 != header.id.0 {
                    foreign_delivery = Some(source);
                }
            }
        }

        if super::v3_events::EVENT_TYPES.contains(&event_name.as_str()) {
            if target != source {
                remap(&mut row, &event_name, &mapping)?;
            }
            super::v3_messages::convert_messages(&mut row, &event_name, source, target)?;
        } else if read::<bool>(&row, "ignorable") == Ok(true) {
            set(&mut row, "type", namespaced("plugin:", &kind))?;
        } else {
            return Err(format!(
                "Unknown required V3 event at seq {source}: {}",
                required(&row, "type")?.get()
            ));
        }
        if target != source {
            set(&mut row, "seq", target)?;
        }
        mapping.push(target);
        output.push(serde_json::to_string(&row).map_err(|error| error.to_string())?);
    }

    let (source_cut, target_cut) = cut.ok_or("Seeded V3 Session lacks an inherited seed marker")?;
    if declared_source_cut.is_some_and(|declared| declared != source_cut) {
        return Err("V3 inherited cut disagrees with its source marker".into());
    }
    if foreign_delivery.is_some_and(|seq| header.parent.is_none() || seq >= source_cut) {
        return Err("Current-generation delivery marker names the wrong Session".into());
    }
    super::v3_catalog::append_catalogs(
        &header.id,
        &mut output,
        &last_time,
        &own_catalogs,
        historical_children,
    )?;
    Ok(V3Rows {
        events: output,
        inherited_event_count: target_cut,
        source_inherited_event_count: source_cut,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    #[test]
    fn remaps_known_references_but_preserves_opaque_coordinates() {
        let header = Header {
            version: 4,
            stored_version: 3,
            id: WireText::from("session"),
            created_at: 0,
            cwd: None,
            parent: None,
            seeded: false,
            origin: None,
            delegation_depth: 0,
            agent_preset: None,
        };
        let events = [
            json!({"type":"turn/start","time":0,"seq":0,"data":{"turn":0}}),
            json!({"type":"agent/inbox/spliced","time":1,"seq":1,"data":{
                "target":"next-turn","inserted":[{"role":"user","content":[]}]
            }}),
            json!({"type":"turn/start","time":2,"seq":2,"data":{"turn":1}}),
            json!({"type":"command/done","time":3,"seq":3,"data":{"sourceEventSeq":2}}),
            json!({"type":"custom","time":4,"seq":4,"data":{},"ignorable":true,"sourceEventSeqs":[99]}),
        ].map(|event| event.to_string());
        let converted = convert_v3_rows(&header, Some(0), &events, &[]).unwrap();
        let rows: Vec<Value> = converted
            .events
            .iter()
            .map(|event| serde_json::from_str(event).unwrap())
            .collect();
        assert_eq!(rows[2]["type"], "turn/end");
        assert_eq!(rows[2]["data"]["reason"]["kind"], "interrupted");
        assert_eq!(rows[3]["seq"], 3);
        assert_eq!(rows[4]["data"]["sourceEventSeq"], 3);
        assert_eq!(rows[5]["type"], "plugin:custom");
        assert_eq!(rows[5]["sourceEventSeqs"], json!([99]));
    }
}
