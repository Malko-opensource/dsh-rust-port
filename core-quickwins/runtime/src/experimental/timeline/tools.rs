//! Port of `src/tools.ts`: the five model tools' execution against one Timeline session.
//!
//! Registration (names, descriptions, parameter schemas, `presentCall`, the live description
//! accessor of `timeline_tasks`, and the `receipt` presentation meta) is host work; the texts are
//! kept here as constants. Each `execute_*` takes the arguments as JSON, the tool call id and `now`.
//! Each tool first flushes the Session through the host, as the original does.

use serde_json::{Map, Value};

use super::config::Config;
use super::error::TimelineErrorCode;
use super::error::{parse_argument, TimelineError};
use super::json::{js_number_value, stringify};
use super::records::{
    new_id, parse_annotation_id, parse_annotation_text, parse_array, parse_id, parse_patch,
    sha256_hex_held, to_value, Status, Target, TaskPatch, TaskReceipt, Tree,
};
use super::storage::{SessionHost, TimelineSession};
use super::tasks::{measure_all, patch_tasks, priorities_of, prioritized_tasks, Measure};
use super::zod::{js_trim, Check};
use crate::experimental::liveshare_protocol::js_json::{self, JsJson};

pub const TREE_DESCRIPTION: &str = "Start and select a new task tree, or select an existing tree for the goal. Add or edit tasks with timeline_tasks.";
pub const TASKS_DESCRIPTION: &str = "Patch tasks in one tree. Send parents and children in the same batch when adding a branch. Groups derive status and progress from their leaves. The batch is atomic and omitted tasks and fields stay unchanged.";
pub const PULL_DESCRIPTION: &str = "Check what remains before closing the current goal. Returns active or pending leaves in priority order, or blocked leaves if none are runnable. Paused leaves are counted but never suggested.";
pub const READ_DESCRIPTION: &str = "Read the selected plan, its discussions, and up to three recent reports. Filter by task for details or status for a short leaf list. Read a report or discussion by ID with report or annotation alone.";
pub const REPLY_DESCRIPTION: &str = "Save one reply after addressing a discussion. For pause or continue, record the requested state on affected leaves before confirming it, or reply with the blocker. A reply alone leaves task state unchanged.";

/// The live `timeline_tasks` description.
pub fn tasks_description(config: &Config) -> String {
    let prompt = js_trim(&config.task_prompt);
    if prompt.is_empty() {
        TASKS_DESCRIPTION.into()
    } else {
        format!("{TASKS_DESCRIPTION}\n\nTask writing guidance:\n{prompt}")
    }
}

/// `if (!(await ctx.sessions.flush(session)))`: the raw failure, or the persistence refusal.
fn durable(session: &mut TimelineSession, host: &mut dyn SessionHost) -> Result<(), TimelineError> {
    match host.flush(&session.log[session.durable..]) {
        Ok(true) => {
            session.durable = session.log.len();
            Ok(())
        }
        Ok(false) => Err(TimelineError::with_code(
            "Timeline requires durable session persistence",
            TimelineErrorCode::Persistence,
        )),
        Err(error) => Err(TimelineError::new(error)),
    }
}

fn obj(pairs: Vec<(&str, Value)>) -> Value {
    let mut map = Map::new();
    for (k, v) in pairs {
        map.insert(k.into(), v);
    }
    Value::Object(map)
}

fn plain(message: &str) -> TimelineError {
    TimelineError::new(message)
}

fn arg<'a>(args: &'a Value, key: &str) -> Option<&'a Value> {
    args.get(key)
}

fn tree_id_arg(value: Option<&Value>, field: &str) -> Result<String, TimelineError> {
    parse_argument(parse_id, value, field)
}

fn progress_value(measure: Option<&Measure>) -> Value {
    measure.map_or(Value::Null, |m| {
        obj(vec![
            ("progress", js_number_value(m.progress)),
            ("status", m.status.as_str().into()),
        ])
    })
}

fn tree_list(trees: &[Tree]) -> Value {
    Value::Array(
        trees
            .iter()
            .map(|t| {
                obj(vec![
                    ("id", t.id.clone().into()),
                    ("title", t.title.clone().into()),
                ])
            })
            .collect(),
    )
}

