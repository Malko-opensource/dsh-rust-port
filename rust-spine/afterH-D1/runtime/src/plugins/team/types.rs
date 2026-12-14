//! Public Agent Teams values (packages/team/agent-team/src/types.ts): durable
//! task snapshots, runtime-enriched task views and service requests.
use serde_json::{Map, Value};

/// `TeamTaskStatus`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskStatus {
    Pending,
    InProgress,
    Completed,
    Deleted,
}

impl TaskStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            TaskStatus::Pending => "pending",
            TaskStatus::InProgress => "in_progress",
            TaskStatus::Completed => "completed",
            TaskStatus::Deleted => "deleted",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "pending" => TaskStatus::Pending,
            "in_progress" => TaskStatus::InProgress,
            "completed" => TaskStatus::Completed,
            "deleted" => TaskStatus::Deleted,
            _ => return None,
        })
    }
}

/// `TeamTaskSnapshot`: one whole durable task value; every mutation
/// increments `revision`.
#[derive(Clone, Debug, PartialEq)]
pub struct TaskSnapshot {
    pub id: String,
    pub revision: u64,
    pub subject: String,
    pub description: String,
    pub status: TaskStatus,
    pub owner_id: Option<String>,
    /// Immutable agent path captured at assignment; absent on unnamed historical owners.
    pub owner_name: Option<String>,
    pub blocked_by: Vec<String>,
    pub write_scopes: Vec<String>,
}

fn strings(values: &[String]) -> Value {
    Value::Array(values.iter().cloned().map(Value::String).collect())
}

impl TaskSnapshot {
    /// The persisted object. `owner_last` reproduces the original's key order
    /// for a value built as `{ ...withoutOwner(current), status, ownerId,
    /// ownerName }` (claim, reassignment to an owner); otherwise the order is
    /// the schema's (the projection's parsed value spread by the other
    /// transitions).
    pub fn to_json(&self, owner_last: bool) -> Value {
        let mut map = Map::new();
        map.insert("id".into(), self.id.clone().into());
        map.insert("revision".into(), self.revision.into());
        map.insert("subject".into(), self.subject.clone().into());
        map.insert("description".into(), self.description.clone().into());
        map.insert("status".into(), self.status.as_str().into());
        let owner = |map: &mut Map<String, Value>| {
            if let Some(owner) = &self.owner_id {
                map.insert("ownerId".into(), owner.clone().into());
            }
            if let Some(name) = &self.owner_name {
                map.insert("ownerName".into(), name.clone().into());
            }
        };
        if !owner_last {
            owner(&mut map);
        }
        map.insert("blockedBy".into(), strings(&self.blocked_by));
        map.insert("writeScopes".into(), strings(&self.write_scopes));
        if owner_last {
            owner(&mut map);
        }
        Value::Object(map)
    }

    /// `withoutOwner(task)`.
    pub fn without_owner(&self) -> TaskSnapshot {
        TaskSnapshot { owner_id: None, owner_name: None, ..self.clone() }
    }
}

/// `TeamTaskView`: the latest task value with its derived readiness and
/// advisory write-scope warnings.
#[derive(Clone, Debug, PartialEq)]
pub struct TaskView {
    pub id: String,
    pub revision: u64,
    pub subject: String,
    pub description: String,
    pub status: TaskStatus,
    pub blocked_by: Vec<String>,
    pub write_scopes: Vec<String>,
    pub owner_id: Option<String>,
    pub owner_name: Option<String>,
    pub ready: bool,
    pub write_scope_warnings: Vec<String>,
}

impl TaskView {
    fn head(&self) -> Map<String, Value> {
        let mut map = Map::new();
        map.insert("id".into(), self.id.clone().into());
        map.insert("revision".into(), self.revision.into());
        map.insert("subject".into(), self.subject.clone().into());
        map.insert("description".into(), self.description.clone().into());
        map.insert("status".into(), self.status.as_str().into());
        map.insert("blockedBy".into(), strings(&self.blocked_by));
        map.insert("writeScopes".into(), strings(&self.write_scopes));
        map
    }

    /// The service and wire value (`TeamTaskView`).
    pub fn to_json(&self) -> Value {
        let mut map = self.head();
        if let Some(owner) = &self.owner_id {
            map.insert("ownerId".into(), owner.clone().into());
        }
        if let Some(name) = &self.owner_name {
            map.insert("ownerName".into(), name.clone().into());
        }
        map.insert("ready".into(), self.ready.into());
        map.insert("writeScopeWarnings".into(), strings(&self.write_scope_warnings));
        Value::Object(map)
    }

    /// `withOwnerName(view)` (tool-agent-team): the owner's Session id
    /// replaced by its saved agent name, else the id itself.
    pub fn to_named_json(&self) -> Value {
        let mut map = self.head();
        map.insert("ready".into(), self.ready.into());
        map.insert("writeScopeWarnings".into(), strings(&self.write_scope_warnings));
        if let Some(owner) = &self.owner_id {
            map.insert("owner".into(), self.owner_name.clone().unwrap_or_else(|| owner.clone()).into());
        }
        Value::Object(map)
    }
}

/// `CreateTeamTaskRequest`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreateTaskRequest {
    pub subject: String,
    pub description: String,
    pub blocked_by: Option<Vec<String>>,
    pub write_scopes: Option<Vec<String>>,
}

/// `TeamTaskAction`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskAction {
    Claim,
    Release,
    Edit,
    SetDependencies,
    Complete,
    Reopen,
    Reassign,
    Delete,
}

impl TaskAction {
    pub fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "claim" => TaskAction::Claim,
            "release" => TaskAction::Release,
            "edit" => TaskAction::Edit,
            "set_dependencies" => TaskAction::SetDependencies,
            "complete" => TaskAction::Complete,
            "reopen" => TaskAction::Reopen,
            "reassign" => TaskAction::Reassign,
            "delete" => TaskAction::Delete,
            _ => return None,
        })
    }
}

/// `UpdateTeamTaskRequest`. `expected_revision` is the caller's number as
/// given (compared numerically, as `!==` does).
#[derive(Clone, Debug, PartialEq)]
pub struct UpdateTaskRequest {
    pub task_id: String,
    pub expected_revision: f64,
    pub action: TaskAction,
    pub subject: Option<String>,
    pub description: Option<String>,
    pub blocked_by: Option<Vec<String>>,
    pub write_scopes: Option<Vec<String>>,
    pub owner: Option<String>,
}

impl UpdateTaskRequest {
    pub fn new(task_id: impl Into<String>, expected_revision: u64, action: TaskAction) -> Self {
        Self {
            task_id: task_id.into(),
            expected_revision: expected_revision as f64,
            action,
            subject: None,
            description: None,
            blocked_by: None,
            write_scopes: None,
            owner: None,
        }
    }
}
