//! Port of `src/records.ts`: Timeline's durable data, its zod schemas as explicit checks, and the
//! Session record payloads.
//!
//! Every `parse_*` reader pushes the issues zod would push (same codes, paths, messages and order)
//! and returns the parsed value with zod's transforms applied (trimmed text, defaults filled).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::periods::{Activity, TimeRange};
use super::zod::Check;

/// Task status values, in schema order.
pub const STATUSES: [&str; 6] = ["pending", "active", "paused", "blocked", "done", "retired"];
/// Priority values a user can choose.
pub const PRIORITIES: [&str; 4] = ["P0", "P1", "P2", "P3"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Pending,
    Active,
    Paused,
    Blocked,
    Done,
    Retired,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        STATUSES[self as usize]
    }
    pub fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "pending" => Self::Pending,
            "active" => Self::Active,
            "paused" => Self::Paused,
            "blocked" => Self::Blocked,
            "done" => Self::Done,
            "retired" => Self::Retired,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Serial,
    Parallel,
}

/// One task or group in a plan. `history` keeps each revision as written (its key order differs
/// between revisions the host records and revisions read from a checkpoint).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: String,
    pub parent: Option<String>,
    pub title: String,
    pub description: String,
    pub status: Status,
    pub done: [f64; 2],
    pub time_share: f64,
    pub remaining: Option<f64>,
    pub mode: Mode,
    pub note: String,
    pub details: String,
    pub priority: Option<String>,
    pub created_at: f64,
    pub updated_at: f64,
    pub history: Vec<Value>,
}

/// A partial change to a task record (`patchSchema`); `None` is an omitted field.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TaskPatch {
    pub id: String,
    pub parent: Option<Option<String>>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<Status>,
    pub done: Option<[f64; 2]>,
    pub time_share: Option<f64>,
    pub remaining: Option<Option<f64>>,
    pub mode: Option<Mode>,
    pub note: Option<String>,
    pub details: Option<String>,
    pub subtree: Option<bool>,
}

/// The tasks and identifying details for one goal.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tree {
    pub id: String,
    pub title: String,
    pub description: String,
    pub tasks: Vec<Task>,
    pub created_at: f64,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub last_task_update: Option<f64>,
}

/// The tree, task, or report a note addresses.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Target {
    Tree { tree: String },
    Task { tree: String, task: String },
    Report { report: String },
}

impl Target {
    /// The tree a tree or task target names.
    pub fn tree(&self) -> Option<&str> {
        match self {
            Target::Tree { tree } | Target::Task { tree, .. } => Some(tree),
            Target::Report { .. } => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reply {
    pub text: String,
    pub created_at: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Outcome {
    /// applied | completed | unavailable | answered | superseded
    pub status: String,
    pub at: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Control {
    /// pause | resume
    pub action: String,
    /// sending | accepted | unknown
    pub delivery: String,
    pub outcome: Option<Outcome>,
}

/// A user note with an optional reply or pause/continue request.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Annotation {
    pub id: String,
    pub target: Target,
    pub text: String,
    pub created_at: f64,
    pub reply: Option<Reply>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub control: Option<Control>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub progress: Vec<String>,
    pub uncertainties: Vec<String>,
    pub user_actions: Vec<String>,
}

/// A saved interval or rollup report.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub id: String,
    pub level: f64,
    pub start: f64,
    pub end: f64,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub created_at: Option<f64>,
    pub policy: String,
    pub children: Vec<String>,
    /// model | no-activity
    pub source: String,
    pub tool_count: f64,
    pub covered: f64,
    pub context_seq: f64,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub work_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub ranges: Option<Vec<TimeRange>>,
    pub summary: Summary,
}

impl Report {
    pub fn coverage(&self) -> super::periods::ReportCoverage {
        super::periods::ReportCoverage {
            level: self.level,
            start: self.start,
            end: self.end,
            policy: self.policy.clone(),
            ranges: self.ranges.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReceiptTask {
    pub id: String,
    pub title: String,
    pub note: String,
    pub status: Status,
    pub before: f64,
    pub after: f64,
}

/// Changes shown in a conversation card after a task update.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskReceipt {
    pub version: u8,
    pub tree: String,
    pub title: String,
    pub branch: Option<String>,
    pub at: f64,
    pub previous_at: Option<f64>,
    pub before: f64,
    pub after: f64,
    pub total: f64,
    pub tasks: Vec<ReceiptTask>,
}

/// Task trees, reports, and discussions shown for a session.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelineView {
    pub trees: Vec<Tree>,
    pub annotations: Vec<Annotation>,
    pub active_tree_id: Option<String>,
    pub reports: Vec<Report>,
    pub error: Option<String>,
}

/// Import continuation admitted through the normal user inbox.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Continuation {
    pub id: String,
    pub text: String,
}

/// `plugin:timeline/tree` (and the base of `plugin:timeline/import`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeRecord {
    pub version: u8,
    pub session_id: String,
    pub call_id: String,
    pub tree: Tree,
    /// Absent (`None`), null (`Some(None)`), or a receipt.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub receipt: Option<Option<TaskReceipt>>,
}

/// `plugin:timeline/import`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportRecord {
    pub version: u8,
    pub session_id: String,
    pub call_id: String,
    pub tree: Tree,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub receipt: Option<Option<TaskReceipt>>,
    pub annotations: Vec<Annotation>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub prepared: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub continuation: Option<Continuation>,
}

impl ImportRecord {
    pub fn tree_record(&self) -> TreeRecord {
        TreeRecord {
            version: 1,
            session_id: self.session_id.clone(),
            call_id: self.call_id.clone(),
            tree: self.tree.clone(),
            receipt: self.receipt.clone(),
        }
    }
}

/// `newId(kind, hex)`: `<kind>-<first 16 hex digits>`; a fresh UUID's digits when `hex` is `None`.
pub fn new_id(kind: &str, hex: Option<&str>) -> String {
    let random;
    let hex = match hex {
        Some(hex) => hex,
        None => {
            random = uuid::Uuid::new_v4().simple().to_string();
            &random
        }
    };
    let head: String = hex.chars().take(16).collect();
    format!("{kind}-{head}")
}

/// Lowercase SHA-256 hex digest of the UTF-8 bytes of plain text
/// (`createHash('sha256').update(text).digest('hex')`). JSON text from `stringify` is plain: its
/// lone units are already `\udXXX` escapes, so its bytes are Node's bytes.
pub fn sha256_hex(text: &str) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// [`sha256_hex`] of held text (a request id read from JSON): Node's UTF-8 encoder writes each
/// lone unit as U+FFFD.
pub fn sha256_hex_held(text: &str) -> String {
    sha256_hex(&crate::experimental::liveshare_protocol::js_string::well_formed(text))
}

// ---- schema readers ------------------------------------------------------------------------

/// `id` / `taskId` / `treeId` / `reportId`: `z.string().trim().min(1).max(80)`.
pub fn parse_id(c: &mut Check, value: Option<&Value>) -> Option<String> {
    c.text(value, true, Some(1), Some(80))
}

/// `annotationId`: a UUID or a legacy `note-<16 hex>` id.
pub fn parse_annotation_id(c: &mut Check, value: Option<&Value>) -> Option<String> {
    static LEGACY: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new("^note-[0-9a-f]{16}$").expect("pattern"));
    c.union(vec![
        Box::new(|c: &mut Check| {
            let text = c.string(value)?;
            c.uuid(&text).then_some(text)
        }),
        Box::new(|c: &mut Check| {
            let text = c.string(value)?;
            c.pattern(&text, &LEGACY, "/^note-[0-9a-f]{16}$/")
                .then_some(text)
        }),
    ])
}