/// Tool arguments are held JSON ([`JsJson`]): the host passes what the model wrote, read with
/// `js_json::parse` or brought in with [`JsJson::from_plain`]. The call id is held text too
/// (`js_string::hold` of the runtime's id); for an ordinary id that is the id itself.
///
/// `timeline_tree`: start or select a tree. Returns the tool's `content`.
pub fn execute_tree(
    session: &mut TimelineSession,
    host: &mut dyn SessionHost,
    config: &Config,
    args: &JsJson,
    call_id: &str,
    now: f64,
) -> Result<String, TimelineError> {
    durable(session, host)?;
    let sid = session.id.clone();
    let action = arg(args, "action").and_then(Value::as_str).unwrap_or("");
    if action == "start" {
        if arg(args, "id")
            .and_then(Value::as_str)
            .is_some_and(|id| !js_trim(id).is_empty())
        {
            return Err(plain("The host assigns new tree IDs"));
        }
        let title = parse_argument(
            |c: &mut Check, v| c.text(v, true, Some(1), Some(120)),
            arg(args, "title"),
            "title",
        )?;
        let empty = Value::from("");
        let description = parse_argument(
            |c: &mut Check, v| c.text(v, true, None, Some(320)),
            Some(arg(args, "description").unwrap_or(&empty)),
            "description",
        )?;
        // `call_id` is held text like the record that stores it; its digest is Node's UTF-8.
        let id = new_id("tree", Some(&sha256_hex_held(call_id)));
        session.append(host, "plugin:timeline/tree", |state| {
            if state.calls.iter().any(|c| c.id == call_id) {
                return Ok(None);
            }
            if state.view.trees.iter().any(|t| t.id == id) {
                return Ok(None);
            }
            if state.view.trees.len() >= config.max_trees {
                return Err(TimelineError::new(format!(
                    "At most {} task trees",
                    config.max_trees
                )));
            }
            Ok(Some(obj(vec![
                ("version", 1.into()),
                ("sessionId", sid.clone().into()),
                ("callId", call_id.into()),
                (
                    "tree",
                    obj(vec![
                        ("id", id.clone().into()),
                        ("title", title.clone().into()),
                        ("description", description.clone().into()),
                        ("tasks", Value::Array(Vec::new())),
                        ("createdAt", js_number_value(now)),
                    ]),
                ),
            ])))
        })?
    } else {
        if arg(args, "title").is_some() || arg(args, "description").is_some() {
            return Err(plain("Select accepts only an ID"));
        }
        let id = tree_id_arg(arg(args, "id"), "id")?;
        session.append(host, "plugin:timeline/select", |state| {
            if state.calls.iter().any(|c| c.id == call_id) {
                return Ok(None);
            }
            if !state.view.trees.iter().any(|t| t.id == id) {
                return Err(plain("Unknown task tree"));
            }
            Ok(Some(obj(vec![
                ("version", 1.into()),
                ("sessionId", sid.clone().into()),
                ("callId", call_id.into()),
                ("treeId", id.clone().into()),
            ])))
        })?
    };
    let view = &session.state.view;
    let mut out = Map::new();
    out.insert(
        "activeTree".into(),
        view.active_tree_id.clone().map_or(Value::Null, Value::from),
    );
    out.insert("trees".into(), tree_list(&view.trees));
    Ok(stringify(&Value::Object(out)))
}

