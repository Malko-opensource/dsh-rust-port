//! Pure task-view derivation shared by the task board and the client
//! projection (packages/team/agent-team/src/task-view.ts).
use super::types::{TaskSnapshot, TaskStatus, TaskView};

/// `scopesOverlap(left, right)`: either prefix contains the other on path
/// components.
fn scopes_overlap(left: &str, right: &str) -> bool {
    left == right
        || left.strip_prefix(right).is_some_and(|rest| rest.starts_with('/'))
        || right.strip_prefix(left).is_some_and(|rest| rest.starts_with('/'))
}

/// `taskReady(state, task)`: every current blocker completed.
pub fn task_ready(tasks: &[TaskSnapshot], task: &TaskSnapshot) -> bool {
    task.blocked_by.iter().all(|id| {
        tasks
            .iter()
            .find(|candidate| candidate.id == *id)
            .is_some_and(|blocker| blocker.status == TaskStatus::Completed)
    })
}

/// `projectTaskView(state, task)`. Only pending and in-progress tasks warn
/// about other in-progress tasks; a committing caller may pass its
/// pre-append tasks because `task` supplies the new value.
pub fn project_task_view(tasks: &[TaskSnapshot], task: &TaskSnapshot) -> TaskView {
    let mut warnings: Vec<String> = Vec::new();
    if matches!(task.status, TaskStatus::Pending | TaskStatus::InProgress) {
        for other in tasks {
            if other.id == task.id || other.status != TaskStatus::InProgress {
                continue;
            }
            let overlaps = task
                .write_scopes
                .iter()
                .any(|left| other.write_scopes.iter().any(|right| scopes_overlap(left, right)));
            let warning = format!("write scopes overlap with {}", other.id);
            if overlaps && !warnings.contains(&warning) {
                warnings.push(warning);
            }
        }
    }
    TaskView {
        id: task.id.clone(),
        revision: task.revision,
        subject: task.subject.clone(),
        description: task.description.clone(),
        status: task.status,
        blocked_by: task.blocked_by.clone(),
        write_scopes: task.write_scopes.clone(),
        owner_id: task.owner_id.clone(),
        owner_name: task.owner_name.clone(),
        ready: task.status == TaskStatus::Pending && task_ready(tasks, task),
        write_scope_warnings: warnings,
    }
}
