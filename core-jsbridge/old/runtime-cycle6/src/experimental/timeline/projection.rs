//! Port of `src/projection.ts`: replay Timeline records and session activity into one state.
//!
//! The host's session projection registry is not ported; a host feeds each session event to
//! [`apply`] (key `timeline`, state version 9) and keeps the returned state.

use std::collections::HashSet;

use serde::Serialize;
use serde_json::Value;

use crate::experimental::liveshare_protocol::js_json::{deep_clone_map, dispose, JsJson};

use super::controls::{control_targets_overlap, reconcile_control};
use super::periods::{merge_ranges, Activity, TimeRange};
use super::policy::{HISTORY_MS, MAX_ANNOTATIONS, MINUTE_MS};
use super::records::{
    parse_import_record, parse_tree_record, safe, small, Annotation, Continuation, ImportRecord,
    Outcome, Status, Target, TaskReceipt, TimelineView, TreeRecord,
};
use super::tasks::record_task_history;

pub const PROJECTION_KEY: &str = "timeline";
pub const STATE_VERSION: u32 = 9;

/// One recent tool call or import that changed or selected a tree.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Call {
    pub id: String,
    pub tree: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receipt: Option<Option<TaskReceipt>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub continuation: Option<Continuation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notified: Option<bool>,
}

/// Session recovery facts and the current Timeline view. Saved states are read with
/// [`parse_state`], which applies the original recovery schema.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelineState {
    pub session_id: String,
    pub inherited: f64,
    pub has_turn: bool,
    pub tool_count: f64,
    pub covered: f64,
    pub last_report_end: f64,
    #[serde(with = "activity_serde")]
    pub activity: Activity,
    pub prepared_import: Option<ImportRecord>,
    pub calls: Vec<Call>,
    pub view: TimelineView,
}

mod activity_serde {
    use super::{Activity, TimeRange};
    use serde::{Serialize, Serializer};

    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Wire {
        start: f64,
        older_work_ms: f64,
        ranges: Vec<TimeRange>,
        open: Option<f64>,
    }

    pub fn serialize<S: Serializer>(a: &Activity, s: S) -> Result<S::Ok, S::Error> {
        Wire {
            start: a.start,
            older_work_ms: a.older_work_ms,
            ranges: a.ranges.clone(),
            open: a.open,
        }
        .serialize(s)
    }
}

/// `stateSchema.parse(saved)` for version-9 recovery: `hasTurn` defaults to `false` and `calls`
/// to `[]`; counters are nonnegative integers and at most 64 calls are kept. Unknown keys are
/// dropped. `Err` is the ZodError message.
pub fn parse_state(saved: &Value) -> Result<TimelineState, String> {
    use super::records::{
        parse_activity, parse_array, parse_continuation, parse_id, parse_import_record,
        parse_receipt, parse_view,
    };
    use super::zod::{error_message, Check};
    let mut c = Check::new();
    let state = (|| {
        let map = c.object(Some(saved))?;
        let before = c.issues.len();
        let counter = |c: &mut Check, key: &str| {
            c.at(key, |c| c.num(map.get(key), true, Some((0.0, true)), None))
        };
        let session_id = c.at("sessionId", |c| c.string(map.get("sessionId")));
        let inherited = counter(&mut c, "inherited");
        let has_turn = c.at("hasTurn", |c| match map.get("hasTurn") {
            None => Some(false),
            some => c.boolean(some),
        });
        let tool_count = counter(&mut c, "toolCount");
        let covered = counter(&mut c, "covered");
        let last_report_end = c.at("lastReportEnd", |c| c.number(map.get("lastReportEnd")));
        let activity = c.at("activity", |c| parse_activity(c, map.get("activity")));
        let prepared_import = c.at("preparedImport", |c| match map.get("preparedImport") {
            Some(Value::Null) => Some(None),
            some => parse_import_record(c, some).map(Some),
        });
        let calls = c.at("calls", |c| match map.get("calls") {
            None => Some(Vec::new()),
            some => parse_array(c, some, None, Some(64), |c, v| {
                let map = c.object(v)?;
                let before = c.issues.len();
                let id = c.at("id", |c| c.string(map.get("id")));
                let tree = c.at("tree", |c| parse_id(c, map.get("tree")));
                let receipt = c.at("receipt", |c| match map.get("receipt") {
                    None => Some(None),
                    Some(Value::Null) => Some(Some(None)),
                    some => parse_receipt(c, some).map(|r| Some(Some(r))),
                });
                let continuation = c.at("continuation", |c| match map.get("continuation") {
                    None => Some(None),
                    some => parse_continuation(c, some).map(Some),
                });
                let notified = match map.get("notified") {
                    None => Some(None),
                    some => c
                        .at("notified", |c| c.literal(some, &Value::Bool(true)))
                        .then_some(Some(true)),
                };
                if c.issues.len() != before {
                    return None;
                }
                Some(Call {
                    id: id?,
                    tree: tree?,
                    receipt: receipt?,
                    continuation: continuation?,
                    notified: notified?,
                })
            }),
        });
        let view = c.at("view", |c| parse_view(c, map.get("view")));
        if c.issues.len() != before {
            return None;
        }
        Some(TimelineState {
            session_id: session_id?,
            inherited: inherited?,
            has_turn: has_turn?,
            tool_count: tool_count?,
            covered: covered?,
            last_report_end: last_report_end?,
            activity: activity?,
            prepared_import: prepared_import?,
            calls: calls?,
            view: view?,
        })
    })();
    match state {
        Some(state) if c.ok() => Ok(state),
        _ => Err(error_message(&c.issues)),
    }
}