/// `annotationText`: `z.string().trim().min(1).max(4000)`.
pub fn parse_annotation_text(c: &mut Check, value: Option<&Value>) -> Option<String> {
    c.text(value, true, Some(1), Some(4000))
}

/// `timestampSchema`: `z.number().nonnegative().max(8640000000000000)`.
pub fn parse_timestamp(c: &mut Check, value: Option<&Value>) -> Option<f64> {
    c.num(value, false, Some((0.0, true)), Some((8.64e15, true)))
}

/// `prioritySchema`: `z.enum(priorities).nullable()`.
pub fn parse_priority(c: &mut Check, value: Option<&Value>) -> Option<Option<String>> {
    if value == Some(&Value::Null) {
        return Some(None);
    }
    c.one_of(value, &PRIORITIES).map(Some)
}

fn field<'v>(map: &'v Map<String, Value>, key: &str) -> Option<&'v Value> {
    map.get(key)
}

/// `controlTargetSchema`.
pub fn parse_control_target(c: &mut Check, value: Option<&Value>) -> Option<Target> {
    let (map, kind) = c.discriminator(value, "kind", &["tree", "task"])?;
    target_fields(c, map, &kind)
}

/// `annotationTargetSchema`.
pub fn parse_annotation_target(c: &mut Check, value: Option<&Value>) -> Option<Target> {
    let (map, kind) = c.discriminator(value, "kind", &["tree", "task", "report"])?;
    target_fields(c, map, &kind)
}

fn target_fields(c: &mut Check, map: &Map<String, Value>, kind: &str) -> Option<Target> {
    let before = c.issues.len();
    let target = match kind {
        "tree" => {
            let tree = c.at("tree", |c| parse_id(c, field(map, "tree")));
            c.strict(map, &["kind", "tree"]);
            tree.map(|tree| Target::Tree { tree })
        }
        "task" => {
            let tree = c.at("tree", |c| parse_id(c, field(map, "tree")));
            let task = c.at("task", |c| parse_id(c, field(map, "task")));
            c.strict(map, &["kind", "tree", "task"]);
            tree.zip(task)
                .map(|(tree, task)| Target::Task { tree, task })
        }
        _ => {
            let report = c.at("report", |c| parse_id(c, field(map, "report")));
            c.strict(map, &["kind", "report"]);
            report.map(|report| Target::Report { report })
        }
    };
    (c.issues.len() == before).then_some(target).flatten()
}