/// `timeline_tasks`: one atomic patch batch. Returns `(content, receipt, append)`.
pub fn execute_tasks(
    session: &mut TimelineSession,
    host: &mut dyn SessionHost,
    config: &Config,
    args: &JsJson,
    call_id: &str,
    now: f64,
) -> Result<(String, Option<TaskReceipt>), TimelineError> {
    durable(session, host)?;
    let sid = session.id.clone();
    let renamed: Option<JsJson> = arg(args, "tasks").and_then(Value::as_array).map(|items| {
        JsJson::from_held(Value::Array(
            items
                .iter()
                .map(|item| {
                    let Some(map) = item.as_object() else {
                        return js_json::deep_clone(item);
                    };
                    let mut out = Map::new();
                    for (k, v) in map {
                        if k != "weight" {
                            out.insert(k.clone(), js_json::deep_clone(v));
                        }
                    }
                    if let Some(weight) = map.get("weight") {
                        // `weight` wins over a copied `timeShare` of any depth.
                        let copied = out.insert("timeShare".into(), js_json::deep_clone(weight));
                        if let Some(copied) = copied {
                            js_json::dispose(copied);
                        }
                    }
                    Value::Object(out)
                })
                .collect(),
        ))
    });
    let patches: Vec<TaskPatch> = parse_argument(
        |c: &mut Check, v| parse_array(c, v, None, None, parse_patch),
        renamed.as_deref(),
        "tasks",
    )?;
    let requested = match arg(args, "tree") {
        None => None,
        some => Some(tree_id_arg(some, "tree")?),
    };
    let mut edited: Option<String> = None;
    let mut receipt: Option<TaskReceipt> = None;
    session.append(host, "plugin:timeline/tree", |state| {
        if let Some(previous) = state.calls.iter().find(|c| c.id == call_id) {
            edited = Some(previous.tree.clone());
            receipt = previous.receipt.clone().flatten();
            return Ok(None);
        }
        let wanted = requested.clone().or(state.view.active_tree_id.clone());
        let Some(tree) = state
            .view
            .trees
            .iter()
            .find(|t| Some(&t.id) == wanted.as_ref())
        else {
            return Err(plain(if requested.is_none() {
                "Start a tree with timeline_tree first"
            } else {
                "Unknown task tree"
            }));
        };
        edited = Some(tree.id.clone());
        let tasks = patch_tasks(&tree.tasks, &patches, now, config.max_tasks, false)
            .map_err(TimelineError::new)?;
        receipt = super::receipts::task_receipt(tree, &tasks, &patches, now);
        let mut saved = tree.clone();
        saved.tasks = tasks
            .into_iter()
            .map(|mut t| {
                t.history = Vec::new();
                t
            })
            .collect();
        if receipt.is_some() {
            saved.last_task_update = Some(now);
        }
        Ok(Some(obj(vec![
            ("version", 1.into()),
            ("sessionId", sid.clone().into()),
            ("callId", call_id.into()),
            ("tree", to_value(&saved)),
            ("receipt", receipt.as_ref().map_or(Value::Null, to_value)),
        ])))
    })?;
    let trees = &session.state.view.trees;
    let current = trees.iter().find(|t| Some(&t.id) == edited.as_ref());
    let progress = current.and_then(|t| measure_all(&t.tasks, false).get(&None).cloned());
    let content = obj(vec![
        ("tree", edited.map_or(Value::Null, Value::from)),
        ("progress", progress_value(progress.as_ref())),
        (
            "priorities",
            to_value(&prioritized_tasks(
                trees.iter().map(|t| (t.id.as_str(), &t.tasks[..])),
                12,
            )),
        ),
    ]);
    Ok((stringify(&content), receipt))
}

/// One task of [`readable_tree`].
struct ReadableTask {
    value: Value,
    id: String,
    leaf: bool,
    status: Status,
    effective: Option<String>,
}

fn readable_tree(tree: &Tree) -> (Value, Vec<ReadableTask>) {
    let measures = measure_all(&tree.tasks, false);
    let priorities = priorities_of(&tree.tasks);
    let tasks: Vec<ReadableTask> = tree
        .tasks
        .iter()
        .map(|task| {
            let group = tree
                .tasks
                .iter()
                .any(|c| c.parent.as_deref() == Some(&task.id) && c.status != Status::Retired);
            let measure = measures.get(&Some(task.id.clone()));
            let status = measure.map_or(task.status, |m| m.status);
            let effective = priorities.get(&task.id).cloned().flatten();
            let mut v = vec![
                ("id", task.id.clone().into()),
                (
                    "parent",
                    task.parent.clone().map_or(Value::Null, Value::from),
                ),
                ("title", task.title.clone().into()),
                ("description", task.description.clone().into()),
                ("note", task.note.clone().into()),
                ("details", task.details.clone().into()),
                ("weight", js_number_value(task.time_share)),
                (
                    "priority",
                    task.priority.clone().map_or(Value::Null, Value::from),
                ),
                (
                    "effectivePriority",
                    effective.clone().map_or(Value::Null, Value::from),
                ),
                ("kind", if group { "group" } else { "leaf" }.into()),
                ("status", status.as_str().into()),
                (
                    "progress",
                    js_number_value(measure.map_or(
                        if task.status == Status::Done {
                            1.0
                        } else {
                            task.done[0] / task.done[1]
                        },
                        |m| m.progress,
                    )),
                ),
            ];
            if !group {
                v.push(("done", to_value(&task.done)));
            }
            ReadableTask {
                value: obj(v),
                id: task.id.clone(),
                leaf: !group,
                status,
                effective,
            }
        })
        .collect();
    let overall = measures.get(&None);
    let value = obj(vec![
        ("id", tree.id.clone().into()),
        ("title", tree.title.clone().into()),
        ("description", tree.description.clone().into()),
        ("progress", progress_value(overall)),
        (
            "tasks",
            Value::Array(tasks.iter().map(|t| t.value.clone()).collect()),
        ),
    ]);
    (value, tasks)
}

