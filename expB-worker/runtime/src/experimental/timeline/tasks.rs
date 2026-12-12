//! Port of `src/tasks.ts`: atomic task patches, task history, priorities and weighted progress.

use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;
use serde_json::{Map, Value};

use super::json::{js_number_value, stringify};
use super::records::{parse_array, parse_patch, Mode, Status, Task, TaskPatch};
use super::zod::{error_message, js_trim, Check};

/// The four categories of a segmented progress bar.
pub const PROGRESS_STATES: [&str; 4] = ["done", "active", "pending", "blocked"];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    pub fraction: f64,
    pub leaves: usize,
    pub titles: Vec<String>,
}

/// Weighted shares and leaf counts by displayed status (`done`, `active`, `pending`, `blocked`).
pub type ProgressParts = [Part; 4];

/// Weighted completion and the optional client-only breakdown.
#[derive(Clone, Debug, PartialEq)]
pub struct Measure {
    pub progress: f64,
    pub remaining: Option<f64>,
    pub status: Status,
    pub parts: Option<ProgressParts>,
}

fn remainder_state(status: Status) -> usize {
    match status {
        Status::Active => 1,
        Status::Blocked => 3,
        _ => 2,
    }
}

/// `patchTasks` failure: a plain message, or the `ZodError` a schema parse throws.
pub type TaskError = String;

fn has_note(patch: &TaskPatch) -> bool {
    patch
        .note
        .as_deref()
        .is_some_and(|note| !js_trim(note).is_empty())
}

/// Read a JSON patch batch the way `patchSchema.array().min(1).max(limit).parse` does.
pub fn parse_patches(input: &Value, limit: usize) -> Result<Vec<TaskPatch>, TaskError> {
    let mut c = Check::new();
    let patches = parse_array(&mut c, Some(input), Some(1), Some(limit), parse_patch);
    match patches {
        Some(patches) if c.ok() => Ok(patches),
        _ => Err(error_message(&c.issues)),
    }
}

