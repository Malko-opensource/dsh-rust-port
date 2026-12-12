//! packages/boot/plugin-manager/src/patch.ts: comment-preserving edits of a
//! plugin entry's `disabled` switch in the profile's `cordis.patch.yml`.
//! Values are changed with `yaml_edit`; removing and appending a plain
//! switch in a block sequence edit the text, moving the removed item's
//! comment the way the `yaml` package's `deleteIn` does.
use super::failure::Failure;
use super::profile::{self, ProfileFacts, Row};
use super::yaml_nodes::{self, scalar_text, Node};
use serde_json::Value;
use std::str::FromStr;

/// One block-sequence document as lines: each item with the comment and
/// blank lines above it, then what follows the last item.
struct Lines {
    items: Vec<(String, String)>,
    tail: String,
}

fn block_lines(text: &str) -> Option<Lines> {
    let mut items: Vec<(String, String)> = Vec::new();
    let mut trivia = String::new();
    let mut seen_item = false;
    for line in text.split_inclusive('\n') {
        let blank_or_comment = line.trim().is_empty() || line.starts_with('#');
        if line.starts_with("- ") || line.trim_end() == "-" {
            items.push((std::mem::take(&mut trivia), line.to_owned()));
            seen_item = true;
        } else if blank_or_comment {
            trivia.push_str(line);
        } else if seen_item && line.starts_with([' ', '\t']) {
            let last = items.last_mut().expect("item");
            last.1.push_str(&trivia);
            trivia.clear();
            last.1.push_str(line);
        } else {
            return None;
        }
    }
    if !seen_item {
        return None;
    }
    Some(Lines { items, tail: trivia })
}

fn render(lines: &Lines) -> String {
    let mut out = String::new();
    for (comment, content) in &lines.items {
        out.push_str(comment);
        out.push_str(content);
    }
    out.push_str(&lines.tail);
    out
}

/// Delete item `index`, moving its comment to the following item, above an
/// emptied sequence, or after the remaining items.
fn delete_item(text: &str, index: usize) -> Result<String, Failure> {
    let mut lines = block_lines(text).ok_or("Profile patch must be a YAML sequence")?;
    let (comment, _) = lines.items.remove(index);
    if index < lines.items.len() {
        lines.items[index].0.insert_str(0, &comment);
        return Ok(render(&lines));
    }
    if lines.items.is_empty() {
        let tail = if lines.tail.is_empty() { String::new() } else { format!("\n{}", lines.tail.trim_start_matches('\n')) };
        return Ok(format!("{comment}[]\n{tail}"));
    }
    let moved = format!("{comment}{}", lines.tail);
    let mut out = render(&Lines { items: lines.items, tail: String::new() });
    if !moved.trim().is_empty() {
        out.push('\n');
        out.push_str(moved.trim_start_matches('\n'));
    }
    Ok(out)
}

/// Append `{ id, disabled }` after the existing items.
fn append_switch(text: &str, id: &str, disabled: bool) -> Result<String, Failure> {
    let item = format!("- id: {}\n  disabled: {disabled}\n", scalar_text(id));
    if let Some(mut lines) = block_lines(text) {
        let tail = std::mem::take(&mut lines.tail);
        let mut out = render(&lines);
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(&item);
        out.push_str(&tail);
        return Ok(out);
    }
    // An empty flow sequence (`[]`), with any comments around it.
    let mut out = String::new();
    let mut replaced = false;
    for line in text.split_inclusive('\n') {
        if !replaced && line.trim() == "[]" {
            out.push_str(&item);
            replaced = true;
        } else {
            out.push_str(line);
        }
    }
    if !replaced {
        let document = yaml_edit::Document::from_str(text).map_err(|e| Failure::Other(e.to_string()))?;
        let sequence = document.as_sequence().ok_or("Profile patch must be a YAML sequence")?;
        let node = yaml_edit::Document::from_str(&item)
            .ok()
            .and_then(|d| d.as_sequence())
            .and_then(|s| s.get(0))
            .ok_or("could not create YAML node")?;
        sequence.push(node);
        return Ok(document.to_string());
    }
    Ok(out)
}

