//! Shared Team task DAG commands and runtime-enriched views
//! (packages/team/agent-team/src/task-board.ts).
use super::error::{TeamError, TeamFailure};
use super::host::{state_of, TeamTree};
use super::journal::{append_and_flush, checked_state, Journal};
use super::projection::{TeamProjectionDefinition, TeamProjectionState};
use super::task_graph::{assert_task_graph_candidate, Violation};
use super::task_view::{project_task_view, task_ready};
use super::types::{CreateTaskRequest, TaskAction, TaskSnapshot, TaskStatus, TaskView, UpdateTaskRequest};
use super::validation::{required_text, write_scope};
use crate::plugin_host::registries::projections::ProjectionHandle;
use crate::plugin_host::registries::Signal;
use crate::plugin_host::BoxFuture;
use crate::plugins::agentflow::js_number;
use crate::plugins::subagent::error::Failure;
use crate::plugins::subagent::interim_host::{same_agent, AgentRc};
use std::sync::Arc;

const SUBJECT_MAX: usize = 200;
const DESCRIPTION_MAX: usize = 16_384;

fn err<T>(message: impl Into<String>, code: &'static str) -> Result<T, TeamFailure> {
    Err(TeamError::new(message, code).into())
}

/// `signal?.throwIfAborted()`.
fn throw_if_aborted(signal: Option<&Signal>) -> Result<(), TeamFailure> {
    if signal.is_some_and(|signal| *signal.borrow()) {
        return Err(Failure::Aborted.into());
    }
    Ok(())
}

/// Owns Team task limits, authorization, transitions and derived views.
pub struct TaskBoard {
    pub(crate) tree: Arc<dyn TeamTree>,
    pub(crate) journal: Journal,
    pub(crate) max_tasks: u64,
    pub(crate) projection: Option<ProjectionHandle<TeamProjectionDefinition>>,
}

impl TaskBoard {
    /// `journal.state(root)`: the projected state; `TEAM_STATE_CORRUPT` once
    /// the projection failed.
    pub fn journal_state(&self, root: &AgentRc) -> Result<TeamProjectionState, TeamError> {
        checked_state(state_of(self.projection.as_ref(), root))
    }

    /// The board of an enabled Team.
    fn state(&self, root: &AgentRc) -> Result<TeamProjectionState, TeamFailure> {
        let state = self.journal_state(root)?;
        if state.enabled != Some(true) {
            return err("enable Agent Teams for this Session before using the task board", "TEAM_DISABLED");
        }
        Ok(state)
    }