fn header(readable: &Value) -> Value {
    obj(vec![
        ("id", readable["id"].clone()),
        ("title", readable["title"].clone()),
        ("progress", readable["progress"].clone()),
    ])
}

fn p4(task: &ReadableTask) -> &str {
    task.effective.as_deref().unwrap_or("P4")
}

fn pick(task: &Value, keys: &[(&str, &str)]) -> Map<String, Value> {
    let mut out = Map::new();
    for (to, from) in keys {
        out.insert(
            (*to).into(),
            task.get(*from).cloned().unwrap_or(Value::Null),
        );
    }
    out
}

/// `timeline_pull`.
pub fn execute_pull(
    session: &TimelineSession,
    config: &Config,
    args: &JsJson,
) -> Result<String, TimelineError> {
    let view = &session.state.view;
    let id = match arg(args, "tree") {
        None => view.active_tree_id.clone(),
        some => Some(tree_id_arg(some, "tree")?),
    };
    let tree = view.trees.iter().find(|t| Some(&t.id) == id.as_ref());
    if arg(args, "tree").is_some() && tree.is_none() {
        return Err(plain("Unknown task tree"));
    }
    let default = Value::from(config.max_tasks.min(12));
    let max = config.max_tasks as f64;
    let limit = parse_argument(
        |c: &mut Check, v| c.num(v, true, Some((1.0, true)), Some((max, true))),
        Some(arg(args, "limit").unwrap_or(&default)),
        "limit",
    )? as usize;
    let readable = tree.map(readable_tree);
    let leaves: Vec<&ReadableTask> = readable
        .as_ref()
        .map(|(_, tasks)| {
            tasks
                .iter()
                .filter(|t| t.leaf && t.status != Status::Retired)
                .collect()
        })
        .unwrap_or_default();
    let mut counts = [0usize; 5];
    for task in &leaves {
        let index = match task.status {
            Status::Active => 0,
            Status::Pending => 1,
            Status::Blocked => 2,
            Status::Paused => 3,
            _ => 4,
        };
        counts[index] += 1;
    }
    let work: Vec<&ReadableTask> = leaves
        .iter()
        .copied()
        .filter(|t| matches!(t.status, Status::Active | Status::Pending))
        .collect();
    let blocked: Vec<&ReadableTask> = leaves
        .iter()
        .copied()
        .filter(|t| t.status == Status::Blocked)
        .collect();
    let mut candidates = if work.is_empty() {
        blocked.clone()
    } else {
        work.clone()
    };
    candidates.sort_by(|a, b| {
        p4(a)
            .cmp(p4(b))
            .then_with(|| (b.status == Status::Active).cmp(&(a.status == Status::Active)))
    });
    let next = if !work.is_empty() {
        "work"
    } else if !blocked.is_empty() {
        "recheck-blocked"
    } else if counts[3] > 0 {
        "paused"
    } else if !leaves.is_empty() {
        "done"
    } else {
        "plan"
    };
    let mut out = Map::new();
    out.insert(
        "tree".into(),
        readable.as_ref().map_or(Value::Null, |(v, _)| header(v)),
    );
    out.insert("next".into(), next.into());
    out.insert(
        "counts".into(),
        obj(vec![
            ("active", counts[0].into()),
            ("pending", counts[1].into()),
            ("blocked", counts[2].into()),
            ("paused", counts[3].into()),
            ("done", counts[4].into()),
        ]),
    );
    out.insert(
        "tasks".into(),
        Value::Array(
            candidates
                .iter()
                .take(limit)
                .map(|t| {
                    let mut m = pick(
                        &t.value,
                        &[
                            ("id", "id"),
                            ("parent", "parent"),
                            ("title", "title"),
                            ("status", "status"),
                            ("done", "done"),
                            ("note", "note"),
                        ],
                    );
                    m.insert(
                        "priority".into(),
                        t.effective.clone().map_or(Value::Null, Value::from),
                    );
                    Value::Object(m)
                })
                .collect(),
        ),
    );
    out.insert("total".into(), candidates.len().into());
    out.insert("hasMore".into(), (candidates.len() > limit).into());
    if let Some(error) = &view.error {
        out.insert("error".into(), error.clone().into());
    }
    Ok(stringify(&Value::Object(out)))
}