/// Set the `disabled` value of item `index`.
fn set_disabled(text: &str, index: usize, disabled: bool) -> Result<String, Failure> {
    let document = yaml_edit::Document::from_str(text).map_err(|e| Failure::Other(e.to_string()))?;
    let sequence = document.as_sequence().ok_or("Profile patch must be a YAML sequence")?;
    let item = sequence.get(index).and_then(|node| node.as_mapping().cloned()).ok_or("expected a writable YAML mapping")?;
    item.set("disabled", disabled);
    let mut out = document.to_string();
    if !out.ends_with('\n') {
        out.push('\n');
    }
    Ok(out)
}

fn scalar_bool(node: Option<&Node>) -> Option<bool> {
    match node {
        Some(Node::Scalar { value, plain: true, tagged: false, .. }) => match value.as_str() {
            "true" | "True" | "TRUE" => Some(true),
            "false" | "False" | "FALSE" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

/// `writePluginEnabled(profile, id, name, enabled)`: whether the file changed.
pub fn write_plugin_enabled(profile: &ProfileFacts, id: &str, name: &str, enabled: bool) -> Result<bool, Failure> {
    let filename = &profile.patch_path;
    let text = match std::fs::read_to_string(filename) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => "[]\n".to_owned(),
        Err(error) => return Err(Failure::Other(super::io_message(&error, "open", filename))),
    };
    let root = yaml_nodes::parse(&text).map_err(Failure::Other)?;
    let Some(Node::Seq { items, .. }) = root else { return Err("Profile patch must be a YAML sequence".into()) };
    let patches: Vec<Row> = profile::read_patch_file(filename).map_err(Failure::Other)?;
    let bundle_patches = profile::read_bundle_patches(profile).map_err(Failure::Other)?;
    let target = items.iter().enumerate().rev().find(|(_, item)| {
        let Node::Map { .. } = item else { return false };
        if item.get("id").and_then(Node::as_str) != Some(id) || item.get("insert").is_some() {
            return false;
        }
        match item.get("name").and_then(Node::as_str) {
            None | Some("") => true,
            Some(expected) => expected == name,
        }
    });
    let implied = |index: usize| -> Result<bool, Failure> {
        let mut all = bundle_patches.clone();
        all.extend(patches.iter().enumerate().filter(|(i, _)| *i != index).map(|(_, p)| p.clone()));
        let rows = profile::flatten(&profile::compose_entries(&all).map_err(Failure::Other)?);
        Ok(rows.iter().rev().find(|row| row.get("id").and_then(Value::as_str) == Some(id)).is_some_and(|row| {
            row.get("disabled").cloned().unwrap_or(Value::Bool(false)) == Value::Bool(!enabled)
        }))
    };
    let output = match target {
        Some((index, item @ Node::Map { anchored, pairs, .. })) => {
            let only_switch = !anchored
                && pairs.iter().all(|(key, value)| {
                    matches!(key, Node::Scalar { anchored: false, .. })
                        && matches!(value, Node::Scalar { anchored: false, .. })
                        && matches!(key.as_str(), Some("id" | "disabled"))
                });
            if only_switch && implied(index)? {
                delete_item(&text, index)?
            } else if scalar_bool(item.get("disabled")) == Some(!enabled) {
                return Ok(false);
            } else {
                set_disabled(&text, index, !enabled)?
            }
        }
        _ => {
            if implied(items.len())? {
                return Ok(false);
            }
            append_switch(&text, id, !enabled)?
        }
    };
    crate::atomic_write::write_file_atomic(filename, output.as_bytes(), 0o600, None)
        .map_err(|e| Failure::Other(super::io_message(&e, "open", filename)))?;
    Ok(true)
}

#[cfg(test)]
mod tests;