fn parse_control(c: &mut Check, value: Option<&Value>) -> Option<Control> {
    let map = c.object(value)?;
    let before = c.issues.len();
    let action = c.at("action", |c| {
        c.one_of(field(map, "action"), &["pause", "resume"])
    });
    let delivery = c.at("delivery", |c| {
        c.one_of(field(map, "delivery"), &["sending", "accepted", "unknown"])
    });
    let outcome = c.at("outcome", |c| {
        let value = field(map, "outcome");
        if value == Some(&Value::Null) {
            return Some(None);
        }
        let map = c.object(value)?;
        let before = c.issues.len();
        let status = c.at("status", |c| {
            c.one_of(
                field(map, "status"),
                &[
                    "applied",
                    "completed",
                    "unavailable",
                    "answered",
                    "superseded",
                ],
            )
        });
        let at = c.at("at", |c| {
            c.num(field(map, "at"), false, Some((0.0, true)), None)
        });
        c.strict(map, &["status", "at"]);
        if c.issues.len() != before {
            return None;
        }
        Some(Some(Outcome {
            status: status?,
            at: at?,
        }))
    });
    c.strict(map, &["action", "delivery", "outcome"]);
    if c.issues.len() != before {
        return None;
    }
    Some(Control {
        action: action?,
        delivery: delivery?,
        outcome: outcome?,
    })
}

fn parse_reply(c: &mut Check, value: Option<&Value>) -> Option<Option<Reply>> {
    if value == Some(&Value::Null) {
        return Some(None);
    }
    let map = c.object(value)?;
    let before = c.issues.len();
    let text = c.at("text", |c| parse_annotation_text(c, field(map, "text")));
    let created_at = c.at("createdAt", |c| parse_timestamp(c, field(map, "createdAt")));
    c.strict(map, &["text", "createdAt"]);
    if c.issues.len() != before {
        return None;
    }
    Some(Some(Reply {
        text: text?,
        created_at: created_at?,
    }))
}

/// `annotationSchema`.
pub fn parse_annotation(c: &mut Check, value: Option<&Value>) -> Option<Annotation> {
    let map = c.object(value)?;
    let before = c.issues.len();
    let id = c.at("id", |c| parse_annotation_id(c, field(map, "id")));
    let target = c.at("target", |c| {
        parse_annotation_target(c, field(map, "target"))
    });
    let text = c.at("text", |c| parse_annotation_text(c, field(map, "text")));
    let created_at = c.at("createdAt", |c| parse_timestamp(c, field(map, "createdAt")));
    let reply = c.at("reply", |c| parse_reply(c, field(map, "reply")));
    let control = match field(map, "control") {
        None => Some(None),
        some => c.at("control", |c| parse_control(c, some)).map(Some),
    };
    c.strict(
        map,
        &["id", "target", "text", "createdAt", "reply", "control"],
    );
    if c.issues.len() != before {
        return None;
    }
    let annotation = Annotation {
        id: id?,
        target: target?,
        text: text?,
        created_at: created_at?,
        reply: reply?,
        control: control?,
    };
    if annotation.control.is_some() && matches!(annotation.target, Target::Report { .. }) {
        c.custom("Control requests address a task or tree");
        return None;
    }
    Some(annotation)
}

/// Shared fields of `taskStateSchema` (and the revision schema), read in shape order.
struct StateFields {
    parent: Option<Option<String>>,
    title: Option<String>,
    description: Option<String>,
    status: Option<String>,
    done: Option<[f64; 2]>,
}

fn parse_parent(c: &mut Check, value: Option<&Value>) -> Option<Option<String>> {
    if value == Some(&Value::Null) {
        return Some(None);
    }
    parse_id(c, value).map(Some)
}

fn state_head(c: &mut Check, map: &Map<String, Value>) -> StateFields {
    StateFields {
        parent: c.at("parent", |c| parse_parent(c, field(map, "parent"))),
        title: c.at("title", |c| {
            c.text(field(map, "title"), true, Some(1), Some(120))
        }),
        description: c.at("description", |c| {
            c.text(field(map, "description"), false, None, Some(320))
        }),
        status: c.at("status", |c| c.one_of(field(map, "status"), &STATUSES)),
        done: c.at("done", |c| c.done_pair(field(map, "done"))),
    }
}

/// `taskRevisionSchema`: returns the revision in schema order.
pub fn parse_revision(c: &mut Check, value: Option<&Value>) -> Option<Value> {
    let map = c.object(value)?;
    let before = c.issues.len();
    let head = state_head(c, map);
    let note = c.at("note", |c| {
        c.text(field(map, "note"), false, None, Some(400))
    });
    let details = c.at("details", |c| {
        c.text(field(map, "details"), false, None, Some(4000))
    });
    let priority = c.at("priority", |c| match field(map, "priority") {
        None => Some(None),
        some => parse_priority(c, some),
    });
    let at = c.at("at", |c| parse_timestamp(c, field(map, "at")));
    let progress = c.at("progress", |c| {
        c.num(
            field(map, "progress"),
            false,
            Some((0.0, true)),
            Some((1.0, true)),
        )
    });
    let previous = c.at("previousProgress", |c| {
        match field(map, "previousProgress") {
            Some(Value::Null) => Some(None),
            some => c
                .num(some, false, Some((0.0, true)), Some((1.0, true)))
                .map(Some),
        }
    });
    let weight = c.at("weight", |c| {
        c.num(field(map, "weight"), false, Some((0.0, false)), None)
    });
    c.strict(
        map,
        &[
            "parent",
            "title",
            "description",
            "status",
            "done",
            "note",
            "details",
            "priority",
            "at",
            "progress",
            "previousProgress",
            "weight",
        ],
    );
    if c.issues.len() != before {
        return None;
    }
    use super::json::js_number_value as n;
    let mut out = Map::new();
    out.insert(
        "parent".into(),
        head.parent?.map_or(Value::Null, Value::from),
    );
    out.insert("title".into(), head.title?.into());
    out.insert("description".into(), head.description?.into());
    out.insert("status".into(), head.status?.into());
    let done = head.done?;
    out.insert("done".into(), Value::Array(vec![n(done[0]), n(done[1])]));
    out.insert("note".into(), note?.into());
    out.insert("details".into(), details?.into());
    out.insert(
        "priority".into(),
        priority?.map_or(Value::Null, Value::from),
    );
    out.insert("at".into(), n(at?));
    out.insert("progress".into(), n(progress?));
    out.insert("previousProgress".into(), previous?.map_or(Value::Null, n));
    out.insert("weight".into(), n(weight?));
    Some(Value::Object(out))
}

