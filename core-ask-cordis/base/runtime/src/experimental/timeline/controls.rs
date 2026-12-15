//! Port of `src/controls.ts`: pause/continue requests and the plan state that answers them.

use std::collections::HashSet;

use super::records::{Annotation, Outcome, Status, Target, Task, Tree};

/// An elapsed wait permits an explicit retry; it never proves success or failure.
pub const CONTROL_WAIT_MS: f64 = 2.0 * 60_000.0;

fn same_control_target(left: &Target, right: &Target) -> bool {
    match (left, right) {
        (Target::Tree { tree: a }, Target::Tree { tree: b }) => a == b,
        (Target::Task { tree: a, task: x }, Target::Task { tree: b, task: y }) => a == b && x == y,
        _ => false,
    }
}

/// `latestControl`: the latest request for the exact tree or task.
pub fn latest_control<'a>(
    annotations: &'a [Annotation],
    target: &Target,
) -> Option<&'a Annotation> {
    annotations
        .iter()
        .rev()
        .find(|item| item.control.is_some() && same_control_target(&item.target, target))
}

/// `controlTargetsOverlap`: whether two requests affect any shared branch.
pub fn control_targets_overlap(left: &Target, right: &Target, trees: &[Tree]) -> bool {
    let (Some(left_tree), Some(right_tree)) = (left.tree(), right.tree()) else {
        return false;
    };
    if left_tree != right_tree {
        return false;
    }
    let (
        Target::Task {
            task: left_task, ..
        },
        Target::Task {
            task: right_task, ..
        },
    ) = (left, right)
    else {
        return true;
    };
    let tree = trees.iter().find(|tree| tree.id == left_tree);
    let contains = |parent: &str, child: &str| {
        let mut seen = HashSet::new();
        let mut id = Some(child.to_owned());
        while let Some(current) = id {
            if seen.contains(&current) {
                break;
            }
            if current == parent {
                return true;
            }
            seen.insert(current.clone());
            id = tree
                .and_then(|tree| tree.tasks.iter().find(|task| task.id == current))
                .and_then(|task| task.parent.clone());
        }
        false
    };
    contains(left_task, right_task) || contains(right_task, left_task)
}

/// `pendingControl`: the newest overlapping request still within its confirmation period.
pub fn pending_control<'a>(
    annotations: &'a [Annotation],
    target: &Target,
    trees: &[Tree],
    now: f64,
) -> Option<&'a Annotation> {
    annotations.iter().rev().find(|item| {
        item.control.as_ref().is_some_and(|c| c.outcome.is_none())
            && now - item.created_at < CONTROL_WAIT_MS
            && control_targets_overlap(&item.target, target, trees)
    })
}

fn scoped_leaves<'a>(tree: &'a Tree, target: &Target) -> Option<Vec<&'a Task>> {
    if let Target::Task { task, .. } = target {
        if !tree
            .tasks
            .iter()
            .any(|t| &t.id == task && t.status != Status::Retired)
        {
            return None;
        }
    }
    let mut ids: HashSet<&str> = HashSet::new();
    if let Target::Task { task, .. } = target {
        ids.insert(task);
    }
    loop {
        let size = ids.len();
        for task in &tree.tasks {
            if let Some(parent) = &task.parent {
                if ids.contains(parent.as_str()) {
                    ids.insert(&task.id);
                }
            }
        }
        if size == ids.len() {
            break;
        }
    }
    let parents: HashSet<Option<&str>> = tree
        .tasks
        .iter()
        .filter(|t| t.status != Status::Retired)
        .map(|t| t.parent.as_deref())
        .collect();
    Some(
        tree.tasks
            .iter()
            .filter(|task| {
                task.status != Status::Retired
                    && !parents.contains(&Some(task.id.as_str()))
                    && (matches!(target, Target::Tree { .. }) || ids.contains(task.id.as_str()))
            })
            .collect(),
    )
}

/// `reconcileControl`: record the observed outcome once the plan reaches the requested state.
pub fn reconcile_control(annotation: &Annotation, trees: &[Tree], at: f64) -> Annotation {
    let Some(control) = &annotation.control else {
        return annotation.clone();
    };
    let Some(tree_id) = annotation.target.tree() else {
        return annotation.clone();
    };
    if control
        .outcome
        .as_ref()
        .is_some_and(|o| o.status != "answered")
    {
        return annotation.clone();
    }
    let leaves = trees
        .iter()
        .find(|tree| tree.id == tree_id)
        .and_then(|tree| scoped_leaves(tree, &annotation.target));
    let status = match &leaves {
        None => Some("unavailable"),
        Some(leaves) if leaves.is_empty() => Some("unavailable"),
        Some(leaves) => {
            let unfinished: Vec<&&Task> =
                leaves.iter().filter(|t| t.status != Status::Done).collect();
            if unfinished.is_empty() {
                Some("completed")
            } else if control.action == "pause" {
                unfinished
                    .iter()
                    .all(|t| matches!(t.status, Status::Paused | Status::Blocked))
                    .then_some("applied")
            } else {
                unfinished
                    .iter()
                    .any(|t| t.status == Status::Active)
                    .then_some("applied")
            }
        }
    };
    let Some(status) = status else {
        return annotation.clone();
    };
    let mut out = annotation.clone();
    let mut control = control.clone();
    control.outcome = Some(Outcome {
        status: status.into(),
        at: crate::scalar_ops::max(&[annotation.created_at, at]),
    });
    out.control = Some(control);
    out
}