/// `patchTasks`: apply an atomic batch; unknown parents, cycles, and invalid groups fail without
/// changing the input. `checkpoint` drops the reason requirement for imported statuses.
pub fn patch_tasks(
    previous: &[Task],
    patches: &[TaskPatch],
    at: f64,
    limit: usize,
    checkpoint: bool,
) -> Result<Vec<Task>, TaskError> {
    if patches.is_empty() || patches.len() > limit {
        let mut c = Check::new();
        c.items(patches.len(), Some(1), Some(limit));
        return Err(error_message(&c.issues));
    }
    let mut tasks: IndexMap<String, Task> = previous
        .iter()
        .map(|task| (task.id.clone(), task.clone()))
        .collect();
    let mut seen = HashSet::new();
    for patch in patches {
        if patch.subtree == Some(true) && patch.status != Some(Status::Retired) {
            return Err(
                "subtree:true requires status:\"retired\" and a note to retire the branch".into(),
            );
        }
        if !seen.insert(patch.id.clone()) {
            return Err(format!("Duplicate task {}", patch.id));
        }
        let before = tasks.get(&patch.id).cloned();
        let done = patch
            .done
            .or(before.as_ref().map(|b| b.done))
            .unwrap_or([0.0, 1.0]);
        if done[0] > done[1] {
            return Err("Completed units cannot exceed total units".into());
        }
        let status = patch.status.unwrap_or(if patch.done.is_none() {
            before.as_ref().map_or(Status::Pending, |b| b.status)
        } else if done[0] == done[1] {
            Status::Done
        } else if done[0] > 0.0 {
            Status::Active
        } else {
            Status::Pending
        });
        if before.is_some()
            && (patch.status.is_some()
                || patch.done.is_some()
                || patch.parent.is_some()
                || patch.time_share.is_some()
                || patch.remaining.is_some())
            && !has_note(patch)
        {
            return Err(format!(
                "Task {} needs a note explaining its change",
                patch.id
            ));
        }
        if !checkpoint
            && matches!(status, Status::Blocked | Status::Paused | Status::Retired)
            && !has_note(patch)
            && before.as_ref().map(|b| b.status) != Some(status)
        {
            return Err(format!("Task {} needs a reason", patch.id));
        }
        if before.as_ref().map(|b| b.status) == Some(Status::Retired) && patch.status.is_none() {
            return Err("Restoring a task needs an explicit status".into());
        }
        let title = patch
            .title
            .clone()
            .or(before.as_ref().map(|b| b.title.clone()));
        // `taskSchema.parse`: a new task without a title is the one field that can fail here.
        let Some(title) = title else {
            let mut c = Check::new();
            c.at("title", |c| c.invalid_type("string", None));
            return Err(error_message(&c.issues));
        };
        let task = Task {
            id: patch.id.clone(),
            parent: match &patch.parent {
                Some(parent) => parent.clone(),
                None => before.as_ref().and_then(|b| b.parent.clone()),
            },
            title,
            description: patch
                .description
                .clone()
                .or(before.as_ref().map(|b| b.description.clone()))
                .unwrap_or_default(),
            status,
            done: if status == Status::Done {
                [done[1], done[1]]
            } else {
                done
            },
            time_share: patch
                .time_share
                .or(before.as_ref().map(|b| b.time_share))
                .unwrap_or(1.0),
            remaining: if status == Status::Done {
                Some(0.0)
            } else {
                match patch.remaining {
                    Some(remaining) => remaining,
                    None => before.as_ref().and_then(|b| b.remaining),
                }
            },
            mode: patch
                .mode
                .or(before.as_ref().map(|b| b.mode))
                .unwrap_or(Mode::Serial),
            note: patch
                .note
                .clone()
                .or(before.as_ref().map(|b| b.note.clone()))
                .unwrap_or_default(),
            details: patch
                .details
                .clone()
                .or(before.as_ref().map(|b| b.details.clone()))
                .unwrap_or_default(),
            priority: before.as_ref().and_then(|b| b.priority.clone()),
            // `taskSchema.parse` re-reads the kept history: schema key order, unknown keys dropped.
            history: before
                .as_ref()
                .map(|b| b.history.iter().map(normalise_revision).collect())
                .unwrap_or_default(),
            created_at: before.as_ref().map_or(at, |b| b.created_at),
            updated_at: at,
        };
        if status == Status::Pending && task.done[0] != 0.0 {
            return Err("Pending tasks cannot have completed units".into());
        }
        if status == Status::Done && patch.remaining.is_some_and(|r| r != Some(0.0)) {
            return Err("Done tasks have no remaining work".into());
        }
        tasks.insert(task.id.clone(), task);
    }
    if tasks.len() > limit {
        return Err(format!("At most {limit} tasks per tree"));
    }
    let parent_of = |tasks: &IndexMap<String, Task>, id: &str| -> Result<Option<String>, String> {
        tasks
            .get(id)
            .map(|task| task.parent.clone())
            .ok_or_else(|| format!("Unknown parent {id}"))
    };
    for task in tasks.values() {
        let mut ancestors = HashSet::from([task.id.clone()]);
        let mut parent = task.parent.clone();
        while let Some(id) = parent {
            if ancestors.contains(&id) {
                return Err("Task tree contains a cycle".into());
            }
            ancestors.insert(id.clone());
            parent = parent_of(&tasks, &id)?;
        }
    }
    for patch in patches {
        if patch.status != Some(Status::Retired) || patch.subtree != Some(true) {
            continue;
        }
        let ids: Vec<String> = tasks.keys().cloned().collect();
        for id in ids {
            let mut parent = tasks[&id].parent.clone();
            while let Some(p) = parent {
                if p == patch.id {
                    let task = tasks.get_mut(&id).expect("listed task");
                    task.status = Status::Retired;
                    task.updated_at = at;
                    break;
                }
                parent = parent_of(&tasks, &p)?;
            }
        }
    }
    let ids: Vec<String> = tasks.keys().cloned().collect();
    for id in ids {
        let task = &tasks[&id];
        if task.status == Status::Retired {
            continue;
        }
        if let Some(parent) = &task.parent {
            if tasks.get(parent).map(|p| p.status) == Some(Status::Retired) {
                return Err("Retire the subtree or move its children".into());
            }
        }
        let has_children = tasks
            .values()
            .any(|child| child.parent.as_deref() == Some(&id) && child.status != Status::Retired);
        if !has_children {
            continue;
        }
        let patch = patches.iter().find(|item| item.id == id);
        if patch.is_some_and(|p| p.done.is_some() || p.remaining.is_some() || p.status.is_some()) {
            return Err(format!(
                "Group {id} derives progress and status from children. Keep the group; retry with state changes only on its leaves."
            ));
        }
        let task = tasks.get_mut(&id).expect("listed task");
        task.done = [0.0, 1.0];
        task.remaining = None;
    }
    let result: Vec<Task> = tasks.into_values().collect();
    let measures = measure_all(&result, false);
    Ok(result
        .into_iter()
        .map(|mut task| {
            if let Some(measure) = measures.get(&Some(task.id.clone())) {
                task.status = measure.status;
            }
            task
        })
        .collect())
}

