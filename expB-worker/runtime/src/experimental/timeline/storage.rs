//! Port of `src/storage.ts`: user edits and the checked, flushed append of Timeline records.
//!
//! The host owns the live Session, its write queue, the agent lookup, maintenance windows and
//! follow-up admission. It reaches Timeline through [`SessionHost`]: every append flushes through
//! it before the next step runs, exactly where the original awaits `ctx.sessions.flush`, and
//! cancellation is checked where the original calls `signal.throwIfAborted()`.

use serde_json::{Map, Value};

use super::checkpoint::{iso_string, Checkpoint, CHECKPOINT_BYTES};
use super::config::Config;
use super::controls::pending_control;
use super::error::{TimelineError, TimelineErrorCode};
use super::json::{js_number_value, stringify};
use super::policy::MAX_ANNOTATIONS;
use super::projection::{fold_record, TimelineState};
use super::protocol::UserEdit;
use super::records::{
    new_id, sha256_hex, small, to_value, Annotation, Continuation, Control, Status, Target,
};
use super::tasks::{measure_all, priorities_of};
use super::zod::error_message;

/// The host side of one live Session.
pub trait SessionHost {
    /// `ctx.sessions.flush(session)`: make `pending` (records not yet durable, oldest first)
    /// durable. `Ok(false)` means no persistence listener; `Err` is the failure's message.
    fn flush(&mut self, pending: &[(String, Value)]) -> Result<bool, String>;
    /// The abort reason when the operation's signal is aborted.
    fn aborted(&self) -> Option<String> {
        None
    }
    /// Emit `timeline/priority` for this Session after a durable P0 change.
    fn priority_changed(&mut self) {}
    /// `agent.followup(message)` with this id and text.
    fn followup(&mut self, _id: &str, _text: &str) -> Result<(), String> {
        Ok(())
    }
    /// Ids queued for the agent's next turn (`agent.inbox.nextTurn`).
    fn next_turn(&self) -> Vec<String> {
        Vec::new()
    }
}

/// One live Session as Timeline sees it.
#[derive(Clone, Debug, PartialEq)]
pub struct TimelineSession {
    pub id: String,
    pub state: TimelineState,
    /// Records appended to the Session log in order: `(type, data)`.
    pub log: Vec<(String, Value)>,
    /// How many records of `log` are durable.
    pub durable: usize,
    /// `unflushed`: a buffered record waits for a flush (`Some(urgent)`).
    pub unflushed: Option<bool>,
}

fn changes_urgent_priority(previous: &TimelineState, next: &TimelineState, data: &Value) -> bool {
    let tree_id = data["treeId"].as_str().unwrap_or("");
    let task_id = data["taskId"].as_str().unwrap_or("");
    let before = previous.view.trees.iter().find(|t| t.id == tree_id);
    let after = next.view.trees.iter().find(|t| t.id == tree_id);
    let (Some(before), Some(after)) = (before, after) else {
        unreachable!("an accepted priority record only updates an existing tree");
    };
    if data["priority"] == "P0"
        || before
            .tasks
            .iter()
            .find(|t| t.id == task_id)
            .and_then(|t| t.priority.as_deref())
            == Some("P0")
    {
        return true;
    }
    let p0 = |tasks| {
        priorities_of(tasks)
            .get(task_id)
            .cloned()
            .flatten()
            .as_deref()
            == Some("P0")
    };
    p0(&before.tasks) != p0(&after.tasks)
}

/// `JSON.parse(JSON.stringify(data))` for values that are already JSON: numbers take their
/// JavaScript double value. Iterative, so nesting depth is not limited.
fn js_round_trip(mut data: Value) -> Value {
    let mut stack = vec![&mut data];
    while let Some(value) = stack.pop() {
        match value {
            Value::Number(n) => *value = js_number_value(n.as_f64().unwrap_or(f64::NAN)),
            Value::Array(items) => stack.extend(items.iter_mut()),
            Value::Object(map) => stack.extend(map.values_mut()),
            _ => {}
        }
    }
    data
}

fn persistence(message: &str) -> TimelineError {
    TimelineError::with_code(message, TimelineErrorCode::Persistence)
}

/// `signal.throwIfAborted()`.
pub fn check_aborted(host: &dyn SessionHost) -> Result<(), TimelineError> {
    match host.aborted() {
        Some(reason) => Err(TimelineError::new(reason)),
        None => Ok(()),
    }
}

