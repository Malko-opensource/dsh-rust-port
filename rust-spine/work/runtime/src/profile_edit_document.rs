use crate::entry_yaml::editor_item;
use crate::profile_editor::{not_inserted, same, Patch, NOT_A_SEQUENCE};
use crate::profile_yaml;
use serde_json::{json, Value};
use std::str::FromStr;
use yaml_edit::{Document, Sequence, YamlNode};

pub(crate) enum Edit<'a> {
    Replace {
        id: &'a str,
        name: &'a str,
        next: &'a Value,
        reset: bool,
    },
    Insert {
        id: &'a str,
        name: &'a str,
        config: &'a Value,
    },
    Remove(&'a str),
}

enum Change {
    Add(Value),
    Drop(usize),
    SetConfig(usize, Value),
    DropConfig(usize),
    PushRow(usize, Value),
    DropRow(usize, usize),
}

fn changes(rows: &[Value], edit: Edit<'_>) -> Result<Vec<Change>, String> {
    let mut result = Vec::new();
    match edit {
        Edit::Insert { id, name, config } => {
            let node = json!({ "id":id,"name":name,"config":config });
            if rows
                .last()
                .is_some_and(|p| p.get("id").is_none() && p["insert"].is_array())
            {
                result.push(Change::PushRow(rows.len() - 1, node));
            } else {
                result.push(Change::Add(json!({ "insert":[node] })));
            }
        }
        Edit::Replace {
            id,
            name,
            next,
            reset,
        } => {
            let candidates = rows
                .iter()
                .enumerate()
                .rev()
                .filter(|(_, p)| p["id"].as_str() == Some(id) && p.get("insert").is_none());
            if reset {
                for (index, p) in candidates {
                    if p.as_object().is_some_and(|m| {
                        m.keys()
                            .all(|k| matches!(k.as_str(), "id" | "name" | "config"))
                    }) {
                        result.push(Change::Drop(index));
                    } else if p.get("config").is_some() {
                        result.push(Change::DropConfig(index));
                    }
                }
            } else if let Some((index, _)) = candidates
                .into_iter()
                .find(|(_, p)| p.get("name").is_none() || p["name"].as_str() == Some(name))
            {
                result.push(Change::SetConfig(index, next.clone()));
            } else {
                result.push(Change::Add(json!({"id":id,"name":name,"config":next})));
            }
        }
        Edit::Remove(id) => {
            let mut inserted = false;
            for (i, p) in rows.iter().enumerate().rev() {
                if let Some(list) = p["insert"].as_array() {
                    if let Some(j) = list.iter().position(|r| r["id"].as_str() == Some(id)) {
                        inserted = true;
                        result.push(if list.len() == 1 {
                            Change::Drop(i)
                        } else {
                            Change::DropRow(i, j)
                        });
                    }
                } else if p["id"].as_str() == Some(id) {
                    result.push(Change::Drop(i));
                }
            }
            if !inserted {
                return Err(not_inserted(id));
            }
        }
    }
    Ok(result)
}

impl Change {
    fn apply(&self, rows: &mut Vec<Value>) {
        match self {
            Self::Add(v) => rows.push(v.clone()),
            Self::Drop(i) => {
                rows.remove(*i);
            }
            Self::SetConfig(i, v) => rows[*i]["config"] = v.clone(),
            Self::DropConfig(i) => {
                rows[*i].as_object_mut().unwrap().shift_remove("config");
            }
            Self::PushRow(i, v) => rows[*i]["insert"].as_array_mut().unwrap().push(v.clone()),
            Self::DropRow(i, j) => {
                rows[*i]["insert"].as_array_mut().unwrap().remove(*j);
            }
        }
    }

    fn apply_nodes(&self, seq: &Sequence) -> Result<(), String> {
        let mapping = |i| {
            seq.get(i)
                .and_then(|n| n.as_mapping().cloned())
                .ok_or("expected a writable YAML mapping")
        };
        let list = |i| {
            mapping(i)?
                .get_sequence("insert")
                .ok_or("expected a writable YAML insert sequence")
        };
        match self {
            Self::Add(v) => seq.push(node(v)?),
            Self::Drop(i) => {
                seq.remove(*i).ok_or("missing YAML item")?;
            }
            Self::SetConfig(i, v) => mapping(*i)?.set("config", node(v)?),
            Self::DropConfig(i) => {
                mapping(*i)?.remove("config");
            }
            Self::PushRow(i, v) => list(*i)?.push(node(v)?),
            Self::DropRow(i, j) => {
                list(*i)?.remove(*j).ok_or("missing YAML insert item")?;
            }
        }
        Ok(())
    }
}

