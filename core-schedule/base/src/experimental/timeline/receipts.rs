//! Port of `src/receipts.ts`: the bounded progress card one task batch leaves.

use std::collections::{HashMap, HashSet};

use super::json::stringify;
use super::records::{to_value, ReceiptTask, Status, Task, TaskPatch, TaskReceipt, Tree};
use super::tasks::measure_all;

const FIELDS: [&str; 10] = [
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
];

/// `taskReceipt(tree, tasks, patches, at)`: the changes for a progress card, `None` for a no-op.
pub fn task_receipt(
    tree: &Tree,
    tasks: &[Task],
    patches: &[TaskPatch],
    at: f64,
) -> Option<TaskReceipt> {
    let before: HashMap<&str, &Task> = tree.tasks.iter().map(|t| (t.id.as_str(), t)).collect();
    let edited: HashSet<&str> = patches.iter().map(|p| p.id.as_str()).collect();
    let changes: Vec<&Task> = tasks
        .iter()
        .filter(|task| {
            let previous = before.get(task.id.as_str()).copied();
            if !edited.contains(task.id.as_str())
                && !(task.status == Status::Retired
                    && previous.map(|p| p.status) != Some(Status::Retired))
            {
                return false;
            }
            let Some(previous) = previous else {
                return true;
            };
            let now = to_value(*task);
            let then = to_value(previous);
            FIELDS
                .iter()
                .any(|field| stringify(&now[*field]) != stringify(&then[*field]))
        })
        .collect();
    let first = changes.first()?;
    let old_measures = measure_all(&tree.tasks, false);
    let measures = measure_all(tasks, false);
    let parent = first.parent.clone();
    let branch = match &parent {
        Some(parent) if changes.iter().all(|t| t.parent.as_deref() == Some(parent)) => tasks
            .iter()
            .find(|t| &t.id == parent)
            .map(|t| t.title.clone()),
        _ => None,
    };
    Some(TaskReceipt {
        version: 1,
        tree: tree.id.clone(),
        title: tree.title.clone(),
        branch,
        at,
        previous_at: tree.last_task_update,
        before: old_measures.get(&None).map_or(0.0, |m| m.progress),
        after: measures.get(&None).map_or(0.0, |m| m.progress),
        total: changes.len() as f64,
        tasks: changes
            .iter()
            .take(6)
            .map(|task| ReceiptTask {
                id: task.id.clone(),
                title: task.title.clone(),
                note: if task.note.is_empty() {
                    task.description.clone()
                } else {
                    task.note.clone()
                },
                status: if task.status == Status::Retired {
                    Status::Retired
                } else {
                    measures
                        .get(&Some(task.id.clone()))
                        .map_or(task.status, |m| m.status)
                },
                before: old_measures
                    .get(&Some(task.id.clone()))
                    .map_or(0.0, |m| m.progress),
                after: measures
                    .get(&Some(task.id.clone()))
                    .map_or(task.done[0] / task.done[1], |m| m.progress),
            })
            .collect(),
    })
}