impl TimelineSession {
    pub fn new(id: impl Into<String>, state: TimelineState) -> Self {
        Self {
            id: id.into(),
            state,
            log: Vec::new(),
            durable: 0,
            unflushed: None,
        }
    }

    /// `ctx.sessions.flush(session)` outside an append: the raw failure, or the given refusal
    /// when no listener persists the Session.
    pub fn flush_raw(
        &mut self,
        host: &mut dyn SessionHost,
        refusal: &str,
    ) -> Result<(), TimelineError> {
        match host.flush(&self.log[self.durable..]) {
            Ok(true) => {
                self.durable = self.log.len();
                Ok(())
            }
            Ok(false) => Err(TimelineError::new(refusal)),
            Err(error) => Err(TimelineError::new(error)),
        }
    }

    /// `append(session, type, change)`: derive a record from the latest state, check it, fold it,
    /// buffer it, then flush the Session through the host before returning.
    pub fn append(
        &mut self,
        host: &mut dyn SessionHost,
        kind: &str,
        change: impl FnOnce(&TimelineState) -> Result<Option<Value>, TimelineError>,
    ) -> Result<(), TimelineError> {
        let previous = self.state.clone();
        if let Some(data) = change(&previous)? {
            if data["sessionId"].as_str() != Some(self.id.as_str()) {
                return Err(TimelineError::new(
                    "Timeline update belongs to another session",
                ));
            }
            let annotations = previous.view.annotations.len();
            if (kind == "plugin:timeline/annotation" && annotations >= MAX_ANNOTATIONS)
                || (kind == "plugin:timeline/import"
                    && data["annotations"]
                        .as_array()
                        .is_some_and(|a| annotations + a.len() > MAX_ANNOTATIONS))
            {
                return Err(TimelineError::new(format!(
                    "Timeline can hold up to {MAX_ANNOTATIONS} discussions per Session"
                )));
            }
            let serialized = stringify(&data);
            if kind == "plugin:timeline/tree" && serialized.len() > CHECKPOINT_BYTES {
                return Err(TimelineError::new("Task tree updates can save up to 2 MiB. Shorten task details or split work across trees."));
            }
            let encoded = js_round_trip(data);
            let next = if kind == "plugin:timeline/request" {
                // `requestRecordSchema.parse(encoded)` throws the ZodError.
                let issues = small::request(&encoded);
                if !issues.is_empty() {
                    return Err(TimelineError::new(error_message(&issues)));
                }
                previous.clone()
            } else {
                fold_record(&previous, kind, &encoded)
                    .ok_or_else(|| TimelineError::new("Invalid Timeline update"))?
            };
            let urgent = self.unflushed == Some(true)
                || (kind == "plugin:timeline/priority"
                    && encoded.get("priority").is_some()
                    && changes_urgent_priority(&previous, &next, &encoded));
            self.state = next;
            self.log.push((kind.to_owned(), encoded));
            self.unflushed = Some(urgent);
        }
        // A no-op can see a buffered record left by an unsuccessful flush.
        let Some(urgent) = self.unflushed else {
            return Ok(());
        };
        match host.flush(&self.log[self.durable..]) {
            Ok(true) => {}
            Ok(false) | Err(_) => {
                return Err(persistence(
                    "Timeline could not save the Session. Check storage and retry.",
                ))
            }
        }
        self.durable = self.log.len();
        self.unflushed = None;
        if urgent {
            host.priority_changed();
        }
        Ok(())
    }

    /// The Session as a restart reads it: only durable records, replayed through `fold`.
    pub fn reopen(&self, initial: TimelineState) -> Self {
        let mut state = initial;
        for (kind, data) in &self.log[..self.durable] {
            if kind != "plugin:timeline/request" {
                if let Some(next) = fold_record(&state, kind, data) {
                    state = next;
                }
            }
        }
        Self {
            id: self.id.clone(),
            state,
            log: self.log[..self.durable].to_vec(),
            durable: self.durable,
            unflushed: None,
        }
    }
}