/// One revision snapshot in the order `recordTaskHistory` builds it.
fn snapshot(task: &Task, measure: Option<&Measure>) -> Map<String, Value> {
    let mut out = Map::new();
    out.insert(
        "parent".into(),
        task.parent.clone().map_or(Value::Null, Value::from),
    );
    out.insert("title".into(), task.title.clone().into());
    out.insert("description".into(), task.description.clone().into());
    let status = if task.status == Status::Retired {
        Status::Retired
    } else {
        measure.map_or(task.status, |m| m.status)
    };
    out.insert("status".into(), status.as_str().into());
    out.insert(
        "progress".into(),
        js_number_value(measure.map_or(task.done[0] / task.done[1], |m| m.progress)),
    );
    out.insert(
        "done".into(),
        Value::Array(vec![
            js_number_value(task.done[0]),
            js_number_value(task.done[1]),
        ]),
    );
    out.insert("weight".into(), js_number_value(task.time_share));
    out.insert("note".into(), task.note.clone().into());
    out.insert("details".into(), "".into());
    out.insert(
        "priority".into(),
        task.priority.clone().map_or(Value::Null, Value::from),
    );
    out
}

/// `String.prototype.slice(0, n)` on UTF-16 units. A cut inside a surrogate pair leaves a lone
/// high surrogate in JavaScript; a Rust string cannot hold it, so it reads as U+FFFD here (see
/// [`js_slice_units`] for the exact unit).
pub fn js_slice(text: &str, n: usize) -> String {
    let units: Vec<u16> = text.encode_utf16().take(n).collect();
    String::from_utf16_lossy(&units)
}

/// `slice(0, n)` as the whole characters kept and, when the cut splits a surrogate pair, the lone
/// high surrogate JavaScript keeps at the end.
pub fn js_slice_units(text: &str, n: usize) -> (String, Option<u16>) {
    let units: Vec<u16> = text.encode_utf16().take(n).collect();
    match units.last() {
        Some(&last) if (0xD800..0xDC00).contains(&last) => (
            String::from_utf16_lossy(&units[..units.len() - 1]),
            Some(last),
        ),
        _ => (String::from_utf16_lossy(&units), None),
    }
}