/// `timeline_read`.
pub fn execute_read(session: &TimelineSession, args: &JsJson) -> Result<String, TimelineError> {
    let view = &session.state.view;
    let given = |key: &str| arg(args, key).is_some();
    if given("annotation") || given("report") {
        if ["tree", "task", "status", "limit"].iter().any(|k| given(k))
            || (given("annotation") && given("report"))
        {
            return Err(plain("Read one report or annotation without other filters"));
        }
        if let Some(wanted) = arg(args, "annotation") {
            let Some(annotation) = view
                .annotations
                .iter()
                .find(|a| Some(&a.id) == wanted.as_str().map(str::to_owned).as_ref())
            else {
                return Err(plain("Unknown user annotation"));
            };
            let context = match &annotation.target {
                Target::Report { report } => {
                    view.reports.iter().find(|r| &r.id == report).map(to_value)
                }
                Target::Tree { tree } => view
                    .trees
                    .iter()
                    .find(|t| &t.id == tree)
                    .map(|t| readable_tree(t).0),
                Target::Task { tree, task } => {
                    view.trees.iter().find(|t| &t.id == tree).and_then(|t| {
                        readable_tree(t)
                            .1
                            .into_iter()
                            .find(|k| &k.id == task)
                            .map(|k| k.value)
                    })
                }
            };
            let mut out = Map::new();
            out.insert("annotation".into(), to_value(annotation));
            if let Some(context) = context {
                out.insert("context".into(), context);
            }
            return Ok(stringify(&Value::Object(out)));
        }
        let wanted = arg(args, "report").and_then(Value::as_str);
        let Some(report) = view.reports.iter().find(|r| Some(r.id.as_str()) == wanted) else {
            return Err(plain("Unknown Timeline report"));
        };
        let notes: Vec<Value> = view
            .annotations
            .iter()
            .filter(|a| matches!(&a.target, Target::Report { report: r } if *r == report.id))
            .map(to_value)
            .collect();
        return Ok(stringify(&obj(vec![
            ("report", to_value(report)),
            ("annotations", Value::Array(notes)),
        ])));
    }
    let wanted = arg(args, "tree")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .or(view.active_tree_id.clone());
    let tree = view.trees.iter().find(|t| Some(&t.id) == wanted.as_ref());
    if given("tree") && tree.is_none() {
        return Err(plain("Unknown task tree"));
    }
    let readable = tree.map(readable_tree);
    if given("status") || given("limit") {
        if given("task") {
            return Err(plain("Use either task or a status query"));
        }
        let status = arg(args, "status")
            .and_then(Value::as_str)
            .unwrap_or("unfinished")
            .to_owned();
        let default = Value::from(12);
        let limit = parse_argument(
            |c: &mut Check, v| c.num(v, true, Some((1.0, true)), Some((50.0, true))),
            Some(arg(args, "limit").unwrap_or(&default)),
            "limit",
        )? as usize;
        let mut tasks: Vec<&ReadableTask> = readable
            .as_ref()
            .map(|(_, tasks)| {
                tasks
                    .iter()
                    .filter(|t| {
                        t.leaf
                            && if status == "unfinished" {
                                !matches!(t.status, Status::Done | Status::Retired)
                            } else {
                                t.status.as_str() == status
                            }
                    })
                    .collect()
            })
            .unwrap_or_default();
        tasks.sort_by(|a, b| p4(a).cmp(p4(b)));
        let tree_id = tree.map(|t| t.id.clone());
        let list: Vec<Value> = tasks
            .iter()
            .take(limit)
            .map(|t| {
                let mut m = pick(
                    &t.value,
                    &[
                        ("id", "id"),
                        ("parent", "parent"),
                        ("title", "title"),
                        ("status", "status"),
                        ("done", "done"),
                        ("note", "note"),
                        ("priority", "priority"),
                        ("effectivePriority", "effectivePriority"),
                    ],
                );
                let open = view
                    .annotations
                    .iter()
                    .filter(|a| {
                        a.reply.is_none()
                            && matches!(&a.target, Target::Task { tree, task }
                                if Some(tree) == tree_id.as_ref() && *task == t.id)
                    })
                    .count();
                m.insert("openAnnotations".into(), open.into());
                Value::Object(m)
            })
            .collect();
        return Ok(stringify(&obj(vec![
            (
                "tree",
                readable.as_ref().map_or(Value::Null, |(v, _)| header(v)),
            ),
            ("tasks", Value::Array(list)),
            ("total", tasks.len().into()),
            ("hasMore", (tasks.len() > limit).into()),
        ])));
    }
    let wanted_task = arg(args, "task").and_then(Value::as_str);
    let task = wanted_task.and_then(|id| {
        readable
            .as_ref()
            .and_then(|(_, tasks)| tasks.iter().find(|t| t.id == id))
    });
    if given("task") && task.is_none() {
        return Err(plain("Unknown task"));
    }
    let mut out = Map::new();
    out.insert(
        "tree".into(),
        match task {
            None => readable.as_ref().map_or(Value::Null, |(v, _)| v.clone()),
            Some(_) => {
                // `{ id: tree?.id, title: tree?.title, progress }`: undefined members are dropped.
                let mut m = Map::new();
                if let Some(tree) = tree {
                    m.insert("id".into(), tree.id.clone().into());
                    m.insert("title".into(), tree.title.clone().into());
                }
                if let Some((v, _)) = &readable {
                    m.insert("progress".into(), v["progress"].clone());
                }
                Value::Object(m)
            }
        },
    );
    if let Some(task) = task {
        out.insert("task".into(), task.value.clone());
    }
    out.insert("trees".into(), tree_list(&view.trees));
    let recent = &view.reports[view.reports.len().saturating_sub(3)..];
    out.insert(
        "reports".into(),
        obj(vec![
            ("total", view.reports.len().into()),
            ("recent", to_value(&recent)),
        ]),
    );
    let tree_id = tree.map(|t| t.id.as_str());
    out.insert(
        "annotations".into(),
        Value::Array(
            view.annotations
                .iter()
                .filter(|a| match &a.target {
                    Target::Report { .. } => false,
                    Target::Tree { tree } => {
                        Some(tree.as_str()) == tree_id && wanted_task.is_none()
                    }
                    Target::Task { tree, task } => {
                        Some(tree.as_str()) == tree_id && wanted_task.is_none_or(|w| w == task)
                    }
                })
                .map(to_value)
                .collect(),
        ),
    );
    out.insert(
        "error".into(),
        view.error.clone().map_or(Value::Null, Value::from),
    );
    Ok(stringify(&Value::Object(out)))
}