/// `taskSchema`.
pub fn parse_task(c: &mut Check, value: Option<&Value>) -> Option<Task> {
    let map = c.object(value)?;
    let before = c.issues.len();
    let id = c.at("id", |c| parse_id(c, field(map, "id")));
    let head = state_head(c, map);
    let time_share = c.at("timeShare", |c| {
        c.num(field(map, "timeShare"), false, Some((0.0, false)), None)
    });
    let remaining = c.at("remaining", |c| match field(map, "remaining") {
        Some(Value::Null) => Some(None),
        some => c.num(some, false, Some((0.0, true)), None).map(Some),
    });
    let mode = c.at("mode", |c| {
        c.one_of(field(map, "mode"), &["serial", "parallel"])
    });
    let note = c.at("note", |c| {
        c.text(field(map, "note"), false, None, Some(400))
    });
    let details = c.at("details", |c| {
        c.text(field(map, "details"), false, None, Some(4000))
    });
    let priority = c.at("priority", |c| match field(map, "priority") {
        None => Some(None),
        some => parse_priority(c, some),
    });
    let created_at = c.at("createdAt", |c| c.number(field(map, "createdAt")));
    let updated_at = c.at("updatedAt", |c| c.number(field(map, "updatedAt")));
    let history = c.at("history", |c| match field(map, "history") {
        None => Some(Vec::new()),
        some => {
            let items = c.array(some)?;
            let before = c.issues.len();
            let parsed: Vec<Option<Value>> = items
                .iter()
                .enumerate()
                .map(|(i, item)| c.at(i, |c| parse_revision(c, Some(item))))
                .collect();
            (c.issues.len() == before).then(|| parsed.into_iter().flatten().collect())
        }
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
            "timeShare",
            "remaining",
            "mode",
            "note",
            "details",
            "priority",
            "createdAt",
            "updatedAt",
            "history",
        ],
    );
    if c.issues.len() != before {
        return None;
    }
    Some(Task {
        id: id?,
        parent: head.parent?,
        title: head.title?,
        description: head.description?,
        status: Status::parse(&head.status?)?,
        done: head.done?,
        time_share: time_share?,
        remaining: remaining?,
        mode: if mode? == "parallel" {
            Mode::Parallel
        } else {
            Mode::Serial
        },
        note: note?,
        details: details?,
        priority: priority?,
        created_at: created_at?,
        updated_at: updated_at?,
        history: history?,
    })
}