/// `recordTaskHistory`: append a revision to every task whose semantic state changed.
pub fn record_task_history(previous: &[Task], tasks: &[Task], at: f64) -> Vec<Task> {
    let before: HashMap<&str, &Task> = previous.iter().map(|t| (t.id.as_str(), t)).collect();
    let old_measures = measure_all(previous, false);
    let measures = measure_all(tasks, false);
    tasks
        .iter()
        .map(|task| {
            let old = before.get(task.id.as_str()).copied();
            let current = snapshot(task, measures.get(&Some(task.id.clone())));
            let prior = old.map(|old| snapshot(old, old_measures.get(&Some(old.id.clone()))));
            let history = old.map_or(&task.history, |old| &old.history).clone();
            let details_changed = task.details != old.map_or("", |old| old.details.as_str());
            let same = prior.as_ref().is_some_and(|prior| {
                stringify(&Value::Object(current.clone()))
                    == stringify(&Value::Object(prior.clone()))
            });
            let mut out = task.clone();
            out.history = if !details_changed && same {
                history
            } else {
                let mut revision = current;
                revision.insert(
                    "details".into(),
                    if details_changed {
                        js_slice(&task.details, 400)
                    } else {
                        String::new()
                    }
                    .into(),
                );
                revision.insert("at".into(), js_number_value(at));
                revision.insert(
                    "previousProgress".into(),
                    prior
                        .as_ref()
                        .map_or(Value::Null, |p| p["progress"].clone()),
                );
                let mut history = history;
                history.push(Value::Object(revision));
                history
            };
            out
        })
        .collect()
}

/// `prioritiesOf`: the effective priority of each task (an explicit priority overrides its
/// parent's).
pub fn priorities_of(tasks: &[Task]) -> HashMap<String, Option<String>> {
    let by_id: HashMap<&str, &Task> = tasks.iter().map(|t| (t.id.as_str(), t)).collect();
    let mut result: HashMap<String, Option<String>> = HashMap::new();
    fn visit(
        task: &Task,
        by_id: &HashMap<&str, &Task>,
        result: &mut HashMap<String, Option<String>>,
    ) -> Option<String> {
        if let Some(found) = result.get(&task.id) {
            return found.clone();
        }
        let parent = task.parent.as_deref().and_then(|p| by_id.get(p).copied());
        let priority = task
            .priority
            .clone()
            .or_else(|| parent.and_then(|parent| visit(parent, by_id, result)));
        result.insert(task.id.clone(), priority.clone());
        priority
    }
    for task in tasks {
        visit(task, &by_id, &mut result);
    }
    result
}

/// One eligible prioritized leaf.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct PrioritizedTask {
    pub tree: String,
    pub task: String,
    pub title: String,
    pub priority: String,
    pub status: Status,
}

/// `prioritizedTasks(trees, limit = 12)`.
pub fn prioritized_tasks<'a>(
    trees: impl IntoIterator<Item = (&'a str, &'a [Task])>,
    limit: usize,
) -> Vec<PrioritizedTask> {
    let mut out: Vec<PrioritizedTask> = Vec::new();
    for (tree, tasks) in trees {
        let priorities = priorities_of(tasks);
        let parents: HashSet<Option<&str>> = tasks
            .iter()
            .filter(|t| t.status != Status::Retired)
            .map(|t| t.parent.as_deref())
            .collect();
        for task in tasks {
            if parents.contains(&Some(task.id.as_str()))
                || !matches!(task.status, Status::Active | Status::Pending)
            {
                continue;
            }
            if let Some(Some(priority)) = priorities.get(&task.id) {
                out.push(PrioritizedTask {
                    tree: tree.to_owned(),
                    task: task.id.clone(),
                    title: task.title.clone(),
                    priority: priority.clone(),
                    status: task.status,
                });
            }
        }
    }
    out.sort_by(|a, b| a.priority.cmp(&b.priority));
    out.truncate(limit);
    out
}

fn js_max_all(values: impl Iterator<Item = f64>) -> f64 {
    values.fold(f64::NEG_INFINITY, |a, b| {
        if a.is_nan() || b.is_nan() {
            f64::NAN
        } else {
            a.max(b)
        }
    })
}

/// `measureAll`: measure every leaf and group once, including the virtual root at `None`.
pub fn measure_all(tasks: &[Task], with_parts: bool) -> HashMap<Option<String>, Measure> {
    let mut children: HashMap<Option<String>, Vec<&Task>> = HashMap::new();
    for task in tasks {
        if task.status == Status::Retired {
            continue;
        }
        children.entry(task.parent.clone()).or_default().push(task);
    }
    let mut result = HashMap::new();
    visit(None, Mode::Serial, &children, with_parts, &mut result);
    result
}