/// The result of one user edit (`UserEditResult`), as JSON in the original's key order.
#[derive(Clone, Debug, PartialEq)]
pub struct EditOutcome {
    pub result: Value,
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

/// `TimelineStorage.edit` after the session is resolved and flushed. `now` is `Date.now()`;
/// `new_message_id` makes a user message id for a notice. `next_turn` lists the ids queued for the
/// agent's next turn (import reuse check).
pub fn edit(
    session: &mut TimelineSession,
    host: &mut dyn SessionHost,
    request: &UserEdit,
    config: &Config,
    now: f64,
    new_message_id: &mut dyn FnMut() -> String,
) -> Result<EditOutcome, TimelineError> {
    session.flush_raw(host, "Timeline requires durable session persistence")?;
    if matches!(request, UserEdit::Import { .. } | UserEdit::Remove { .. }) {
        // The host runs this inside `agent.runMaintenance`.
        let (mut result, notice) = transfer(session, host, request, config, now, new_message_id)?;
        if let Some((id, text)) = notice {
            // Wake the agent after maintenance; persist the admission before acknowledging it.
            let admitted = host.followup(&id, &text).and_then(|()| {
                if matches!(request, UserEdit::Import { .. }) {
                    session
                        .flush_raw(
                            host,
                            "Timeline continuation requires durable session persistence",
                        )
                        .map_err(|e| e.message)
                } else {
                    Ok(())
                }
            });
            // A failed notification is logged by the host; the saved change stands.
            if admitted.is_ok() {
                result["notified"] = true.into();
            }
        }
        return Ok(EditOutcome { result });
    }
    let sid = session.id.clone();
    match request {
        UserEdit::Delivery { id, delivery, .. } => {
            session.append(host, "plugin:timeline/delivery", |state| {
                let annotation = state.view.annotations.iter().find(|a| &a.id == id);
                let Some(control) = annotation.and_then(|a| a.control.as_ref()) else {
                    return Err(plain("Unknown Timeline control request"));
                };
                if control.delivery != "sending" {
                    return Ok(None);
                }
                Ok(Some(obj(vec![
                    ("version", 1.into()),
                    ("sessionId", sid.clone().into()),
                    ("id", id.clone().into()),
                    ("delivery", delivery.clone().into()),
                ])))
            })?;
            Ok(EditOutcome {
                result: obj(vec![("action", "delivery".into())]),
            })
        }
        UserEdit::Control {
            target,
            id,
            intent,
            text,
            ..
        } => control(session, host, target, id, intent, text, now),
        UserEdit::Priority {
            tree,
            task,
            priority,
            ..
        } => {
            session.append(host, "plugin:timeline/priority", |state| {
                let found = state
                    .view
                    .trees
                    .iter()
                    .find(|t| &t.id == tree)
                    .and_then(|t| t.tasks.iter().find(|k| &k.id == task));
                let Some(found) = found.filter(|t| t.status != Status::Retired) else {
                    return Err(plain("Unknown available Timeline task"));
                };
                if &found.priority == priority {
                    return Ok(None);
                }
                Ok(Some(obj(vec![
                    ("version", 1.into()),
                    ("sessionId", sid.clone().into()),
                    ("treeId", tree.clone().into()),
                    ("taskId", found.id.clone().into()),
                    (
                        "priority",
                        priority.clone().map_or(Value::Null, Value::from),
                    ),
                    ("createdAt", js_number_value(now)),
                ])))
            })?;
            Ok(EditOutcome {
                result: obj(vec![("action", "priority".into())]),
            })
        }
        UserEdit::Import { .. } | UserEdit::Remove { .. } => unreachable!("handled above"),
        UserEdit::Annotate {
            target, id, text, ..
        } => annotate(session, host, target, id, text, now),
    }
}

/// `transfer`: import or remove a tree inside the agent's maintenance window. Returns the result
/// and the notice to admit afterwards.
fn transfer(
    session: &mut TimelineSession,
    host: &mut dyn SessionHost,
    request: &UserEdit,
    config: &Config,
    now: f64,
    new_message_id: &mut dyn FnMut() -> String,
) -> Result<(Value, Option<(String, String)>), TimelineError> {
    let sid = session.id.clone();
    let outcome = match request {
        UserEdit::Import {
            id: request_id,
            content,
            copy,
            continue_,
            ..
        } => {
            let checkpoint = Checkpoint::from_string(content).map_err(TimelineError::new)?;
            let digest = sha256_hex(&stringify(&checkpoint.to_json()));
            let id = new_id(
                "tree",
                Some(&if *copy {
                    sha256_hex(request_id)
                } else {
                    digest
                }),
            );
            let mut reused = false;
            let mut pending_notice: Option<(String, String)> = None;
            // Closures run before the append flushes, so a sample taken here is current.
            let aborted = AbortProbe(host.aborted());
            session.append(host, "plugin:timeline/import", |state| {
                check_aborted(&aborted)?;
                if let Some(previous) = state.calls.iter().find(|c| &c.id == request_id) {
                    if previous.tree != id {
                        return Err(plain(
                            "Import request identity was already used for another checkpoint",
                        ));
                    }
                    if !state.view.trees.iter().any(|t| t.id == id) {
                        return Err(plain(
                            "This import was removed. Start a new import to restore it.",
                        ));
                    }
                    reused = true;
                    return Ok(None);
                }
                if let Some(prepared) = state
                    .prepared_import
                    .as_ref()
                    .filter(|p| &p.call_id == request_id)
                {
                    if prepared.tree.id != id {
                        return Err(plain(
                            "Import request identity was already used for another checkpoint",
                        ));
                    }
                    reused = true;
                    return Ok(None);
                }
                let existing = state.view.trees.iter().find(|t| t.id == id);
                if existing.is_none() && state.view.trees.len() >= config.max_trees {
                    return Err(TimelineError::new(format!(
                        "At most {} task trees; remove an unused tree first",
                        config.max_trees
                    )));
                }
                if checkpoint.tasks.len() > config.max_tasks {
                    return Err(TimelineError::new(format!(
                        "At most {} tasks per tree",
                        config.max_tasks
                    )));
                }
                let restored = checkpoint.restore(&id, now).map_err(TimelineError::new)?;
                let tree = existing.cloned().unwrap_or(restored.tree.clone());
                reused = existing.is_some();
                let resume = if restored.resume.is_empty() {
                    "none".to_owned()
                } else {
                    restored.resume.join(", ")
                };
                let text = format!(
                    "Continue task tree {} ({}) from its saved progress. Tasks active at the checkpoint: {resume}. Preserve other user pauses and recheck blockers.",
                    stringify(&Value::from(tree.title.clone())),
                    tree.id
                );
                let continuation = continue_.then(|| Continuation {
                    id: new_message_id(),
                    text,
                });
                let mut data = obj(vec![
                    ("version", 1.into()),
                    ("sessionId", sid.clone().into()),
                    ("callId", request_id.clone().into()),
                    ("tree", to_value(&tree)),
                    (
                        "annotations",
                        if existing.is_none() {
                            to_value(&restored.annotations)
                        } else {
                            Value::Array(Vec::new())
                        },
                    ),
                    ("prepared", true.into()),
                ]);
                if let Some(c) = continuation {
                    data["continuation"] = to_value(&c);
                }
                Ok(Some(data))
            })?;
            // Closures run before the append flushes, so a sample taken here is current.
            let aborted = AbortProbe(host.aborted());
            session.append(host, "plugin:timeline/import-ready", |state| {
                if state.prepared_import.as_ref().map(|p| &p.call_id) != Some(request_id) {
                    return Ok(None);
                }
                check_aborted(&aborted)?;
                Ok(Some(obj(vec![
                    ("version", 1.into()),
                    ("sessionId", sid.clone().into()),
                    ("callId", request_id.clone().into()),
                ])))
            })?;
            let state = &session.state;
            let call = state.calls.iter().find(|c| &c.id == request_id);
            let tree = state.view.trees.iter().find(|t| t.id == id);
            let (Some(call), Some(_)) = (call, tree) else {
                panic!("Timeline import was not published");
            };
            let mut notified = false;
            if *continue_ {
                if let Some(continuation) = &call.continuation {
                    if call.notified == Some(true) {
                        notified = !host.next_turn().contains(&continuation.id);
                    } else {
                        pending_notice = Some((continuation.id.clone(), continuation.text.clone()));
                    }
                }
            }
            (
                obj(vec![
                    ("action", "import".into()),
                    ("tree", id.into()),
                    ("reused", reused.into()),
                    ("notified", notified.into()),
                ]),
                pending_notice,
            )
        }
        UserEdit::Remove { tree, draft, .. } => {
            let mut removed = false;
            let mut was_draft = false;
            let mut notice = None;
            // Closures run before the append flushes, so a sample taken here is current.
            let aborted = AbortProbe(host.aborted());
            session.append(host, "plugin:timeline/remove", |state| {
                check_aborted(&aborted)?;
                if *draft == Some(true) && state.has_turn {
                    return Err(plain("This conversation has started. Remove the task tree from its menu instead."));
                }
                let Some(found) = state.view.trees.iter().find(|t| &t.id == tree) else {
                    return Ok(None);
                };
                removed = true;
                was_draft = !state.has_turn;
                if !was_draft {
                    notice = Some((
                        new_message_id(),
                        format!(
                            "User removed task tree {} ({}) from this session. Leave it removed unless the user requests it again.",
                            stringify(&Value::from(found.title.clone())),
                            found.id
                        ),
                    ));
                }
                Ok(Some(obj(vec![
                    ("version", 1.into()),
                    ("sessionId", sid.clone().into()),
                    ("treeId", found.id.clone().into()),
                ])))
            })?;
            (
                obj(vec![
                    ("action", "remove".into()),
                    ("removed", removed.into()),
                    ("notified", false.into()),
                    ("draft", was_draft.into()),
                ]),
                notice,
            )
        }
        _ => unreachable!("transfer handles import and remove"),
    };
    check_aborted(&*host)?;
    Ok(outcome)
}

/// The abort state sampled for one change closure (`host` is lent to `append` meanwhile).
struct AbortProbe(Option<String>);

impl SessionHost for AbortProbe {
    fn flush(&mut self, _: &[(String, Value)]) -> Result<bool, String> {
        Ok(true)
    }
    fn aborted(&self) -> Option<String> {
        self.0.clone()
    }
}

fn progress_value(measure: Option<&super::tasks::Measure>) -> Value {
    measure.map_or(Value::Null, |m| {
        obj(vec![
            ("progress", js_number_value(m.progress)),
            ("status", m.status.as_str().into()),
        ])
    })
}

fn annotate(
    session: &mut TimelineSession,
    host: &mut dyn SessionHost,
    target: &Target,
    id: &str,
    text: &str,
    now: f64,
) -> Result<EditOutcome, TimelineError> {
    let sid = session.id.clone();
    let mut saved: Option<Annotation> = None;
    let mut context: Option<Value> = None;
    session.append(host, "plugin:timeline/annotation", |state| {
        let existing = state.view.annotations.iter().find(|a| a.id == id);
        if existing.is_some_and(|e| {
            e.control.is_some()
                || e.text != text
                || stringify(&to_value(&e.target)) != stringify(&to_value(target))
        }) {
            return Err(plain(
                "An annotation identity cannot be reused for different content",
            ));
        }
        match target {
            Target::Report { report } => {
                let Some(found) = state.view.reports.iter().find(|r| &r.id == report) else {
                    return Err(plain("Unknown Timeline report"));
                };
                context = Some(obj(vec![
                    ("kind", "report".into()),
                    ("report", found.id.clone().into()),
                    (
                        "start",
                        iso_string(found.start).map_err(TimelineError::new)?.into(),
                    ),
                    (
                        "end",
                        iso_string(found.end).map_err(TimelineError::new)?.into(),
                    ),
                    ("level", js_number_value(found.level)),
                    ("summary", to_value(&found.summary)),
                ]));
            }
            Target::Tree { tree } | Target::Task { tree, .. } => {
                let found = state.view.trees.iter().find(|t| &t.id == tree);
                let task = match target {
                    Target::Task { task, .. } => {
                        found.and_then(|t| t.tasks.iter().find(|k| &k.id == task))
                    }
                    _ => None,
                };
                let is_task = matches!(target, Target::Task { .. });
                let Some(found) = found.filter(|_| {
                    !is_task
                        || task.is_some_and(|t| t.status != Status::Retired || existing.is_some())
                }) else {
                    return Err(plain("Unknown available Timeline task"));
                };
                let measures = measure_all(&found.tasks, false);
                let progress = task.and_then(|t| measures.get(&Some(t.id.clone())));
                context = Some(obj(vec![
                    ("kind", if is_task { "task" } else { "tree" }.into()),
                    ("tree", found.id.clone().into()),
                    ("treeTitle", found.title.clone().into()),
                    ("task", task.map_or(Value::Null, |t| t.id.clone().into())),
                    (
                        "taskTitle",
                        task.map_or(Value::Null, |t| t.title.clone().into()),
                    ),
                    (
                        "status",
                        task.map_or(Value::Null, |t| t.status.as_str().into()),
                    ),
                    ("progress", progress_value(progress)),
                    (
                        "description",
                        task.map_or(found.description.clone(), |t| t.description.clone())
                            .into(),
                    ),
                    (
                        "note",
                        task.map_or(String::new(), |t| t.note.clone()).into(),
                    ),
                    (
                        "priority",
                        task.and_then(|t| t.priority.clone())
                            .map_or(Value::Null, Value::from),
                    ),
                    (
                        "details",
                        task.map_or(String::new(), |t| t.details.clone()).into(),
                    ),
                ]));
            }
        }
        let annotation = existing.cloned().unwrap_or(Annotation {
            id: id.to_owned(),
            target: target.clone(),
            text: text.to_owned(),
            created_at: now,
            reply: None,
            control: None,
        });
        let fresh = existing.is_none();
        saved = Some(annotation.clone());
        Ok(fresh.then(|| {
            obj(vec![
                ("version", 1.into()),
                ("sessionId", sid.clone().into()),
                ("annotation", to_value(&annotation)),
            ])
        }))
    })?;
    let (Some(saved), Some(context)) = (saved, context) else {
        panic!("Timeline annotation was not saved");
    };
    Ok(EditOutcome {
        result: obj(vec![
            ("action", "annotate".into()),
            ("annotation", to_value(&saved)),
            ("context", context),
        ]),
    })
}

fn control(
    session: &mut TimelineSession,
    host: &mut dyn SessionHost,
    target: &Target,
    id: &str,
    intent: &str,
    text: &str,
    now: f64,
) -> Result<EditOutcome, TimelineError> {
    let sid = session.id.clone();
    let mut saved: Option<Annotation> = None;
    let mut dispatch = false;
    let mut context = Value::Null;
    session.append(host, "plugin:timeline/annotation", |state| {
        let existing = state.view.annotations.iter().find(|a| a.id == id);
        if existing.is_some_and(|e| {
            e.control.as_ref().map(|c| c.action.as_str()) != Some(intent)
                || e.text != text
                || stringify(&to_value(&e.target)) != stringify(&to_value(target))
        }) {
            return Err(plain(
                "A request identity cannot be reused for different content",
            ));
        }
        let found = existing
            .or_else(|| pending_control(&state.view.annotations, target, &state.view.trees, now));
        if let Some(found) = found {
            context = obj(vec![("target", to_value(&found.target))]);
            saved = Some(found.clone());
            return Ok(None);
        }
        let tree_id = target.tree().unwrap_or("");
        let tree = state.view.trees.iter().find(|t| t.id == tree_id);
        let task = match target {
            Target::Task { task, .. } => tree.and_then(|t| t.tasks.iter().find(|k| &k.id == task)),
            _ => None,
        };
        let is_task = matches!(target, Target::Task { .. });
        let Some(tree) =
            tree.filter(|_| !is_task || task.is_some_and(|t| t.status != Status::Retired))
        else {
            return Err(plain("Unknown available Timeline task"));
        };
        context = obj(vec![
            ("target", to_value(target)),
            ("treeTitle", tree.title.clone().into()),
            (
                "taskTitle",
                task.map_or(Value::Null, |t| t.title.clone().into()),
            ),
        ]);
        let annotation = Annotation {
            id: id.to_owned(),
            target: target.clone(),
            text: text.to_owned(),
            created_at: now,
            reply: None,
            control: Some(Control {
                action: intent.to_owned(),
                delivery: "sending".into(),
                outcome: None,
            }),
        };
        saved = Some(annotation.clone());
        dispatch = true;
        Ok(Some(obj(vec![
            ("version", 1.into()),
            ("sessionId", sid.clone().into()),
            ("annotation", to_value(&annotation)),
        ])))
    })?;
    let saved = saved.expect("Timeline request was not saved");
    let current = session
        .state
        .view
        .annotations
        .iter()
        .find(|a| a.id == saved.id)
        .cloned();
    let dispatch = dispatch
        && current
            .as_ref()
            .and_then(|c| c.control.as_ref())
            .is_some_and(|c| c.outcome.is_none());
    Ok(EditOutcome {
        result: obj(vec![
            ("action", "control".into()),
            ("annotation", to_value(&current.unwrap_or(saved))),
            ("dispatch", dispatch.into()),
            ("context", context),
        ]),
    })
}

/// The persistence failure a host reports when its flush fails.
pub fn flush_failure() -> TimelineError {
    TimelineError::with_code(
        "Timeline could not save the Session. Check storage and retry.",
        TimelineErrorCode::Persistence,
    )
}
