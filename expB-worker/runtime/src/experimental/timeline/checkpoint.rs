//! Port of `src/checkpoint.ts`: the portable `dsh-timeline-tree` file format.

use serde::Serialize;
use serde_json::{Map, Value};

use super::json::{js_number_value, stringify_pretty};
use super::records::{
    new_id, parse_annotation_text, parse_id, parse_priority, parse_revision, parse_timestamp,
    to_value, Annotation, Reply, Status, Target, Task, TaskPatch, Tree, STATUSES,
};
use super::tasks::{patch_tasks, record_task_history};
use super::zod::Check;

/// Maximum encoded size of an imported task tree.
pub const CHECKPOINT_BYTES: usize = 2 * 1024 * 1024;

/// One saved discussion.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Discussion {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply: Option<DiscussionReply>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscussionReply {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<f64>,
}

/// Portable version-one plan data.
#[derive(Clone, Debug, PartialEq)]
pub struct Checkpoint {
    pub title: String,
    pub description: Option<String>,
    pub elapsed_ms: Option<f64>,
    pub discussions: Option<Vec<Discussion>>,
    pub metadata: Option<Map<String, Value>>,
    pub tasks: Vec<Task>,
}

/// `new Date(ms).toISOString()`; `Err` is the `RangeError` message.
pub fn iso_string(ms: f64) -> Result<String, String> {
    if !ms.is_finite() || ms.abs() > 8.64e15 {
        return Err("Invalid time value".into());
    }
    let ms = ms.trunc() as i64;
    let days = ms.div_euclid(86_400_000);
    let in_day = ms.rem_euclid(86_400_000);
    // Civil date from days since the epoch (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    let year_text = if (0..=9999).contains(&year) {
        format!("{year:04}")
    } else if year < 0 {
        format!("-{:06}", -year)
    } else {
        format!("+{year:06}")
    };
    Ok(format!(
        "{year_text}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        in_day / 3_600_000,
        in_day / 60_000 % 60,
        in_day / 1000 % 60,
        in_day % 1000
    ))
}

fn opt_field<T>(
    c: &mut Check,
    map: &Map<String, Value>,
    key: &str,
    read: impl FnOnce(&mut Check, Option<&Value>) -> Option<T>,
) -> Option<Option<T>> {
    match map.get(key) {
        None => Some(None),
        some => c.at(key, |c| read(c, some)).map(Some),
    }
}

struct InputTask {
    patch: TaskPatch,
    priority: Option<String>,
    history: Vec<Value>,
}

fn parse_input_task(c: &mut Check, value: Option<&Value>) -> Option<InputTask> {
    let map = c.object(value)?;
    let before = c.issues.len();
    let id = c.at("id", |c| parse_id(c, map.get("id")));
    let parent = opt_field(c, map, "parent", |c, v| {
        if v == Some(&Value::Null) {
            return Some(None);
        }
        parse_id(c, v).map(Some)
    });
    let title = c.at("title", |c| {
        c.text(map.get("title"), true, Some(1), Some(120))
    });
    let description = opt_field(c, map, "description", |c, v| {
        c.text(v, false, None, Some(320))
    });
    let status = opt_field(c, map, "status", |c, v| c.one_of(v, &STATUSES));
    let done = opt_field(c, map, "done", |c, v| c.done_pair(v));
    let weight = opt_field(c, map, "weight", |c, v| {
        c.num(v, false, Some((0.0, false)), None)
    });
    let note = opt_field(c, map, "note", |c, v| c.text(v, false, None, Some(400)));
    let details = opt_field(c, map, "details", |c, v| c.text(v, false, None, Some(4000)));
    let priority = opt_field(c, map, "priority", parse_priority);
    let history = opt_field(c, map, "history", |c, v| {
        super::records::parse_array(c, v, None, None, parse_revision)
    });
    c.strict(
        map,
        &[
            "id",
            "parent",
            "title",
            "description",
            "status",
            "done",
            "weight",
            "note",
            "details",
            "priority",
            "history",
        ],
    );
    if c.issues.len() != before {
        return None;
    }
    Some(InputTask {
        patch: TaskPatch {
            id: id?,
            parent: parent?,
            title: Some(title?),
            description: description?,
            status: status?.and_then(|s| Status::parse(&s)),
            done: done?,
            time_share: weight?,
            note: note?,
            details: details?,
            ..TaskPatch::default()
        },
        priority: priority?.flatten(),
        history: history?.unwrap_or_default(),
    })
}