fn visit(
    id: Option<String>,
    mode: Mode,
    children: &HashMap<Option<String>, Vec<&Task>>,
    with_parts: bool,
    result: &mut HashMap<Option<String>, Measure>,
) -> Option<Measure> {
    let rows = children.get(&id)?;
    let mut values: Vec<(&Task, Measure)> = Vec::new();
    for task in rows {
        let mut value = visit(
            Some(task.id.clone()),
            task.mode,
            children,
            with_parts,
            result,
        )
        .unwrap_or_else(|| Measure {
            progress: if task.status == Status::Done {
                1.0
            } else {
                task.done[0] / task.done[1]
            },
            remaining: if task.status == Status::Done {
                Some(0.0)
            } else {
                task.remaining
            },
            status: task.status,
            parts: None,
        });
        if with_parts && value.parts.is_none() {
            let mut parts: ProgressParts = Default::default();
            parts[0].fraction = value.progress;
            parts[remainder_state(value.status)].fraction = 1.0 - value.progress;
            let index = if value.status == Status::Done {
                0
            } else {
                remainder_state(value.status)
            };
            parts[index].leaves = 1;
            parts[index].titles = vec![task.title.clone()];
            value.parts = Some(parts);
        }
        result.insert(Some(task.id.clone()), value.clone());
        values.push((task, value));
    }
    let largest = js_max_all(rows.iter().map(|t| t.time_share));
    let total = values
        .iter()
        .fold(0.0, |sum, (task, _)| sum + task.time_share / largest);
    let states: Vec<Status> = values.iter().map(|(_, v)| v.status).collect();
    let status = if states.iter().all(|s| *s == Status::Done) {
        Status::Done
    } else if states.contains(&Status::Active) {
        Status::Active
    } else if states.contains(&Status::Blocked) {
        Status::Blocked
    } else if states.contains(&Status::Paused) {
        Status::Paused
    } else {
        Status::Pending
    };
    let durations: Vec<f64> = values
        .iter()
        .map(|(_, v)| v.remaining.unwrap_or(0.0))
        .collect();
    let weighted = values.iter().fold(0.0, |sum, (task, item)| {
        sum + (task.time_share / largest) * item.progress
    }) / total;
    let mut value = Measure {
        progress: if status == Status::Done {
            1.0
        } else {
            crate::scalar_ops::min(&[0.9999, weighted])
        },
        remaining: if values.iter().any(|(_, v)| v.remaining.is_none()) {
            None
        } else if mode == Mode::Parallel {
            Some(js_max_all(durations.iter().copied()))
        } else {
            Some(durations.iter().fold(0.0, |sum, d| sum + d))
        },
        status,
        parts: None,
    };
    if with_parts {
        let mut parts: ProgressParts = Default::default();
        for (task, item) in &values {
            let child = item.parts.as_ref().expect("child measured with parts");
            for state in 0..4 {
                parts[state].fraction +=
                    (task.time_share / largest / total) * child[state].fraction;
                parts[state].leaves += child[state].leaves;
                let room = 6usize.saturating_sub(parts[state].titles.len());
                let take: Vec<String> = child[state].titles.iter().take(room).cloned().collect();
                parts[state].titles.extend(take);
            }
        }
        parts[0].fraction = value.progress;
        let rest = parts[1].fraction + parts[2].fraction + parts[3].fraction;
        for part in parts.iter_mut().skip(1) {
            part.fraction = if rest == 0.0 {
                0.0
            } else {
                (part.fraction / rest) * (1.0 - value.progress)
            };
        }
        if rest == 0.0 {
            parts[remainder_state(status)].fraction = 1.0 - value.progress;
        }
        value.parts = Some(parts);
    }
    result.insert(id, value.clone());
    Some(value)
}

/// One saved history entry as `taskRevisionSchema` returns it; an entry it would reject is kept
/// as is (the saved tree was validated when it was read).
fn normalise_revision(entry: &Value) -> Value {
    let mut check = super::zod::Check::new();
    match super::records::parse_revision(&mut check, Some(entry)) {
        Some(value) if check.ok() => value,
        _ => entry.clone(),
    }
}
