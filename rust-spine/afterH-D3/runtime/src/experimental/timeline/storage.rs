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
use super::projection::{apply, fold_record, SessionEvent, TimelineState};
use super::protocol::UserEdit;
use super::records::{
    new_id, sha256_hex, sha256_hex_held, small, to_value, Annotation, Continuation, Control,
    Status, Target,
};
use super::tasks::{measure_all, priorities_of};
use super::zod::error_message;
use crate::experimental::liveshare_protocol::js_json::{self, JsJson};

/// The host side of one live Session.
pub trait SessionHost {
    /// `ctx.sessions.flush(session)`: make `pending` (Session log entries not yet durable, oldest
    /// first) durable. `Ok(false)` means no persistence listener; `Err` is the failure's message.
    /// Strings in the entries' data are held text: write them with [`stringify`].
    fn flush(&mut self, pending: &[SessionEntry]) -> Result<bool, String>;
    /// `Date.now()` for the Session log entries Timeline appends.
    fn now(&self) -> f64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0.0, |d| d.as_millis() as f64)
    }
    /// `logger.warn('Timeline tree change saved, but its notification failed', error)`: the
    /// host must log [`CONTINUATION_FAILED`] with `cause` (the refused admission or the receipt
    /// flush). There is no default, so no host drops the warning silently.
    fn continuation_failed(&mut self, cause: &str);
    /// The abort reason when the operation's signal is aborted.
    fn aborted(&self) -> Option<String> {
        None
    }
    /// Emit `timeline/priority` for this Session after a durable P0 change.
    fn priority_changed(&mut self) {}
    /// `agent.runMaintenance(work)`: run `work` inside the agent's maintenance window, with the
    /// host whose abort signal is the window's, and release the window before returning. `Err`
    /// when the window cannot be taken (the agent is running).
    fn run_maintenance(
        &mut self,
        work: &mut dyn FnMut(&mut dyn SessionHost) -> Result<(), TimelineError>,
    ) -> Result<(), TimelineError>;
    /// `agent.followup(message)` with this id and text, called after the maintenance window is
    /// released. Returns the Session log entries the admission appended (the
    /// `agent/inbox/spliced` event with `data.inserted[].id`, with the sequence and time the
    /// Session gave it), which Timeline folds and flushes; `Err` when the agent refused the
    /// message.
    fn followup(&mut self, id: &str, text: &str) -> Result<Vec<SessionEntry>, String>;
    /// Ids queued for the agent's next turn (`agent.inbox.nextTurn`).
    fn next_turn(&self) -> Vec<String>;
}

/// The warning the original logs when a saved tree change could not notify the agent.
pub const CONTINUATION_FAILED: &str = "Timeline tree change saved, but its notification failed";

/// The Session log entry type of an inbox splice.
pub const INBOX_SPLICED: &str = "agent/inbox/spliced";

/// One Session log entry: its sequence number, time, type and data, and whether it is an
/// `ignorable` record (Timeline's own records are).
#[derive(Clone, Debug, PartialEq)]
pub struct SessionEntry {
    pub seq: f64,
    pub time: f64,
    pub kind: String,
    /// Held JSON: the host writes it with [`js_json::stringify`].
    pub data: JsJson,
    pub ignorable: bool,
}

/// The `z.json()` nesting (an appended request's `request`, a checkpoint's `metadata`) past which
/// zod's recursive validation overflows V8's stack. An APPROXIMATION: the limit depends on the
/// engine, the JIT tier and the stack in use. Measured on this machine with Node 26.13.1 and
/// `tsx` against the pinned sources, nested arrays under the field:
/// - warm (binary search in one process): `Checkpoint.fromString` 1,562, `fromJson` 1,771-1,776,
///   `requestRecordSchema.parse` 1,874-1,875;
/// - cold (one call per fresh process): checkpoint about 1,310-1,340, request 1,250-1,275;
/// - under vitest: 2,000 pass, 2,050 throw; Codex saw `fromJson` throw at 1,750 and Node 24 at
///   about 1,600 (request) and 1,850 (checkpoint).
///
/// This port uses the lowest warm figure, rounded down, and keeps it (Codex a8): a cold first
/// call in a fresh process can overflow below it, which is a known difference.
pub const STACK_DEPTH: usize = 1_550;

/// V8's `RangeError` message for a stack overflow.
pub const STACK_OVERFLOW: &str = js_json::STACK_OVERFLOW;

/// `PLUGIN_RECORD_TYPE`: `plugin:` then `/`-separated lowercase segments.
fn is_plugin_record_type(kind: &str) -> bool {
    let Some(rest) = kind.strip_prefix("plugin:") else {
        return false;
    };
    rest.split('/').all(|segment| {
        let mut bytes = segment.bytes();
        bytes
            .next()
            .is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            && bytes.all(|b| {
                b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-')
            })
    })
}