fn parse_discussion(c: &mut Check, value: Option<&Value>) -> Option<Discussion> {
    let map = c.object(value)?;
    let before = c.issues.len();
    let task = opt_field(c, map, "task", parse_id);
    let text = c.at("text", |c| parse_annotation_text(c, map.get("text")));
    let created_at = opt_field(c, map, "createdAt", parse_timestamp);
    let reply = opt_field(c, map, "reply", |c, v| {
        let map = c.object(v)?;
        let before = c.issues.len();
        let text = c.at("text", |c| parse_annotation_text(c, map.get("text")));
        let created_at = opt_field(c, map, "createdAt", parse_timestamp);
        c.strict(map, &["text", "createdAt"]);
        if c.issues.len() != before {
            return None;
        }
        Some(DiscussionReply {
            text: text?,
            created_at: created_at?,
        })
    });
    c.strict(map, &["task", "text", "createdAt", "reply"]);
    if c.issues.len() != before {
        return None;
    }
    Some(Discussion {
        task: task?,
        text: text?,
        created_at: created_at?,
        reply: reply?,
    })
}

impl Checkpoint {
    /// `Checkpoint.fromString`: size limit, `JSON.parse`, then [`Checkpoint::from_json`].
    pub fn from_string(text: &str) -> Result<Self, String> {
        if text.len() > CHECKPOINT_BYTES {
            return Err("Timeline checkpoint exceeds 2 MiB".into());
        }
        // `JSON.parse(text)`: V8's SyntaxError message, or the stack overflow the original's
        // recursive validation meets a few thousand levels down.
        if let Some(error) = super::json::json_parse_error(text) {
            return Err(error.trim_start_matches("SyntaxError: ").to_owned());
        }
        let Some(value) = crate::experimental::liveshare_protocol::js_json::parse(text) else {
            return Err("Maximum call stack size exceeded".into());
        };
        Self::from_json(&value)
    }

    /// `Checkpoint.fromJson`: the schema's first issue, then the same graph checks as task edits.
    pub fn from_json(input: &Value) -> Result<Self, String> {
        let mut c = Check::new();
        let parsed = (|| {
            let map = c.object(Some(input))?;
            let before = c.issues.len();
            c.at("format", |c| {
                c.literal(map.get("format"), &"dsh-timeline-tree".into())
            });
            c.at("version", |c| {
                c.literal(map.get("version"), &Value::from(1))
            });
            let title = c.at("title", |c| {
                c.text(map.get("title"), true, Some(1), Some(120))
            });
            let description = opt_field(&mut c, map, "description", |c, v| {
                c.text(v, false, None, Some(320))
            });
            let elapsed = opt_field(&mut c, map, "elapsedMs", |c, v| {
                c.num(
                    v,
                    false,
                    Some((0.0, true)),
                    Some((9_007_199_254_740_991.0, true)),
                )
            });
            let tasks = c.at("tasks", |c| {
                super::records::parse_array(c, map.get("tasks"), None, Some(1000), parse_input_task)
            });
            let discussions = opt_field(&mut c, map, "discussions", |c, v| {
                super::records::parse_array(c, v, None, Some(10000), parse_discussion)
            });
            let metadata = opt_field(&mut c, map, "metadata", |c, v| c.object(v).cloned());
            c.strict(
                map,
                &[
                    "format",
                    "version",
                    "title",
                    "description",
                    "elapsedMs",
                    "tasks",
                    "discussions",
                    "metadata",
                ],
            );
            if c.issues.len() != before {
                return None;
            }
            Some((
                title?,
                description?,
                elapsed?,
                tasks?,
                discussions?,
                metadata?,
            ))
        })();
        let Some((title, description, elapsed_ms, input_tasks, discussions, metadata)) =
            parsed.filter(|_| c.ok())
        else {
            let detail = c.issues.first().map_or(String::new(), |issue| {
                let path: Vec<String> = issue["path"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|p| match p {
                        Value::String(s) => s.clone(),
                        other => super::json::stringify(other),
                    })
                    .collect();
                format!(
                    "{}: {}",
                    if path.is_empty() {
                        String::new()
                    } else {
                        format!(" ({})", path.join("."))
                    },
                    issue["message"].as_str().unwrap_or("")
                )
            });
            return Err(format!("Invalid Timeline checkpoint{detail}"));
        };
        let tasks = if input_tasks.is_empty() {
            Vec::new()
        } else {
            let patches: Vec<TaskPatch> = input_tasks.iter().map(|t| t.patch.clone()).collect();
            patch_tasks(&[], &patches, 0.0, 1000, true)?
                .into_iter()
                .map(|mut task| {
                    if let Some(input) = input_tasks.iter().rev().find(|t| t.patch.id == task.id) {
                        task.priority = input.priority.clone();
                        task.history = input.history.clone();
                    }
                    task
                })
                .collect()
        };
        if discussions.as_ref().is_some_and(|notes| {
            notes.iter().any(|note| {
                note.task
                    .as_ref()
                    .is_some_and(|task| !tasks.iter().any(|t| &t.id == task))
            })
        }) {
            return Err("Timeline checkpoint discussion refers to an unknown task".into());
        }
        Ok(Self {
            title,
            description,
            elapsed_ms,
            discussions,
            metadata,
            tasks,
        })
    }

