//! `tool-worktree`: the `enter_worktree` and `exit_worktree` declarations and the choice
//! `enter_worktree` makes (`packages/experimental/tool-worktree/src/index.ts`).

use serde_json::{json, Value};

/// Both tools with the JSON Schemas `defineTool` compiles from their specs
/// (`parameterSchemaSpecToJsonSchema` and `valueSchemaSpecToJsonSchema` of `core/tools/src/schema.ts`): object-rooted
/// parameters, and outputs whose per-property `required: true` flags become a `required` array in property order.
/// Recorded from the original compiler at 841f76d.
pub fn tool_declarations() -> Value {
    json!([
        {
            "name": "enter_worktree",
            "description": "Change this session's working directory to a Git worktree of the checkout it is in. An existing worktree named name is entered as it is. Otherwise a new branch and worktree are created from a local commit, branch, or tag, and uncommitted files stay in the source checkout. exit_worktree returns to the source checkout.",
            "parameters": { "type": "object", "properties": {
                "name": { "type": "string", "description": "Worktree to enter, also the branch name and checkout directory of a new one: a few lowercase words joined by hyphens that describe the task, such as fix-login-retry. Omit to create a worktree with a generated name." },
                "from": { "type": "string", "description": "Local commit, branch, or tag a new worktree starts from. Defaults to HEAD; no fetch is performed. Fails when the worktree already exists." }
            } },
            "output": { "type": "object", "additionalProperties": false, "properties": {
                "path": { "type": "string" }, "branch": { "type": "string" }, "baseCommit": { "type": "string" },
                "repositoryRoot": { "type": "string" }, "created": { "type": "boolean" }
            }, "required": ["path", "repositoryRoot", "created"] }
        },
        {
            "name": "exit_worktree",
            "description": "Change this session's working directory from the worktree it is in back to the checkout it entered that worktree from, and report the worktree left. The worktree and its branch remain.",
            "parameters": { "type": "object", "properties": {} },
            "output": { "type": "object", "additionalProperties": false, "properties": {
                "path": { "type": "string" }, "branch": { "type": "string" }, "baseCommit": { "type": "string" },
                "repositoryRoot": { "type": "string" }
            }, "required": ["path", "repositoryRoot"] }
        }
    ])
}

/// What `enter_worktree` does first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EnterPlan {
    /// Try `worktrees.enter({ name })`; on `WORKTREE_NOT_FOUND` create `{ name }`.
    EnterThenCreate { name: String },
    /// Create with only the declared fields; this tool never fetches.
    Create {
        name: Option<String>,
        from: Option<String>,
    },
}

/// The plan for `enter_worktree({ name, from })`.
pub fn enter_plan(name: Option<&str>, from: Option<&str>) -> EnterPlan {
    match (name, from) {
        (Some(name), None) => EnterPlan::EnterThenCreate {
            name: name.to_string(),
        },
        _ => EnterPlan::Create {
            name: name.map(str::to_string),
            from: from.map(str::to_string),
        },
    }
}
