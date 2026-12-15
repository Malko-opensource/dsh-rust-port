//! Program images (`program-images.ts`): tool values that reference their
//! result images through `{ type: 'image', attachment }` entries, such as
//! admitted MCP image blocks, reach the program as program images.
use crate::plugins::ptc::seam::PtcValue;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

/// `substituteProgramImages(value, images, image)`: replace each image entry
/// whose attachment is one of the finalized result images (`images` are the
/// image blocks of the finalized content). Entries naming another attachment
/// stay JSON. `image` creates the program value for one finalized reference,
/// or `None` when the program cannot read it; an `Err` is the original's
/// throw. Returns `None` unless every finalized image was substituted.
pub fn substitute_program_images(
    value: &Value,
    images: &[Value],
    image: &mut dyn FnMut(&Value) -> Result<Option<PtcValue>, String>,
) -> Result<Option<PtcValue>, String> {
    let refs: HashMap<String, &Value> = images
        .iter()
        .map(|block| (attachment_id_text(&block["attachment"]["attachmentId"]), &block["attachment"]))
        .collect();
    let mut substituted = HashSet::new();
    let mut unreadable = HashSet::new();
    let mapped = map_image_entries(value, &mut |attachment_id| {
        let Some(reference) = refs.get(attachment_id) else { return Ok(None) };
        let program_image = image(reference)?;
        if program_image.is_none() {
            unreadable.insert(attachment_id.to_owned());
        } else {
            substituted.insert(attachment_id.to_owned());
        }
        Ok(program_image)
    })?;
    Ok((unreadable.is_empty() && substituted.len() == refs.len()).then(|| mapped.unwrap_or_else(|| PtcValue::Json(value.clone()))))
}

/// `String(block.attachment.attachmentId)`.
fn attachment_id_text(id: &Value) -> String {
    match id {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// `mapImageEntries`: `None` when nothing below `value` was replaced.
fn map_image_entries(
    value: &Value,
    replace: &mut dyn FnMut(&str) -> Result<Option<PtcValue>, String>,
) -> Result<Option<PtcValue>, String> {
    match value {
        Value::Array(items) => {
            let mut changed = false;
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                match map_image_entries(item, replace)? {
                    Some(mapped) => {
                        changed = true;
                        out.push(mapped);
                    }
                    None => out.push(PtcValue::Json(item.clone())),
                }
            }
            Ok(changed.then_some(PtcValue::Array(out)))
        }
        Value::Object(object) => {
            if object.get("type").and_then(Value::as_str) == Some("image") {
                if let Some(Value::String(id)) = object.get("attachment").and_then(|attachment| attachment.as_object()).and_then(|a| a.get("attachmentId")) {
                    if let Some(replaced) = replace(id)? {
                        return Ok(Some(replaced));
                    }
                }
            }
            let mut changed = false;
            let mut out = Vec::with_capacity(object.len());
            for (key, item) in object {
                match map_image_entries(item, replace)? {
                    Some(mapped) => {
                        changed = true;
                        out.push((key.clone(), mapped));
                    }
                    None => out.push((key.clone(), PtcValue::Json(item.clone()))),
                }
            }
            Ok(changed.then_some(PtcValue::Object(out)))
        }
        _ => Ok(None),
    }
}