fn node(v: &Value) -> Result<YamlNode, String> {
    Document::from_str(&editor_item(v))
        .map_err(|e| e.to_string())?
        .as_sequence()
        .and_then(|s| s.get(0))
        .ok_or_else(|| "could not create YAML node".into())
}

// When rows already use the owner's serialization the only extra syntax can be comments
// or blank lines between them. Keep each comment with the following row as in deleteItem.
fn commented_rows(source: &str, rows: &[Value], operations: &[Change]) -> Option<String> {
    let mut rest = source;
    let mut comments = Vec::new();
    let mut updated = rows.to_vec();
    fn trivia<'a>(rest: &mut &'a str) -> &'a str {
        let start = *rest;
        let count = start
            .split_inclusive('\n')
            .take_while(|line| line.starts_with('#') || line.trim().is_empty())
            .map(str::len)
            .sum();
        *rest = &start[count..];
        &start[..count]
    }
    for row in rows {
        comments.push(trivia(&mut rest).to_owned());
        rest = rest.strip_prefix(&editor_item(row))?;
    }
    let mut empty_prefix = String::new();
    if rows.is_empty() {
        empty_prefix.push_str(trivia(&mut rest));
        rest = rest.strip_prefix("[]")?;
        rest = rest.strip_prefix('\n').unwrap_or(rest);
    }
    let mut tail = trivia(&mut rest).to_owned();
    if !rest.is_empty() {
        return None;
    }
    for op in operations {
        match op {
            Change::Add(_) => comments.push(std::mem::take(&mut empty_prefix)),
            Change::Drop(i) => {
                let prior = comments.remove(*i);
                if let Some(next) = comments.get_mut(*i) {
                    next.insert_str(0, &prior);
                } else if comments.is_empty() {
                    empty_prefix = prior;
                } else if !prior.is_empty() {
                    tail = format!(
                        "\n{}{}",
                        prior.trim_start_matches('\n'),
                        tail.trim_start_matches('\n')
                    );
                }
            }
            _ => {}
        }
        op.apply(&mut updated);
    }
    let mut text = String::new();
    if updated.is_empty() {
        text.push_str(&empty_prefix);
        text.push_str("[]\n");
    }
    for (row, comment) in updated.iter().zip(comments) {
        text.push_str(&comment);
        text.push_str(&editor_item(row));
    }
    text.push_str(&tail);
    Some(text)
}

pub(crate) fn rewrite(source: &str, edit: Edit<'_>) -> Result<(String, Vec<Patch>), String> {
    let Value::Array(mut rows) = profile_yaml::document(source)? else {
        return Err(NOT_A_SEQUENCE.into());
    };
    let ops = changes(&rows, edit)?;
    let normalized = source.replace("\r\n", "\n");
    let output = match commented_rows(&normalized, &rows, &ops) {
        Some(content) => content,
        None => {
            let doc = Document::from_str(&normalized).map_err(|e| e.to_string())?;
            let seq = doc.as_sequence().ok_or(NOT_A_SEQUENCE)?;
            for op in &ops {
                op.apply_nodes(&seq)?;
            }
            let mut text = doc.to_string();
            if seq.is_empty() && !text.lines().any(|l| l.trim_start().starts_with("[]")) {
                text.push_str("[]\n");
            }
            if !text.ends_with('\n') {
                text.push('\n');
            }
            text
        }
    };
    for op in &ops {
        op.apply(&mut rows);
    }
    let patches = profile_yaml::patches(&output)?;
    if patches.len() != rows.len()
        || !patches
            .iter()
            .zip(&rows)
            .all(|(p, r)| same(&Value::Object(p.clone()), r))
    {
        return Err("The rewritten YAML does not preserve the requested profile entries".into());
    }
    Ok((output, patches))
}