    /// Create one unowned pending task in the Team Lead log. The operation
    /// takes its place in the Lead's queue when called.
    pub fn create(
        self: &Arc<Self>,
        caller: AgentRc,
        root: AgentRc,
        request: CreateTaskRequest,
        signal: Option<Signal>,
    ) -> BoxFuture<'static, Result<TaskView, TeamFailure>> {
        let mut ticket = self.journal.enqueue(&root.id());
        let board = self.clone();
        Box::pin(async move {
            ticket.turn().await;
            let result = board.create_now(&caller, &root, request, signal.as_ref()).await;
            drop(ticket);
            result
        })
    }

    async fn create_now(
        &self,
        caller: &AgentRc,
        root: &AgentRc,
        request: CreateTaskRequest,
        signal: Option<&Signal>,
    ) -> Result<TaskView, TeamFailure> {
        throw_if_aborted(signal)?;
        let state = self.state(root)?;
        let active = state.tasks.iter().filter(|task| task.status != TaskStatus::Deleted).count() as u64;
        if active >= self.max_tasks {
            return err(format!("Team task limit {} reached", self.max_tasks), "TEAM_TASK_LIMIT");
        }
        let id = format!("task-{}", state.next_task_number);
        if state.tasks.iter().any(|task| task.id == id) {
            return err("Team task id space exhausted", "TEAM_TASK_LIMIT");
        }
        let task = TaskSnapshot {
            id,
            revision: 1,
            subject: required_text(&request.subject, "subject", SUBJECT_MAX)?,
            description: required_text(&request.description, "description", DESCRIPTION_MAX)?,
            status: TaskStatus::Pending,
            owner_id: None,
            owner_name: None,
            blocked_by: dependencies(request.blocked_by.as_deref().unwrap_or_default(), &state, None)?,
            write_scopes: write_scopes(request.write_scopes.as_deref().unwrap_or_default())?,
        };
        assert_task_graph(&state, &task)?;
        // The transaction queue may outlive its caller.
        self.tree.root_of(caller)?;
        append_and_flush(root, &task, false).await?;
        Ok(project_task_view(&state.tasks, &task))
    }

    /// Return one task, including a deleted tombstone.
    pub fn get(&self, root: &AgentRc, id: &str) -> Result<TaskView, TeamFailure> {
        let state = self.state(root)?;
        let Some(task) = state.tasks.iter().find(|candidate| candidate.id == id) else {
            return err(format!("team task \"{id}\" not found"), "TEAM_TASK_NOT_FOUND");
        };
        Ok(project_task_view(&state.tasks, task))
    }

    /// List current non-deleted tasks in creation order.
    pub fn list(&self, root: &AgentRc) -> Result<Vec<TaskView>, TeamFailure> {
        let state = self.state(root)?;
        Ok(state
            .tasks
            .iter()
            .filter(|task| task.status != TaskStatus::Deleted)
            .map(|task| project_task_view(&state.tasks, task))
            .collect())
    }

    /// Compare-and-set one authorized task transition, queued when called.
    pub fn update(
        self: &Arc<Self>,
        caller: AgentRc,
        root: AgentRc,
        request: UpdateTaskRequest,
        signal: Option<Signal>,
    ) -> BoxFuture<'static, Result<TaskView, TeamFailure>> {
        let mut ticket = self.journal.enqueue(&root.id());
        let board = self.clone();
        Box::pin(async move {
            ticket.turn().await;
            let result = board.update_now(&caller, &root, request, signal.as_ref()).await;
            drop(ticket);
            result
        })
    }

    async fn update_now(
        &self,
        caller: &AgentRc,
        root: &AgentRc,
        request: UpdateTaskRequest,
        signal: Option<&Signal>,
    ) -> Result<TaskView, TeamFailure> {
        throw_if_aborted(signal)?;
        let state = self.state(root)?;
        let Some(current) = state.tasks.iter().find(|task| task.id == request.task_id).cloned() else {
            return err(format!("team task \"{}\" not found", request.task_id), "TEAM_TASK_NOT_FOUND");
        };
        if current.revision as f64 != request.expected_revision {
            return err(
                format!(
                    "stale team task \"{}\" revision {}; current revision is {}",
                    current.id,
                    js_number(request.expected_revision),
                    current.revision
                ),
                "TEAM_TASK_STALE_REVISION",
            );
        }
        if current.status == TaskStatus::Deleted {
            return err(format!("team task \"{}\" is deleted", current.id), "TEAM_TASK_DELETED");
        }
        let lead = same_agent(caller, root);
        let owner = current.owner_id.as_deref() == Some(caller.id().as_str());
        let authorize_owner = || -> Result<(), TeamFailure> {
            if !lead && !owner {
                return err("task mutation requires its owner or Team Lead", "TEAM_TASK_UNAUTHORIZED");
            }
            Ok(())
        };
        // Whether the next value's owner keys follow its other keys.
        let mut owner_last = false;
        let next = match request.action {
            TaskAction::Claim => {
                if current.owner_id.as_ref().is_some_and(|id| *id != caller.id()) {
                    return err(format!("team task \"{}\" is owned by another member", current.id), "TEAM_TASK_ALREADY_CLAIMED");
                }
                if current.status != TaskStatus::Pending {
                    return err(
                        format!("team task \"{}\" is {}; claim requires pending", current.id, current.status.as_str()),
                        "TEAM_TASK_BLOCKED",
                    );
                }
                if !task_ready(&state.tasks, &current) {
                    return err(
                        format!("team task \"{}\" has unfinished dependencies; complete them before claiming", current.id),
                        "TEAM_TASK_BLOCKED",
                    );
                }
                let name = self.tree.self_name(caller)?;
                owner_last = true;
                TaskSnapshot {
                    status: TaskStatus::InProgress,
                    owner_name: (name != caller.id()).then_some(name),
                    owner_id: Some(caller.id()),
                    ..current.without_owner()
                }
            }
            TaskAction::Release => {
                authorize_owner()?;
                if current.status != TaskStatus::InProgress {
                    return err("only an in-progress task can be released", "TEAM_TASK_INVALID_TRANSITION");
                }
                TaskSnapshot { status: TaskStatus::Pending, ..current.without_owner() }
            }
            TaskAction::Edit => {
                authorize_owner()?;
                if request.subject.is_none() && request.description.is_none() && request.write_scopes.is_none() {
                    return err("task edit requires subject, description, or write_scopes", "TEAM_INVALID_ARGUMENT");
                }
                let mut next = current.clone();
                if let Some(subject) = &request.subject {
                    next.subject = required_text(subject, "subject", SUBJECT_MAX)?;
                }
                if let Some(description) = &request.description {
                    next.description = required_text(description, "description", DESCRIPTION_MAX)?;
                }
                if let Some(scopes) = &request.write_scopes {
                    next.write_scopes = write_scopes(scopes)?;
                }
                next
            }
            TaskAction::SetDependencies => {
                authorize_owner()?;
                let Some(blocked_by) = &request.blocked_by else {
                    return err("set_dependencies requires blocked_by", "TEAM_INVALID_ARGUMENT");
                };
                TaskSnapshot { blocked_by: dependencies(blocked_by, &state, Some(&current.id))?, ..current.clone() }
            }
            TaskAction::Complete => {
                authorize_owner()?;
                if current.status != TaskStatus::InProgress {
                    return err("only an in-progress task can complete", "TEAM_TASK_INVALID_TRANSITION");
                }
                TaskSnapshot { status: TaskStatus::Completed, ..current.clone() }
            }
            TaskAction::Reopen => {
                authorize_owner()?;
                if current.status != TaskStatus::Completed {
                    return err("only a completed task can reopen", "TEAM_TASK_INVALID_TRANSITION");
                }
                TaskSnapshot { status: TaskStatus::Pending, ..current.without_owner() }
            }
            TaskAction::Reassign => {
                if !lead {
                    return err("only the Team Lead can reassign tasks", "TEAM_LEAD_REQUIRED");
                }
                if !matches!(current.status, TaskStatus::Pending | TaskStatus::InProgress) {
                    return err("only a pending or in-progress task can be reassigned", "TEAM_TASK_INVALID_TRANSITION");
                }
                match &request.owner {
                    None => TaskSnapshot { status: TaskStatus::Pending, ..current.without_owner() },
                    Some(target) => {
                        if !task_ready(&state.tasks, &current) {
                            return err(format!("team task \"{}\" is blocked", current.id), "TEAM_TASK_BLOCKED");
                        }
                        let (owner_id, owner_name) = self.resolve_assignee(root, target, signal).await?;
                        owner_last = true;
                        TaskSnapshot {
                            status: TaskStatus::InProgress,
                            owner_id: Some(owner_id),
                            owner_name,
                            ..current.without_owner()
                        }
                    }
                }
            }
            TaskAction::Delete => {
                authorize_owner()?;
                let dependent = state.tasks.iter().find(|task| {
                    task.status != TaskStatus::Deleted && task.id != current.id && task.blocked_by.contains(&current.id)
                });
                if let Some(dependent) = dependent {
                    return err(
                        format!("team task \"{}\" still blocks \"{}\"", current.id, dependent.id),
                        "TEAM_TASK_HAS_DEPENDENTS",
                    );
                }
                TaskSnapshot { status: TaskStatus::Deleted, ..current.clone() }
            }
        };
        let task = TaskSnapshot { revision: current.revision + 1, ..next };
        assert_task_graph(&state, &task)?;
        throw_if_aborted(signal)?;
        // Queueing and assignee discovery may outlive the caller.
        self.tree.root_of(caller)?;
        append_and_flush(root, &task, owner_last).await?;
        Ok(project_task_view(&state.tasks, &task))
    }

    /// `resolveAssignee(root, target, signal)`: the root itself, or a
    /// continuable descendant found through durable discovery.
    async fn resolve_assignee(
        &self,
        root: &AgentRc,
        target: &str,
        signal: Option<&Signal>,
    ) -> Result<(String, Option<String>), TeamFailure> {
        if target == root.id() {
            return Ok((target.to_owned(), Some(self.tree.self_name(root)?)));
        }
        let descendants = self.tree.list_descendants(&root.id(), signal.cloned()).await?;
        let member = descendants
            .iter()
            .find(|entry| entry["kind"] != "diagnostic" && entry["mode"] == "continuable" && entry["id"] == target);
        if let Some(member) = member {
            return Ok((target.to_owned(), member.get("path").and_then(|path| path.as_str()).map(str::to_owned)));
        }
        err(
            format!("agent \"{target}\" is not a continuable descendant of this task board's root"),
            "TEAM_MEMBER_NOT_FOUND",
        )
    }
}