/// The session header fields `init` reads.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionHeader {
    pub id: String,
    pub created_at: f64,
    pub is_seeded: bool,
}

/// The session events the projection reads. A plugin record borrows the entry's held data, so an
/// event never owns a copy of a payload the projection may ignore.
#[derive(Clone, Debug, PartialEq)]
pub enum SessionEvent<'a> {
    /// `session/end-seed` with `data.inherited`.
    EndSeed {
        inherited: bool,
    },
    TurnStart {
        time: f64,
    },
    TurnEnd {
        time: f64,
    },
    ToolCall,
    /// `agent/inbox/spliced` with the ids of the inserted messages.
    InboxSpliced {
        inserted: Vec<String>,
    },
    /// A plugin record (`pluginRecordOf(event)`): its type and data.
    PluginRecord {
        kind: &'a str,
        data: &'a JsJson,
    },
    Other,
}

/// `init(header, inherited)`.
pub fn init(header: &SessionHeader, inherited: f64) -> TimelineState {
    TimelineState {
        session_id: header.id.clone(),
        inherited,
        has_turn: inherited > 0.0 || header.is_seeded,
        tool_count: 0.0,
        covered: 0.0,
        last_report_end: header.created_at,
        activity: Activity {
            start: header.created_at,
            older_work_ms: 0.0,
            ranges: Vec::new(),
            open: None,
        },
        prepared_import: None,
        calls: Vec::new(),
        view: TimelineView {
            trees: Vec::new(),
            annotations: Vec::new(),
            active_tree_id: None,
            reports: Vec::new(),
            error: None,
        },
    }
}

fn retain_activity(
    activity: &Activity,
    time: f64,
    covered_until: f64,
    base_saved: bool,
) -> Activity {
    let max = |a: f64, b: f64| crate::scalar_ops::max(&[a, b]);
    let min = |a: f64, b: f64| crate::scalar_ops::min(&[a, b]);
    let start = max(activity.start, time - HISTORY_MS);
    let mut older = if base_saved {
        0.0
    } else {
        activity.older_work_ms
    };
    let mut ranges: Vec<TimeRange> = Vec::new();
    for (from, to) in &activity.ranges {
        older += max(0.0, min(*to, start) - max(*from, covered_until));
        if *to > start {
            ranges.push((max(*from, start), *to));
        }
    }
    Activity {
        start,
        older_work_ms: older,
        ranges,
        open: activity.open,
    }
}

