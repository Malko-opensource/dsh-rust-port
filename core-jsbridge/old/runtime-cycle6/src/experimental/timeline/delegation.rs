//! Port of `src/delegation.ts`: delegated workers report to their parent; only managers plan.
//!
//! Scope-chain ownership (`timeline/installation`), the per-agent tool masks and the tool guard are
//! host registrations; this module carries their decisions and texts.

/// Planning tools a delegated worker may not use.
pub const PLANNING_TOOLS: [&str; 5] = [
    "timeline_tree",
    "timeline_tasks",
    "timeline_pull",
    "timeline_read",
    "timeline_reply",
];

/// The guard refusal for a worker's planning call.
pub const WORKER_PLANNING_REFUSAL: &str = "The delegating agent owns the shared task tree. Report assigned IDs, progress, blockers, and results to your parent instead.";
/// The error info a Timeline guard refusal carries.
pub const TOOL_UNAVAILABLE_CODE: &str = "TIMELINE_TOOL_UNAVAILABLE";

/// `isWorker(agent)`: only a session whose origin is `subagent` is delegated work.
pub fn is_worker(origin: Option<&str>) -> bool {
    origin == Some("subagent")
}

/// `guard` for planning tools: the refusal reason when a worker this installation owns calls one.
pub fn planning_guard(tool: &str, worker: bool, owned: bool) -> Option<&'static str> {
    (worker && owned && PLANNING_TOOLS.contains(&tool)).then_some(WORKER_PLANNING_REFUSAL)
}

/// One session in a worker's ancestry, as the host's session registry reports it.
pub struct AncestorSession<'a> {
    pub id: &'a str,
    pub origin: Option<&'a str>,
    pub parent_session: Option<&'a str>,
    /// `(tree id, title)` of the plan owner's selected tree, when storage is available.
    pub active_tree: Option<(&'a str, &'a str)>,
}

/// `delegationContext`: the turn-start reference text for a delegated worker. `lookup` returns a
/// loaded session by id.
pub fn delegation_context<'a>(
    session_id: &str,
    parent: Option<&str>,
    lookup: impl Fn(&str) -> Option<AncestorSession<'a>>,
) -> String {
    let Some(parent) = parent else {
        return "Report assigned work to the delegating agent.".into();
    };
    let mut seen = std::collections::HashSet::from([session_id.to_owned()]);
    let mut owner = lookup(parent);
    while let Some(current) = owner.as_ref().filter(|o| o.origin == Some("subagent")) {
        if seen.contains(current.id) {
            return format!("Report assigned work to parent {parent}.");
        }
        seen.insert(current.id.to_owned());
        owner = current.parent_session.and_then(&lookup);
    }
    let owner_part = owner
        .as_ref()
        .map_or(String::new(), |o| format!("; plan owner {}", o.id));
    let tree_part =
        owner
            .as_ref()
            .and_then(|o| o.active_tree)
            .map_or(String::new(), |(id, title)| {
                format!(
                    "; current tree {id}: {}",
                    super::json::stringify(&serde_json::Value::from(title))
                )
            });
    format!("Timeline delegation: parent {parent}{owner_part}{tree_part}. These are references, not assignments. Use the tree/task IDs in the latest assignment message; report missing IDs to the parent.")
}