/// `patchSchema`.
pub fn parse_patch(c: &mut Check, value: Option<&Value>) -> Option<TaskPatch> {
    let map = c.object(value)?;
    let before = c.issues.len();
    fn opt<T>(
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
    let id = c.at("id", |c| parse_id(c, field(map, "id")));
    let parent = opt(c, map, "parent", parse_parent);
    let title = opt(c, map, "title", |c, v| c.text(v, true, Some(1), Some(120)));
    let description = opt(c, map, "description", |c, v| {
        c.text(v, false, None, Some(320))
    });
    let status = opt(c, map, "status", |c, v| c.one_of(v, &STATUSES));
    let done = opt(c, map, "done", |c, v| c.done_pair(v));
    let time_share = opt(c, map, "timeShare", |c, v| {
        c.num(v, false, Some((0.0, false)), None)
    });
    let remaining = opt(c, map, "remaining", |c, v| {
        if v == Some(&Value::Null) {
            return Some(None);
        }
        c.num(v, false, Some((0.0, true)), None).map(Some)
    });
    let mode = opt(c, map, "mode", |c, v| c.one_of(v, &["serial", "parallel"]));
    let note = opt(c, map, "note", |c, v| c.text(v, false, None, Some(400)));
    let details = opt(c, map, "details", |c, v| c.text(v, false, None, Some(4000)));
    let subtree = opt(c, map, "subtree", |c, v| c.boolean(v));
    c.strict(
        map,
        &[
            "id",
            "parent",
            "title",
            "description",
            "status",
            "done",
            "timeShare",
            "remaining",
            "mode",
            "note",
            "details",
            "subtree",
        ],
    );
    if c.issues.len() != before {
        return None;
    }
    Some(TaskPatch {
        id: id?,
        parent: parent?,
        title: title?,
        description: description?,
        status: status?.and_then(|s| Status::parse(&s)),
        done: done?,
        time_share: time_share?,
        remaining: remaining?,
        mode: mode?.map(|m| {
            if m == "parallel" {
                Mode::Parallel
            } else {
                Mode::Serial
            }
        }),
        note: note?,
        details: details?,
        subtree: subtree?,
    })
}

/// `schema.array()` with optional `.min()`/`.max()`.
pub fn parse_array<T>(
    c: &mut Check,
    value: Option<&Value>,
    min: Option<usize>,
    max: Option<usize>,
    mut read: impl FnMut(&mut Check, Option<&Value>) -> Option<T>,
) -> Option<Vec<T>> {
    let items = c.array(value)?;
    let before = c.issues.len();
    let parsed: Vec<Option<T>> = items
        .iter()
        .enumerate()
        .map(|(i, item)| c.at(i, |c| read(c, Some(item))))
        .collect();
    c.items(items.len(), min, max);
    if c.issues.len() != before {
        return None;
    }
    parsed.into_iter().collect()
}

/// `treeSchema`.
pub fn parse_tree(c: &mut Check, value: Option<&Value>) -> Option<Tree> {
    let map = c.object(value)?;
    let before = c.issues.len();
    let id = c.at("id", |c| parse_id(c, field(map, "id")));
    let title = c.at("title", |c| {
        c.text(field(map, "title"), true, Some(1), Some(120))
    });
    let description = c.at("description", |c| {
        c.text(field(map, "description"), false, None, Some(320))
    });
    let tasks = c.at("tasks", |c| {
        parse_array(c, field(map, "tasks"), None, None, parse_task)
    });
    let created_at = c.at("createdAt", |c| c.number(field(map, "createdAt")));
    let last = match field(map, "lastTaskUpdate") {
        None => Some(None),
        some => c
            .at("lastTaskUpdate", |c| parse_timestamp(c, some))
            .map(Some),
    };
    c.strict(
        map,
        &[
            "id",
            "title",
            "description",
            "tasks",
            "createdAt",
            "lastTaskUpdate",
        ],
    );
    if c.issues.len() != before {
        return None;
    }
    Some(Tree {
        id: id?,
        title: title?,
        description: description?,
        tasks: tasks?,
        created_at: created_at?,
        last_task_update: last?,
    })
}

/// `taskReceiptSchema`.
pub fn parse_receipt(c: &mut Check, value: Option<&Value>) -> Option<TaskReceipt> {
    let map = c.object(value)?;
    let before = c.issues.len();
    let fraction =
        |c: &mut Check, v: Option<&Value>| c.num(v, false, Some((0.0, true)), Some((1.0, true)));
    c.at("version", |c| {
        c.literal(field(map, "version"), &Value::from(1))
    });
    let tree = c.at("tree", |c| parse_id(c, field(map, "tree")));
    let title = c.at("title", |c| {
        c.text(field(map, "title"), false, Some(1), Some(120))
    });
    let branch = c.at("branch", |c| match field(map, "branch") {
        Some(Value::Null) => Some(None),
        some => c.text(some, false, None, Some(120)).map(Some),
    });
    let at = c.at("at", |c| parse_timestamp(c, field(map, "at")));
    let previous_at = c.at("previousAt", |c| match field(map, "previousAt") {
        Some(Value::Null) => Some(None),
        some => parse_timestamp(c, some).map(Some),
    });
    let before_p = c.at("before", |c| fraction(c, field(map, "before")));
    let after_p = c.at("after", |c| fraction(c, field(map, "after")));
    let total = c.at("total", |c| {
        c.num(
            field(map, "total"),
            true,
            Some((0.0, false)),
            Some((1000.0, true)),
        )
    });
    let tasks = c.at("tasks", |c| {
        parse_array(c, field(map, "tasks"), Some(1), Some(6), |c, v| {
            let map = c.object(v)?;
            let before = c.issues.len();
            let id = c.at("id", |c| parse_id(c, field(map, "id")));
            let title = c.at("title", |c| {
                c.text(field(map, "title"), false, Some(1), Some(120))
            });
            let note = c.at("note", |c| {
                c.text(field(map, "note"), false, None, Some(400))
            });
            let status = c.at("status", |c| c.one_of(field(map, "status"), &STATUSES));
            let b = c.at("before", |c| fraction(c, field(map, "before")));
            let a = c.at("after", |c| fraction(c, field(map, "after")));
            c.strict(map, &["id", "title", "note", "status", "before", "after"]);
            if c.issues.len() != before {
                return None;
            }
            Some(ReceiptTask {
                id: id?,
                title: title?,
                note: note?,
                status: Status::parse(&status?)?,
                before: b?,
                after: a?,
            })
        })
    });
    c.strict(
        map,
        &[
            "version",
            "tree",
            "title",
            "branch",
            "at",
            "previousAt",
            "before",
            "after",
            "total",
            "tasks",
        ],
    );
    if c.issues.len() != before {
        return None;
    }
    let receipt = TaskReceipt {
        version: 1,
        tree: tree?,
        title: title?,
        branch: branch?,
        at: at?,
        previous_at: previous_at?,
        before: before_p?,
        after: after_p?,
        total: total?,
        tasks: tasks?,
    };
    if receipt.total < receipt.tasks.len() as f64 {
        c.custom("Invalid input");
        return None;
    }
    Some(receipt)
}

fn parse_summary_lines(
    c: &mut Check,
    value: Option<&Value>,
    max_items: usize,
    min_items: Option<usize>,
) -> Option<Vec<String>> {
    parse_array(c, value, min_items, Some(max_items), |c, v| {
        c.text(v, true, Some(1), Some(600))
    })
}

/// `summarySchema` (stored reports; new report output uses `prompt::parse_summary`).
pub fn parse_summary(c: &mut Check, value: Option<&Value>) -> Option<Summary> {
    let map = c.object(value)?;
    let before = c.issues.len();
    let progress = c.at("progress", |c| {
        parse_summary_lines(c, field(map, "progress"), 4, Some(1))
    });
    let uncertainties = c.at("uncertainties", |c| {
        parse_summary_lines(c, field(map, "uncertainties"), 5, None)
    });
    let user_actions = c.at("userActions", |c| {
        parse_summary_lines(c, field(map, "userActions"), 5, None)
    });
    c.strict(map, &["progress", "uncertainties", "userActions"]);
    if c.issues.len() != before {
        return None;
    }
    Some(Summary {
        progress: progress?,
        uncertainties: uncertainties?,
        user_actions: user_actions?,
    })
}

fn parse_time_range(c: &mut Check, value: Option<&Value>) -> Option<TimeRange> {
    let items = c.array(value)?;
    if items.len() != 2 {
        let (code, key, word, op) = if items.len() < 2 {
            ("too_small", "minimum", "Too small", ">=")
        } else {
            ("too_big", "maximum", "Too big", "<=")
        };
        c.push(
            vec![
                ("code", code.into()),
                (key, 2.into()),
                ("inclusive", true.into()),
                ("origin", "array".into()),
            ],
            format!("{word}: expected array to have {op}2 items"),
        );
        return None;
    }
    let start = c.at(0, |c| c.number(items.first()));
    let end = c.at(1, |c| c.number(items.get(1)));
    let (start, end) = (start?, end?);
    if end <= start {
        c.custom("Invalid input");
        return None;
    }
    Some((start, end))
}

/// `reportSchema`.
pub fn parse_report(c: &mut Check, value: Option<&Value>) -> Option<Report> {
    let map = c.object(value)?;
    let before = c.issues.len();
    let count = |c: &mut Check, v: Option<&Value>| c.num(v, true, Some((0.0, true)), None);
    let id = c.at("id", |c| parse_id(c, field(map, "id")));
    let level = c.at("level", |c| {
        c.num(
            field(map, "level"),
            true,
            Some((0.0, true)),
            Some((4.0, true)),
        )
    });
    let start = c.at("start", |c| parse_timestamp(c, field(map, "start")));
    let end = c.at("end", |c| parse_timestamp(c, field(map, "end")));
    let created_at = match field(map, "createdAt") {
        None => Some(None),
        some => c.at("createdAt", |c| parse_timestamp(c, some)).map(Some),
    };
    let policy = c.at("policy", |c| c.string(field(map, "policy")));
    let children = c.at("children", |c| {
        parse_array(c, field(map, "children"), None, None, parse_id)
    });
    let source = c.at("source", |c| {
        c.one_of(field(map, "source"), &["model", "no-activity"])
    });
    let tool_count = c.at("toolCount", |c| count(c, field(map, "toolCount")));
    let covered = c.at("covered", |c| count(c, field(map, "covered")));
    let context_seq = c.at("contextSeq", |c| count(c, field(map, "contextSeq")));
    let work_ms = match field(map, "workMs") {
        None => Some(None),
        some => c
            .at("workMs", |c| c.num(some, false, Some((0.0, true)), None))
            .map(Some),
    };
    let ranges = match field(map, "ranges") {
        None => Some(None),
        some => c
            .at("ranges", |c| {
                parse_array(c, some, None, None, parse_time_range)
            })
            .map(Some),
    };
    let summary = c.at("summary", |c| parse_summary(c, field(map, "summary")));
    c.strict(
        map,
        &[
            "id",
            "level",
            "start",
            "end",
            "createdAt",
            "policy",
            "children",
            "source",
            "toolCount",
            "covered",
            "contextSeq",
            "workMs",
            "ranges",
            "summary",
        ],
    );
    if c.issues.len() != before {
        return None;
    }
    let report = Report {
        id: id?,
        level: level?,
        start: start?,
        end: end?,
        created_at: created_at?,
        policy: policy?,
        children: children?,
        source: source?,
        tool_count: tool_count?,
        covered: covered?,
        context_seq: context_seq?,
        work_ms: work_ms?,
        ranges: ranges?,
        summary: summary?,
    };
    if report.ranges.as_ref().is_some_and(|ranges| {
        !ranges
            .iter()
            .all(|(s, e)| *s >= report.start && *e <= report.end)
    }) {
        c.custom("Work ranges must stay inside report coverage");
        return None;
    }
    Some(report)
}

/// `activitySchema` (not strict).
pub fn parse_activity(c: &mut Check, value: Option<&Value>) -> Option<Activity> {
    let map = c.object(value)?;
    let before = c.issues.len();
    let start = c.at("start", |c| c.number(field(map, "start")));
    let older = c.at("olderWorkMs", |c| {
        c.num(field(map, "olderWorkMs"), false, Some((0.0, true)), None)
    });
    let ranges = c.at("ranges", |c| {
        parse_array(c, field(map, "ranges"), None, None, parse_time_range)
    });
    let open = c.at("open", |c| match field(map, "open") {
        Some(Value::Null) => Some(None),
        some => c.number(some).map(Some),
    });
    if c.issues.len() != before {
        return None;
    }
    Some(Activity {
        start: start?,
        older_work_ms: older?,
        ranges: ranges?,
        open: open?,
    })
}

/// `viewSchema` (not strict; `annotations` defaults to `[]`).
pub fn parse_view(c: &mut Check, value: Option<&Value>) -> Option<TimelineView> {
    let map = c.object(value)?;
    let before = c.issues.len();
    let trees = c.at("trees", |c| {
        parse_array(c, field(map, "trees"), None, None, parse_tree)
    });
    let annotations = c.at("annotations", |c| match field(map, "annotations") {
        None => Some(Vec::new()),
        some => parse_array(c, some, None, None, parse_annotation),
    });
    let active = c.at("activeTreeId", |c| match field(map, "activeTreeId") {
        Some(Value::Null) => Some(None),
        some => parse_id(c, some).map(Some),
    });
    let reports = c.at("reports", |c| {
        parse_array(c, field(map, "reports"), None, None, parse_report)
    });
    let error = c.at("error", |c| match field(map, "error") {
        Some(Value::Null) => Some(None),
        some => c.string(some).map(Some),
    });
    if c.issues.len() != before {
        return None;
    }
    Some(TimelineView {
        trees: trees?,
        annotations: annotations?,
        active_tree_id: active?,
        reports: reports?,
        error: error?,
    })
}

fn version_one(c: &mut Check, map: &Map<String, Value>) {
    c.at("version", |c| {
        c.literal(field(map, "version"), &Value::from(1))
    });
}

fn plain_string(c: &mut Check, map: &Map<String, Value>, key: &str) -> Option<String> {
    c.at(key, |c| c.string(field(map, key)))
}

/// `treeRecordSchema` (not strict).
pub fn parse_tree_record(c: &mut Check, value: Option<&Value>) -> Option<TreeRecord> {
    let map = c.object(value)?;
    let before = c.issues.len();
    version_one(c, map);
    let session_id = plain_string(c, map, "sessionId");
    let call_id = plain_string(c, map, "callId");
    let tree = c.at("tree", |c| parse_tree(c, field(map, "tree")));
    let receipt = match field(map, "receipt") {
        None => Some(None),
        Some(Value::Null) => Some(Some(None)),
        some => c
            .at("receipt", |c| parse_receipt(c, some))
            .map(|r| Some(Some(r))),
    };
    if c.issues.len() != before {
        return None;
    }
    Some(TreeRecord {
        version: 1,
        session_id: session_id?,
        call_id: call_id?,
        tree: tree?,
        receipt: receipt?,
    })
}

/// `importContinuationSchema`.
pub fn parse_continuation(c: &mut Check, value: Option<&Value>) -> Option<Continuation> {
    let map = c.object(value)?;
    let before = c.issues.len();
    let id = c.at("id", |c| {
        let text = c.string(field(map, "id"))?;
        c.uuid(&text).then_some(text)
    });
    let text = c.at("text", |c| c.text(field(map, "text"), false, Some(1), None));
    if c.issues.len() != before {
        return None;
    }
    Some(Continuation {
        id: id?,
        text: text?,
    })
}

/// `importRecordSchema`.
pub fn parse_import_record(c: &mut Check, value: Option<&Value>) -> Option<ImportRecord> {
    let map = c.object(value)?;
    let before = c.issues.len();
    let base = parse_tree_record(c, value);
    let annotations = c.at("annotations", |c| {
        parse_array(c, field(map, "annotations"), None, None, parse_annotation)
    });
    let prepared = match field(map, "prepared") {
        None => Some(None),
        some => c
            .at("prepared", |c| c.literal(some, &Value::Bool(true)))
            .then_some(Some(true)),
    };
    let continuation = match field(map, "continuation") {
        None => Some(None),
        some => c
            .at("continuation", |c| parse_continuation(c, some))
            .map(Some),
    };
    if c.issues.len() != before {
        return None;
    }
    let base = base?;
    Some(ImportRecord {
        version: 1,
        session_id: base.session_id,
        call_id: base.call_id,
        tree: base.tree,
        receipt: base.receipt,
        annotations: annotations?,
        prepared: prepared?,
        continuation: continuation?,
    })
}

/// `safeParse(...).data` for a record schema.
pub fn safe<T>(
    read: impl FnOnce(&mut Check, Option<&Value>) -> Option<T>,
    value: &Value,
) -> Option<T> {
    let mut c = Check::new();
    let out = read(&mut c, Some(value));
    if c.ok() {
        out
    } else {
        None
    }
}

/// The small record payloads the projection reads: `(sessionId, fields...)`.
pub mod small {
    use super::*;

    /// `importReadySchema`: `(sessionId, callId)`.
    pub fn import_ready(value: &Value) -> Option<(String, String)> {
        safe(
            |c, v| {
                let map = c.object(v)?;
                version_one(c, map);
                let s = plain_string(c, map, "sessionId");
                let k = plain_string(c, map, "callId");
                Some((s?, k?))
            },
            value,
        )
    }

    /// `removalRecordSchema`: `(sessionId, treeId)`.
    pub fn removal(value: &Value) -> Option<(String, String)> {
        safe(
            |c, v| {
                let map = c.object(v)?;
                version_one(c, map);
                let s = plain_string(c, map, "sessionId");
                let t = c.at("treeId", |c| parse_id(c, field(map, "treeId")));
                Some((s?, t?))
            },
            value,
        )
    }

    /// `selectionRecordSchema`: `(sessionId, callId, treeId)`.
    pub fn selection(value: &Value) -> Option<(String, String, String)> {
        safe(
            |c, v| {
                let map = c.object(v)?;
                version_one(c, map);
                let s = plain_string(c, map, "sessionId");
                let k = plain_string(c, map, "callId");
                let t = c.at("treeId", |c| parse_id(c, field(map, "treeId")));
                Some((s?, k?, t?))
            },
            value,
        )
    }

    /// `annotationRecordSchema`: `(sessionId, annotation)`.
    pub fn annotation(value: &Value) -> Option<(String, Annotation)> {
        safe(
            |c, v| {
                let map = c.object(v)?;
                version_one(c, map);
                let s = plain_string(c, map, "sessionId");
                let a = c.at("annotation", |c| {
                    parse_annotation(c, field(map, "annotation"))
                });
                Some((s?, a?))
            },
            value,
        )
    }

    /// `replyRecordSchema`: `(sessionId, id, text, createdAt)`.
    pub fn reply(value: &Value) -> Option<(String, String, String, f64)> {
        safe(
            |c, v| {
                let map = c.object(v)?;
                version_one(c, map);
                let s = plain_string(c, map, "sessionId");
                let id = c.at("id", |c| parse_annotation_id(c, field(map, "id")));
                let text = c.at("text", |c| parse_annotation_text(c, field(map, "text")));
                let at = c.at("createdAt", |c| {
                    c.num(field(map, "createdAt"), false, Some((0.0, true)), None)
                });
                Some((s?, id?, text?, at?))
            },
            value,
        )
    }

    /// `deliveryRecordSchema`: `(sessionId, id, delivery)`.
    pub fn delivery(value: &Value) -> Option<(String, String, String)> {
        safe(
            |c, v| {
                let map = c.object(v)?;
                version_one(c, map);
                let s = plain_string(c, map, "sessionId");
                let id = c.at("id", |c| parse_annotation_id(c, field(map, "id")));
                let d = c.at("delivery", |c| {
                    c.one_of(field(map, "delivery"), &["accepted", "unknown"])
                });
                Some((s?, id?, d?))
            },
            value,
        )
    }

    /// `priorityRecordSchema`: `(sessionId, treeId, taskId, priority, createdAt)`.
    pub fn priority(value: &Value) -> Option<(String, String, String, Option<String>, f64)> {
        safe(
            |c, v| {
                let map = c.object(v)?;
                version_one(c, map);
                let s = plain_string(c, map, "sessionId");
                let tree = c.at("treeId", |c| parse_id(c, field(map, "treeId")));
                let task = c.at("taskId", |c| parse_id(c, field(map, "taskId")));
                let p = c.at("priority", |c| parse_priority(c, field(map, "priority")));
                let at = c.at("createdAt", |c| {
                    c.num(field(map, "createdAt"), false, Some((0.0, true)), None)
                });
                Some((s?, tree?, task?, p?, at?))
            },
            value,
        )
    }

    /// `reportRecordSchema`: `(sessionId, report)`.
    pub fn report(value: &Value) -> Option<(String, Report)> {
        safe(
            |c, v| {
                let map = c.object(v)?;
                version_one(c, map);
                let s = plain_string(c, map, "sessionId");
                let r = c.at("report", |c| parse_report(c, field(map, "report")));
                Some((s?, r?))
            },
            value,
        )
    }

    /// `failureRecordSchema`: `(sessionId, id, message)`.
    pub fn failure(value: &Value) -> Option<(String, String, String)> {
        safe(
            |c, v| {
                let map = c.object(v)?;
                version_one(c, map);
                let s = plain_string(c, map, "sessionId");
                let id = c.at("id", |c| parse_id(c, field(map, "id")));
                let m = plain_string(c, map, "message");
                Some((s?, id?, m?))
            },
            value,
        )
    }

    /// `requestRecordSchema` (`request` is any JSON value).
    pub fn request(value: &Value) -> Vec<Value> {
        let mut c = Check::new();
        if let Some(map) = c.object(Some(value)) {
            version_one(&mut c, map);
            plain_string(&mut c, map, "sessionId");
            c.at("id", |c| parse_id(c, field(map, "id")));
            for key in ["contextSeq", "prefixLength"] {
                c.at(key, |c| {
                    c.num(field(map, key), true, Some((0.0, true)), None)
                });
            }
            // `z.json()`: a union of every JSON kind, so a missing value fails each branch.
            if !map.contains_key("request") {
                let branches: Vec<Value> =
                    ["string", "number", "boolean", "null", "array", "record"]
                        .iter()
                        .map(|kind| {
                            let mut branch = Check::new();
                            branch.invalid_type(kind, None);
                            Value::Array(branch.issues)
                        })
                        .collect();
                c.at("request", |c| {
                    c.push(
                        vec![
                            ("code", "invalid_union".into()),
                            ("errors", Value::Array(branches)),
                        ],
                        "Invalid input".into(),
                    )
                });
            }
        }
        c.issues
    }
}

/// A typed value as the JSON `Value` the original holds (numbers as `f64`).
pub fn to_value<T: Serialize>(value: &T) -> Value {
    serde_json::to_value(value).expect("timeline data serializes")
}
