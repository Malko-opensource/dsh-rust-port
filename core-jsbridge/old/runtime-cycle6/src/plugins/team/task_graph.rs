//! Complete dependency validation for current Team task snapshots
//! (packages/team/agent-team/src/task-graph.ts).
use super::types::{TaskSnapshot, TaskStatus};
use std::collections::{HashMap, HashSet};

/// `TeamTaskGraphViolation`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Violation {
    Missing,
    Duplicate,
    Cycle,
}

/// `TeamTaskGraphError`: the concrete invalid relation and its category.
#[derive(Clone, Debug, PartialEq)]
pub struct GraphError {
    pub message: String,
    pub violation: Violation,
}

/// `assertTaskGraphCandidate(current, candidate)`: validate the whole
/// active graph after replacing (or adding) one snapshot.
pub fn assert_task_graph_candidate(current: &[TaskSnapshot], candidate: &TaskSnapshot) -> Result<(), GraphError> {
    // `new Map(current.map(...)).set(candidate.id, candidate)`: insertion
    // order, with a replaced key keeping its position.
    let mut order: Vec<&TaskSnapshot> = Vec::with_capacity(current.len() + 1);
    let mut index: HashMap<&str, usize> = HashMap::new();
    for task in current.iter().chain(std::iter::once(candidate)) {
        match index.get(task.id.as_str()) {
            Some(&at) => order[at] = task,
            None => {
                index.insert(task.id.as_str(), order.len());
                order.push(task);
            }
        }
    }
    let get = |id: &str| index.get(id).map(|&at| order[at]);
    for task in &order {
        if task.status == TaskStatus::Deleted {
            continue;
        }
        let mut seen = HashSet::new();
        for blocker_id in &task.blocked_by {
            if *blocker_id == task.id {
                return Err(GraphError {
                    message: format!("team task \"{}\" cannot block itself", task.id),
                    violation: Violation::Cycle,
                });
            }
            if seen.contains(blocker_id.as_str()) {
                return Err(GraphError {
                    message: format!("team task \"{}\" repeats blocker \"{blocker_id}\"", task.id),
                    violation: Violation::Duplicate,
                });
            }
            if get(blocker_id).is_none_or(|blocker| blocker.status == TaskStatus::Deleted) {
                return Err(GraphError {
                    message: format!("blocker task \"{blocker_id}\" for \"{}\" is missing or deleted", task.id),
                    violation: Violation::Missing,
                });
            }
            seen.insert(blocker_id.as_str());
        }
    }
    let mut visiting = HashSet::new();
    let mut visited = HashSet::new();
    fn visit<'a>(
        id: &'a str,
        get: &dyn Fn(&str) -> Option<&'a TaskSnapshot>,
        visiting: &mut HashSet<&'a str>,
        visited: &mut HashSet<&'a str>,
    ) -> Result<(), GraphError> {
        if visiting.contains(id) {
            return Err(GraphError { message: format!("task dependency cycle includes \"{id}\""), violation: Violation::Cycle });
        }
        if visited.contains(id) {
            return Ok(());
        }
        let Some(task) = get(id) else { return Ok(()) };
        if task.status == TaskStatus::Deleted {
            return Ok(());
        }
        visiting.insert(id);
        for blocker in &task.blocked_by {
            visit(blocker, get, visiting, visited)?;
        }
        visiting.remove(id);
        visited.insert(id);
        Ok(())
    }
    for task in &order {
        visit(task.id.as_str(), &get, &mut visiting, &mut visited)?;
    }
    Ok(())
}