/// `timeline_reply`.
pub fn execute_reply(
    session: &mut TimelineSession,
    host: &mut dyn SessionHost,
    args: &JsJson,
    now: f64,
) -> Result<String, TimelineError> {
    durable(session, host)?;
    let sid = session.id.clone();
    let id = parse_argument(parse_annotation_id, arg(args, "id"), "id")?;
    let text = parse_argument(parse_annotation_text, arg(args, "text"), "text")?;
    session.append(host, "plugin:timeline/reply", |state| {
        let Some(annotation) = state.view.annotations.iter().find(|a| a.id == id) else {
            return Err(plain("Unknown user annotation"));
        };
        if let Some(reply) = &annotation.reply {
            if reply.text != text {
                return Err(plain("A saved annotation reply cannot be replaced"));
            }
            return Ok(None);
        }
        Ok(Some(obj(vec![
            ("version", 1.into()),
            ("sessionId", sid.clone().into()),
            ("id", id.clone().into()),
            ("text", text.clone().into()),
            ("createdAt", js_number_value(now)),
        ])))
    })?;
    let annotation = session.state.view.annotations.iter().find(|a| a.id == id);
    let mut out = Map::new();
    out.insert("annotation".into(), id.clone().into());
    match annotation.and_then(|a| a.control.as_ref()) {
        None => {
            out.insert("resolved".into(), true.into());
        }
        Some(control) => {
            out.insert("replied".into(), true.into());
            out.insert(
                "planState".into(),
                control
                    .outcome
                    .as_ref()
                    .map_or("unconfirmed".to_owned(), |o| o.status.clone())
                    .into(),
            );
        }
    }
    Ok(stringify(&Value::Object(out)))
}