    /// `Checkpoint.fromTree`: one tree and its ordinary user discussions, without live requests.
    pub fn from_tree(
        tree: &Tree,
        annotations: &[Annotation],
        now: f64,
        session_id: &str,
        plugin_version: Option<&str>,
    ) -> Result<Self, String> {
        let last = crate::scalar_ops::max(
            &std::iter::once(tree.created_at)
                .chain(tree.tasks.iter().map(|t| t.updated_at))
                .collect::<Vec<_>>(),
        );
        let done = tree
            .tasks
            .iter()
            .all(|t| matches!(t.status, Status::Done | Status::Retired));
        let end = if done { last } else { now };
        let mut metadata = Map::new();
        metadata.insert("plugin".into(), "@deepseek-ai/dsh-timeline".into());
        if let Some(version) = plugin_version {
            metadata.insert("pluginVersion".into(), version.into());
        }
        metadata.insert("exportedAt".into(), iso_string(now)?.into());
        metadata.insert("sourceSessionId".into(), session_id.into());
        metadata.insert("sourceTreeId".into(), tree.id.clone().into());
        metadata.insert("treeCreatedAt".into(), iso_string(tree.created_at)?.into());
        metadata.insert("lastTaskUpdatedAt".into(), iso_string(last)?.into());
        let discussions = annotations
            .iter()
            .filter(|note| note.control.is_none() && note.target.tree() == Some(tree.id.as_str()))
            .map(|note| Discussion {
                task: match &note.target {
                    Target::Task { task, .. } => Some(task.clone()),
                    _ => None,
                },
                text: note.text.clone(),
                created_at: Some(note.created_at),
                reply: note.reply.as_ref().map(|reply| DiscussionReply {
                    text: reply.text.clone(),
                    created_at: Some(reply.created_at),
                }),
            })
            .collect();
        Ok(Self {
            title: tree.title.clone(),
            description: (!tree.description.is_empty()).then(|| tree.description.clone()),
            elapsed_ms: Some(crate::scalar_ops::max(&[0.0, end - tree.created_at])),
            discussions: Some(discussions),
            metadata: Some(metadata),
            tasks: tree.tasks.clone(),
        })
    }

    /// `toJson()`: canonical readable fields without metadata.
    pub fn to_json(&self) -> Value {
        let parents: std::collections::HashSet<Option<&str>> = self
            .tasks
            .iter()
            .filter(|t| t.status != Status::Retired)
            .map(|t| t.parent.as_deref())
            .collect();
        let mut out = Map::new();
        out.insert("format".into(), "dsh-timeline-tree".into());
        out.insert("version".into(), 1.into());
        out.insert("title".into(), self.title.clone().into());
        if let Some(d) = self.description.as_ref().filter(|d| !d.is_empty()) {
            out.insert("description".into(), d.clone().into());
        }
        if let Some(e) = self.elapsed_ms.filter(|e| *e != 0.0 && !e.is_nan()) {
            out.insert("elapsedMs".into(), js_number_value(e));
        }
        let tasks = self
            .tasks
            .iter()
            .map(|task| {
                let group = parents.contains(&Some(task.id.as_str()));
                let mut t = Map::new();
                t.insert("id".into(), task.id.clone().into());
                t.insert("title".into(), task.title.clone().into());
                if let Some(parent) = &task.parent {
                    t.insert("parent".into(), parent.clone().into());
                }
                if !task.description.is_empty() {
                    t.insert("description".into(), task.description.clone().into());
                }
                if !(group || task.status == Status::Pending) {
                    t.insert("status".into(), task.status.as_str().into());
                }
                if !(group || (task.done[0] == 0.0 && task.done[1] == 1.0)) {
                    t.insert(
                        "done".into(),
                        Value::Array(vec![
                            js_number_value(task.done[0]),
                            js_number_value(task.done[1]),
                        ]),
                    );
                }
                if task.time_share != 1.0 {
                    t.insert("weight".into(), js_number_value(task.time_share));
                }
                if !task.note.is_empty() {
                    t.insert("note".into(), task.note.clone().into());
                }
                if !task.details.is_empty() {
                    t.insert("details".into(), task.details.clone().into());
                }
                if let Some(priority) = &task.priority {
                    t.insert("priority".into(), priority.clone().into());
                }
                if !task.history.is_empty() {
                    t.insert("history".into(), Value::Array(task.history.clone()));
                }
                Value::Object(t)
            })
            .collect();
        out.insert("tasks".into(), Value::Array(tasks));
        if let Some(d) = self.discussions.as_ref().filter(|d| !d.is_empty()) {
            out.insert("discussions".into(), to_value(d));
        }
        Value::Object(out)
    }