/// `apply(state, event)` for an event at `seq`.
pub fn apply(state: &TimelineState, seq: f64, event: &SessionEvent<'_>) -> TimelineState {
    if let SessionEvent::EndSeed { inherited: true } = event {
        let mut next = state.clone();
        next.calls.clear();
        next.prepared_import = None;
        next.view.annotations.retain(|note| {
            note.control
                .as_ref()
                .is_some_and(|c| c.outcome.as_ref().is_some_and(|o| o.status != "answered"))
                || note.control.is_none()
        });
        return next;
    }
    if seq < state.inherited {
        let &SessionEvent::PluginRecord { kind, data } = event else {
            return state.clone();
        };
        if !kind.starts_with("plugin:timeline/")
            || kind == "plugin:timeline/report"
            || kind == "plugin:timeline/failure"
        {
            return state.clone();
        }
        let Value::Object(map) = data.as_held() else {
            return state.clone();
        };
        let mut map = deep_clone_map(map);
        // `{ ...data, sessionId }`: the replaced value can be any depth.
        if let Some(old) = map.insert("sessionId".into(), state.session_id.clone().into()) {
            dispose(old);
        }
        let data = JsJson::from_held(Value::Object(map));
        return fold_record(state, kind, &data).unwrap_or_else(|| state.clone());
    }
    match event {
        SessionEvent::TurnStart { time } => {
            let mut next = state.clone();
            next.has_turn = true;
            next.activity.open = Some(*time);
            next
        }
        SessionEvent::TurnEnd { time } if state.activity.open.is_some() => {
            let open = state.activity.open.expect("checked");
            let mut ranges = state.activity.ranges.clone();
            ranges.push((open, *time));
            let activity = Activity {
                open: None,
                ranges: merge_ranges(&ranges),
                ..state.activity.clone()
            };
            let mut next = state.clone();
            next.activity = retain_activity(&activity, *time, state.last_report_end, false);
            next
        }
        SessionEvent::ToolCall => {
            let mut next = state.clone();
            next.tool_count += 1.0;
            next
        }
        SessionEvent::InboxSpliced { inserted } if !inserted.is_empty() => {
            let ids: HashSet<&str> = inserted.iter().map(String::as_str).collect();
            let hit = |call: &Call| {
                call.continuation
                    .as_ref()
                    .is_some_and(|c| ids.contains(c.id.as_str()))
            };
            if state
                .calls
                .iter()
                .any(|call| hit(call) && call.notified != Some(true))
            {
                let mut next = state.clone();
                for call in &mut next.calls {
                    if hit(call) {
                        call.notified = Some(true);
                    }
                }
                return next;
            }
            state.clone()
        }
        &SessionEvent::PluginRecord { kind, data } => {
            fold_record(state, kind, data).unwrap_or_else(|| state.clone())
        }
        _ => state.clone(),
    }
}