impl SessionEntry {
    /// The event the projection reads from this entry (`pluginRecordOf` for records).
    pub fn event(&self) -> SessionEvent<'_> {
        match self.kind.as_str() {
            "session/end-seed" => SessionEvent::EndSeed {
                inherited: self.data["inherited"] == true,
            },
            "turn/start" => SessionEvent::TurnStart { time: self.time },
            "turn/end" => SessionEvent::TurnEnd { time: self.time },
            "tool/call" => SessionEvent::ToolCall,
            INBOX_SPLICED => SessionEvent::InboxSpliced {
                inserted: self.data["inserted"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|message| message["id"].as_str().map(str::to_owned))
                    .collect(),
            },
            kind if self.ignorable && is_plugin_record_type(kind) => SessionEvent::PluginRecord {
                kind,
                data: &self.data,
            },
            _ => SessionEvent::Other,
        }
    }
}

/// One live Session as Timeline sees it.
#[derive(Clone, Debug, PartialEq)]
pub struct TimelineSession {
    pub id: String,
    pub state: TimelineState,
    /// The Session log in order: entries other parts of the Session wrote (turns, tool calls,
    /// inbox splices) and Timeline's own records.
    pub log: Vec<SessionEntry>,
    /// The sequence number the next entry Timeline appends takes.
    pub next_seq: f64,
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
            next_seq: state.inherited,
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
            // Held from here on, so every early return drops it without recursion.
            let data = JsJson::from_held(data);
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
            // `JSON.parse(JSON.stringify(data))`, both without recursion. V8's stringify overflow
            // comes first, before the tree size limit.
            if js_json::stringify_overflows(&data, false) {
                return Err(TimelineError::new(STACK_OVERFLOW));
            }
            let serialized = stringify(&data);
            if kind == "plugin:timeline/tree" && serialized.len() > CHECKPOINT_BYTES {
                return Err(TimelineError::new("Task tree updates can save up to 2 MiB. Shorten task details or split work across trees."));
            }
            let encoded = js_json::parse(&serialized).expect("JSON.stringify output parses");
            drop(data);
            // `requestRecordSchema` validates `request` with the recursive `z.json()`, which
            // leaves `__proto__` members out unvisited; the other record schemas strip unknown
            // keys without visiting them.
            if kind == "plugin:timeline/request"
                && encoded.get("request").is_some_and(|request| {
                    1 + js_json::depth_omitting(request, Some("__proto__")) > STACK_DEPTH
                })
            {
                return Err(TimelineError::new(STACK_OVERFLOW));
            }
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
            self.log.push(SessionEntry {
                seq: self.next_seq,
                time: host.now(),
                kind: kind.to_owned(),
                data: encoded,
                ignorable: true,
            });
            self.next_seq += 1.0;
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

    /// Append Session log entries another part of the Session wrote (turns, tool calls, the
    /// agent's inbox splice), folding them as the projection does. They become durable with the
    /// next flush.
    pub fn record_events(&mut self, entries: Vec<SessionEntry>) {
        for entry in entries {
            self.state = apply(&self.state, entry.seq, &entry.event());
            if entry.seq >= self.next_seq {
                self.next_seq = entry.seq + 1.0;
            }
            self.log.push(entry);
        }
    }

    /// The Session as a restart reads it: only durable entries, replayed through the projection
    /// with their own sequence numbers and times.
    pub fn reopen(&self, initial: TimelineState) -> Self {
        let mut state = initial;
        let mut next_seq = state.inherited;
        for entry in &self.log[..self.durable] {
            state = apply(&state, entry.seq, &entry.event());
            if entry.seq >= next_seq {
                next_seq = entry.seq + 1.0;
            }
        }
        Self {
            id: self.id.clone(),
            state,
            log: self.log[..self.durable].to_vec(),
            next_seq,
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
        let mut done: Option<(Value, Option<(String, String)>)> = None;
        host.run_maintenance(&mut |window| {
            done = Some(transfer(
                session,
                window,
                request,
                config,
                now,
                new_message_id,
            )?);
            Ok(())
        })?;
        // The maintenance window is released here, before the agent is woken.
        let (mut result, notice) = done.expect("maintenance ran the transfer");
        if let Some((id, text)) = notice {
            // Persist the admission receipt before acknowledging it.
            let admitted = host.followup(&id, &text).and_then(|entries| {
                session.record_events(entries);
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
            // A failed notification is logged with its cause; the saved change stands.
            match admitted {
                Ok(()) => result["notified"] = true.into(),
                Err(cause) => host.continuation_failed(&cause),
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
                    sha256_hex_held(request_id)
                } else {
                    digest
                }),
            );
            let mut reused = false;
            let mut pending_notice: Option<(String, String)> = None;
            // Closures run before the append flushes, so a sample taken here is current.
            let aborted = AbortProbe(host.aborted());
            session.append(host, "plugin:timeline/import", |state| {
                aborted.check()?;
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
                aborted.check()?;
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
                aborted.check()?;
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

impl AbortProbe {
    fn check(&self) -> Result<(), TimelineError> {
        match &self.0 {
            Some(reason) => Err(TimelineError::new(reason.clone())),
            None => Ok(()),
        }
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