/// Validate and de-duplicate dependency ids against the current graph.
fn dependencies(values: &[String], state: &TeamProjectionState, own: Option<&String>) -> Result<Vec<String>, TeamFailure> {
    let mut result: Vec<String> = Vec::new();
    for id in values {
        if Some(id) == own {
            return err("a team task cannot block itself", "TEAM_TASK_DEPENDENCY_CYCLE");
        }
        if result.contains(id) {
            return err(format!("duplicate blocker \"{id}\""), "TEAM_INVALID_ARGUMENT");
        }
        if state.tasks.iter().find(|candidate| candidate.id == *id).is_none_or(|task| task.status == TaskStatus::Deleted) {
            return err(format!("blocker task \"{id}\" not found"), "TEAM_TASK_NOT_FOUND");
        }
        result.push(id.clone());
    }
    Ok(result)
}

/// Normalize and de-duplicate write scopes, first occurrence first.
fn write_scopes(values: &[String]) -> Result<Vec<String>, TeamFailure> {
    let mut result: Vec<String> = Vec::new();
    for value in values {
        let scope = write_scope(value)?;
        if !result.contains(&scope) {
            result.push(scope);
        }
    }
    Ok(result)
}

/// Map shared task-graph validation onto stable command codes.
fn assert_task_graph(state: &TeamProjectionState, candidate: &TaskSnapshot) -> Result<(), TeamFailure> {
    assert_task_graph_candidate(&state.tasks, candidate).map_err(|error| {
        let code = match error.violation {
            Violation::Missing => "TEAM_TASK_NOT_FOUND",
            Violation::Duplicate => "TEAM_INVALID_ARGUMENT",
            Violation::Cycle => "TEAM_TASK_DEPENDENCY_CYCLE",
        };
        TeamError::new(error.message, code).into()
    })
}