/// `foldRecord(state, record)`: the updated state, or `None` where the original returns its input
/// unchanged (an invalid or inapplicable change).
pub fn fold_record(state: &TimelineState, kind: &str, data: &Value) -> Option<TimelineState> {
    match kind {
        "plugin:timeline/import" | "plugin:timeline/import-ready" => {
            let ready = kind == "plugin:timeline/import-ready";
            let data: ImportRecord = if ready {
                let (session_id, call_id) = small::import_ready(data)?;
                let prepared = state.prepared_import.as_ref()?;
                if session_id != state.session_id || prepared.call_id != call_id {
                    return None;
                }
                prepared.clone()
            } else {
                safe(parse_import_record, data)?
            };
            if data.session_id != state.session_id
                || state.view.annotations.len() + data.annotations.len() > MAX_ANNOTATIONS
            {
                return None;
            }
            let mut ids: HashSet<String> = state
                .view
                .annotations
                .iter()
                .map(|n| n.id.clone())
                .collect();
            for note in &data.annotations {
                let bad = ids.contains(&note.id)
                    || note.control.is_some()
                    || match &note.target {
                        Target::Report { .. } => true,
                        Target::Tree { tree } => *tree != data.tree.id,
                        Target::Task { tree, task } => {
                            *tree != data.tree.id || !data.tree.tasks.iter().any(|t| &t.id == task)
                        }
                    };
                if bad {
                    return None;
                }
                ids.insert(note.id.clone());
            }
            if !ready && data.prepared == Some(true) {
                let mut next = state.clone();
                next.prepared_import = Some(data);
                return Some(next);
            }
            let mut next = apply_tree(state, &data.tree_record(), Some(&data));
            if ready {
                next.prepared_import = None;
            }
            next.view
                .annotations
                .extend(data.annotations.iter().cloned());
            Some(next)
        }
        "plugin:timeline/remove" => {
            let (session_id, tree_id) = small::removal(data)?;
            if session_id != state.session_id {
                return None;
            }
            let index = state.view.trees.iter().position(|t| t.id == tree_id)?;
            let mut next = state.clone();
            next.view.trees.retain(|t| t.id != tree_id);
            if state.view.active_tree_id.as_deref() == Some(tree_id.as_str()) {
                next.view.active_tree_id = next
                    .view
                    .trees
                    .get(index)
                    .or(next.view.trees.last())
                    .map(|t| t.id.clone());
            }
            next.view
                .annotations
                .retain(|n| n.target.tree() != Some(tree_id.as_str()));
            Some(next)
        }
        "plugin:timeline/annotation" => {
            let (session_id, annotation) = small::annotation(data)?;
            if session_id != state.session_id || annotation.reply.is_some() {
                return None;
            }
            if annotation
                .control
                .as_ref()
                .is_some_and(|c| c.delivery != "sending" || c.outcome.is_some())
            {
                return None;
            }
            let exists = match &annotation.target {
                Target::Report { report } => state.view.reports.iter().any(|r| &r.id == report),
                Target::Tree { tree } => state.view.trees.iter().any(|t| &t.id == tree),
                Target::Task { tree, task } => state.view.trees.iter().any(|t| {
                    &t.id == tree
                        && t.tasks
                            .iter()
                            .any(|k| &k.id == task && k.status != Status::Retired)
                }),
            };
            if !exists
                || state.view.annotations.len() >= MAX_ANNOTATIONS
                || state.view.annotations.iter().any(|a| a.id == annotation.id)
            {
                return None;
            }
            let annotation =
                reconcile_control(&annotation, &state.view.trees, annotation.created_at);
            let mut next = state.clone();
            for item in &mut next.view.annotations {
                let Some(control) = &mut item.control else {
                    continue;
                };
                if annotation.control.is_none()
                    || control
                        .outcome
                        .as_ref()
                        .is_some_and(|o| o.status != "answered")
                    || !control_targets_overlap(&item.target, &annotation.target, &state.view.trees)
                {
                    continue;
                }
                control.outcome = Some(Outcome {
                    status: "superseded".into(),
                    at: annotation.created_at,
                });
            }
            next.view.annotations.push(annotation);
            Some(next)
        }
        "plugin:timeline/delivery" => {
            let (session_id, id, delivery) = small::delivery(data)?;
            if session_id != state.session_id {
                return None;
            }
            let annotation = state.view.annotations.iter().find(|a| a.id == id)?;
            if annotation.control.as_ref().map(|c| c.delivery.as_str()) != Some("sending") {
                return None;
            }
            let mut next = state.clone();
            for item in &mut next.view.annotations {
                if item.id == id {
                    if let Some(control) = &mut item.control {
                        control.delivery = delivery.clone();
                    }
                }
            }
            Some(next)
        }
        "plugin:timeline/reply" => {
            let (session_id, id, text, created_at) = small::reply(data)?;
            if session_id != state.session_id {
                return None;
            }
            let annotation = state.view.annotations.iter().find(|a| a.id == id)?;
            if annotation.reply.is_some() {
                return None;
            }
            let mut next = state.clone();
            next.view.annotations = state
                .view
                .annotations
                .iter()
                .map(|item| {
                    if item.id != id {
                        return item.clone();
                    }
                    let mut replied: Annotation = item.clone();
                    replied.reply = Some(super::records::Reply {
                        text: text.clone(),
                        created_at,
                    });
                    if let Some(control) = &mut replied.control {
                        if control.outcome.is_none() {
                            control.outcome = Some(Outcome {
                                status: "answered".into(),
                                at: created_at,
                            });
                        }
                    }
                    reconcile_control(&replied, &state.view.trees, created_at)
                })
                .collect();
            Some(next)
        }
        "plugin:timeline/priority" => {
            let parsed = small::priority(data);
            let (session_id, tree_id, task_id, priority, created_at) = parsed?;
            let tree = state.view.trees.iter().find(|t| t.id == tree_id)?;
            let task = tree.tasks.iter().find(|t| t.id == task_id)?;
            if session_id != state.session_id || task.status == Status::Retired {
                return None;
            }
            let mut next = state.clone();
            for item in &mut next.view.trees {
                if item.id != tree_id {
                    continue;
                }
                let updated: Vec<_> = item
                    .tasks
                    .iter()
                    .map(|t| {
                        let mut t = t.clone();
                        if t.id == task_id {
                            t.priority = priority.clone();
                            t.updated_at = created_at;
                        }
                        t
                    })
                    .collect();
                item.tasks = record_task_history(&item.tasks, &updated, created_at);
            }
            Some(next)
        }
        "plugin:timeline/tree" => {
            let record = safe(parse_tree_record, data)?;
            if record.session_id != state.session_id {
                return None;
            }
            Some(apply_tree(state, &record, None))
        }
        "plugin:timeline/select" => {
            let (session_id, call_id, tree_id) = small::selection(data)?;
            if session_id != state.session_id || !state.view.trees.iter().any(|t| t.id == tree_id) {
                return None;
            }
            let mut next = state.clone();
            next.calls.retain(|c| c.id != call_id);
            next.calls.push(Call {
                id: call_id,
                tree: tree_id.clone(),
                receipt: None,
                continuation: None,
                notified: None,
            });
            trim_calls(&mut next.calls);
            next.view.active_tree_id = Some(tree_id);
            Some(next)
        }
        "plugin:timeline/report" => {
            let (session_id, report) = small::report(data)?;
            if session_id != state.session_id || report.end < report.start {
                return None;
            }
            let max = |a: f64, b: f64| crate::scalar_ops::max(&[a, b]);
            let newest_end = max(state.last_report_end, report.end);
            let cutoff = newest_end - HISTORY_MS;
            let last_report_end = if report.level == 0.0 {
                newest_end
            } else {
                state.last_report_end
            };
            let limit = 5 * (HISTORY_MS / MINUTE_MS).ceil() as usize;
            let previous = &state.view.reports;
            let mut reports: Vec<_> = previous
                .iter()
                .filter(|item| item.id != report.id && item.end >= cutoff)
                .cloned()
                .collect();
            reports.push(report.clone());
            if reports.len() > limit {
                reports.drain(0..reports.len() - limit);
            }
            let annotations = &state.view.annotations;
            let prune = reports.len() <= previous.len()
                && annotations
                    .iter()
                    .any(|n| matches!(n.target, Target::Report { .. }));
            let mut next = state.clone();
            if report.level == 0.0 {
                next.covered = max(
                    state.covered,
                    crate::scalar_ops::min(&[state.tool_count, report.covered]),
                );
            }
            next.last_report_end = last_report_end;
            next.activity = retain_activity(
                &state.activity,
                newest_end,
                last_report_end,
                report.level == 0.0 && report.end >= state.activity.start,
            );
            next.view.error = None;
            if prune {
                let ids: HashSet<&str> = reports.iter().map(|r| r.id.as_str()).collect();
                next.view.annotations.retain(|n| match &n.target {
                    Target::Report { report } => ids.contains(report.as_str()),
                    _ => true,
                });
            }
            next.view.reports = reports;
            Some(next)
        }
        "plugin:timeline/failure" => {
            let (session_id, _, message) = small::failure(data)?;
            if session_id != state.session_id {
                return None;
            }
            let mut next = state.clone();
            next.view.error = Some(message);
            Some(next)
        }
        _ => None,
    }
}