    /// `toString()`: the complete JSON export, refused above 2 MiB.
    pub fn to_text(&self) -> Result<String, String> {
        let mut value = self.to_json();
        if let (Value::Object(map), Some(metadata)) = (&mut value, &self.metadata) {
            map.insert("metadata".into(), Value::Object(metadata.clone()));
        }
        let text = format!("{}\n", stringify_pretty(&value));
        if text.len() > CHECKPOINT_BYTES {
            return Err("Timeline checkpoint exceeds 2 MiB".into());
        }
        Ok(text)
    }

    /// `restore(id, now)`: detached identities; active leaves pause until an explicit continuation.
    pub fn restore(&self, id: &str, now: f64) -> Result<Restored, String> {
        let saved = self.tasks.clone();
        let parents: std::collections::HashSet<Option<&str>> = self
            .tasks
            .iter()
            .filter(|t| t.status != Status::Retired)
            .map(|t| t.parent.as_deref())
            .collect();
        let active: Vec<&Task> = self
            .tasks
            .iter()
            .filter(|t| !parents.contains(&Some(t.id.as_str())) && t.status == Status::Active)
            .collect();
        let paused = if active.is_empty() {
            saved.clone()
        } else {
            let patches: Vec<TaskPatch> = active
                .iter()
                .map(|t| TaskPatch {
                    id: t.id.clone(),
                    status: Some(Status::Paused),
                    note: Some(if t.note.is_empty() {
                        "Imported checkpoint; awaiting continuation.".into()
                    } else {
                        t.note.clone()
                    }),
                    ..TaskPatch::default()
                })
                .collect();
            patch_tasks(&saved, &patches, now, 1000, false)?
        };
        let tasks = record_task_history(&saved, &paused, now)
            .into_iter()
            .map(|mut t| {
                t.created_at = now;
                t.updated_at = now;
                t
            })
            .collect();
        // `treeId.parse(id)` throws the ZodError.
        let mut check = Check::new();
        let selected = match parse_id(&mut check, Some(&Value::from(id))) {
            Some(selected) if check.ok() => selected,
            _ => return Err(super::zod::error_message(&check.issues)),
        };
        let annotations = self
            .discussions
            .iter()
            .flatten()
            .map(|note| Annotation {
                id: new_id("note", None),
                target: match &note.task {
                    None => Target::Tree {
                        tree: selected.clone(),
                    },
                    Some(task) => Target::Task {
                        tree: selected.clone(),
                        task: task.clone(),
                    },
                },
                text: note.text.clone(),
                created_at: note.created_at.unwrap_or(now),
                reply: note.reply.as_ref().map(|r| Reply {
                    text: r.text.clone(),
                    created_at: r.created_at.unwrap_or(now),
                }),
                control: None,
            })
            .collect();
        Ok(Restored {
            tree: Tree {
                id: selected,
                title: self.title.clone(),
                description: self.description.clone().unwrap_or_default(),
                tasks,
                created_at: crate::scalar_ops::max(&[0.0, now - self.elapsed_ms.unwrap_or(0.0)]),
                last_task_update: None,
            },
            annotations,
            resume: active.iter().map(|t| t.id.clone()).collect(),
        })
    }
}

/// A restored tree, its notes, and the leaves that were active at the checkpoint.
#[derive(Clone, Debug, PartialEq)]
pub struct Restored {
    pub tree: Tree,
    pub annotations: Vec<Annotation>,
    pub resume: Vec<String>,
}