fn trim_calls(calls: &mut Vec<Call>) {
    if calls.len() > 64 {
        calls.drain(0..calls.len() - 64);
    }
}

fn apply_tree(
    state: &TimelineState,
    data: &TreeRecord,
    imported: Option<&ImportRecord>,
) -> TimelineState {
    let before = state.view.trees.iter().find(|t| t.id == data.tree.id);
    let at = crate::scalar_ops::max(
        &std::iter::once(data.tree.created_at)
            .chain(data.tree.tasks.iter().map(|t| t.updated_at))
            .collect::<Vec<_>>(),
    );
    let tree = match imported {
        None => {
            let mut tree = data.tree.clone();
            tree.tasks = record_task_history(
                before.map_or(&[][..], |b| &b.tasks[..]),
                &data.tree.tasks,
                at,
            );
            tree
        }
        Some(_) => before.cloned().unwrap_or_else(|| data.tree.clone()),
    };
    let mut next = state.clone();
    if before.is_none() {
        next.view.trees.push(tree);
    } else {
        for item in &mut next.view.trees {
            if item.id == tree.id {
                *item = tree.clone();
            }
        }
    }
    next.calls.retain(|c| c.id != data.call_id);
    next.calls.push(Call {
        id: data.call_id.clone(),
        tree: data.tree.id.clone(),
        receipt: data.receipt.clone(),
        continuation: imported.and_then(|i| i.continuation.clone()),
        notified: None,
    });
    trim_calls(&mut next.calls);
    next.view.active_tree_id = Some(data.tree.id.clone());
    let trees = next.view.trees.clone();
    for item in &mut next.view.annotations {
        if item.target.tree() == Some(data.tree.id.as_str()) {
            *item = reconcile_control(item, &trees, at);
        }
    }
    next
}
