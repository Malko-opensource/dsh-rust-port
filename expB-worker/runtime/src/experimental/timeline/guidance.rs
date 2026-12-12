//! Port of `src/guidance.ts`: the planning system-prompt section, the turn-start plan context and
//! the Todo replacement rule. The host registers the section (`timeline:planning`, order 120), the
//! required context (`timeline:state`, order 120, one snapshot per turn signal), the `todo_write`
//! masks and the guard.

use serde_json::{Map, Value};

use super::json::stringify;
use super::policy::{output_language, task_language_instruction};
use super::records::{to_value, Status, TimelineView};
use super::tasks::{measure_all, priorities_of, prioritized_tasks};

const CONTEXT_ITEM_LIMIT: usize = 12;
const CONTEXT_NOTE_LIMIT: usize = 160;

pub const INSTRUCTIONS: &str = "## Task planning with Timeline\n\nBefore substantive multi-step work, reuse the goal's tree or start one with timeline_tree. Group work by deliverable and split large steps into checkable child tasks. Use timeline_tasks at meaningful checkpoints to update leaves and revise the tree as scope changes. Preserve completed work.\n\nBefore a final answer on planned work, save progress and call timeline_pull for that goal. Continue eligible work in scope and repeat the check. Recheck blocked dependencies once and record remaining blockers. Resume paused work only at the user's request.\n\nOwn the shared tree. Save tasks before delegating. Include \"Timeline: tree=<id>; tasks=<ids>\", scope, and completion criteria in assignments and reassignments. Relay relevant discussions and pause/continue requests. Save worker progress and blockers, verify results before marking tasks done, and save shared replies yourself. Save progress and yield when waiting for workers.\n\nInterval reports run independently when enabled. Keep replies focused on the user's work.";

pub const WORKER_INSTRUCTIONS: &str = "## Shared task planning\nThe manager owns the shared Timeline tree. At milestones, blockers, and completion, report the assigned tree/task IDs, verified results, and remaining work to your parent through normal agent messages. Ask for missing IDs at the first checkpoint. Follow the latest assignment and pause/continue requests at safe checkpoints. Send discussion findings to your parent for a saved reply. Pass the same references if you delegate further.";

pub const STORAGE_UNAVAILABLE: &str = "Timeline storage is unavailable. Continue ordinary work and report the error; preserve saved plans instead of creating replacements.";

pub const TODO_REFUSAL: &str = "Timeline replaces Todo. Use timeline_tree and timeline_tasks.";
pub const WORKER_TODO_REFUSAL: &str =
    "The delegating agent owns the shared task tree. Report progress and blockers to your parent.";

/// The `timeline:planning` section text.
pub fn planning_section(worker: bool, language: &str, ui_language: &str) -> String {
    if worker {
        return WORKER_INSTRUCTIONS.into();
    }
    match output_language(language, ui_language) {
        None => INSTRUCTIONS.into(),
        Some(language) => format!("{INSTRUCTIONS}\n\n{}", task_language_instruction(language)),
    }
}

/// The `todo_write` guard: the refusal when Todo is replaced for this agent.
pub fn todo_guard(
    tool: &str,
    allow_todo: bool,
    owned_and_available: bool,
    worker: bool,
) -> Option<&'static str> {
    (tool == "todo_write" && !allow_todo && owned_and_available).then_some(if worker {
        WORKER_TODO_REFUSAL
    } else {
        TODO_REFUSAL
    })
}

/// The `timeline:state` context for a manager whose storage is available.
///
/// A note cut inside a surrogate pair ends in a lone high surrogate, which `JSON.stringify` writes
/// as a `\udXXX` escape. A Rust string cannot hold that unit, so the text is rendered once without
/// it, then with private-use placeholders absent from that rendering, which become the escapes.
pub fn plan_context(view: &TimelineView) -> String {
    let plain = render_plan(view, &|_| String::new());
    let lone = std::cell::RefCell::new(Vec::<u16>::new());
    render_plan(view, &|unit| {
        lone.borrow_mut().push(unit);
        String::new()
    });
    let lone = lone.into_inner();
    if lone.is_empty() {
        return plain;
    }
    let mut free = (0xF0000..=0x10FFFD)
        .filter_map(char::from_u32)
        .filter(|c| !plain.contains(*c));
    let mut marks: Vec<(u16, char)> = Vec::new();
    for unit in lone {
        if !marks.iter().any(|(u, _)| *u == unit) {
            marks.push((unit, free.next().expect("a free private-use character")));
        }
    }
    let mut out = render_plan(view, &|unit| {
        marks
            .iter()
            .find(|(u, _)| *u == unit)
            .map(|(_, c)| c.to_string())
            .unwrap_or_default()
    });
    for (unit, mark) in &marks {
        out = out.replace(*mark, &format!("\\u{unit:04x}"));
    }
    out
}

fn render_plan(view: &TimelineView, mark: &dyn Fn(u16) -> String) -> String {
    let trees: Vec<Value> = view
        .trees
        .iter()
        .map(|tree| {
            let priorities = priorities_of(&tree.tasks);
            let parents: std::collections::HashSet<Option<&str>> = tree
                .tasks
                .iter()
                .filter(|t| t.status != Status::Retired)
                .map(|t| t.parent.as_deref())
                .collect();
            let p4 = |id: &str| {
                priorities
                    .get(id)
                    .cloned()
                    .flatten()
                    .unwrap_or_else(|| "P4".into())
            };
            let mut unfinished: Vec<_> = tree
                .tasks
                .iter()
                .filter(|t| {
                    !parents.contains(&Some(t.id.as_str()))
                        && !matches!(t.status, Status::Done | Status::Retired)
                })
                .collect();
            unfinished.sort_by_key(|t| p4(&t.id));
            let tasks: Vec<_> = unfinished.iter().take(CONTEXT_ITEM_LIMIT).collect();
            let by_id: std::collections::HashMap<&str, _> =
                tree.tasks.iter().map(|t| (t.id.as_str(), t)).collect();
            let mut groups: indexmap::IndexSet<String> = indexmap::IndexSet::new();
            for task in &tasks {
                let mut parent = task.parent.clone();
                while let Some(p) = parent {
                    if groups.contains(&p) || groups.len() >= CONTEXT_ITEM_LIMIT {
                        break;
                    }
                    groups.insert(p.clone());
                    parent = by_id.get(p.as_str()).and_then(|t| t.parent.clone());
                }
            }
            let mut out = Map::new();
            out.insert("id".into(), tree.id.clone().into());
            out.insert("title".into(), tree.title.clone().into());
            out.insert(
                "status".into(),
                measure_all(&tree.tasks, false)
                    .get(&None)
                    .map_or("pending", |m| m.status.as_str())
                    .into(),
            );
            if !unfinished.is_empty() {
                out.insert("unfinished".into(), unfinished.len().into());
            }
            if view.active_tree_id.as_deref() == Some(tree.id.as_str()) {
                if !groups.is_empty() {
                    let list: Vec<Value> = tree
                        .tasks
                        .iter()
                        .filter(|t| groups.contains(&t.id))
                        .map(|t| {
                            let mut g = Map::new();
                            g.insert("id".into(), t.id.clone().into());
                            if let Some(p) = &t.parent {
                                g.insert("parent".into(), p.clone().into());
                            }
                            g.insert("title".into(), t.title.clone().into());
                            Value::Object(g)
                        })
                        .collect();
                    out.insert("groups".into(), Value::Array(list));
                }
                let list: Vec<Value> = tasks
                    .iter()
                    .map(|t| {
                        let mut m = Map::new();
                        m.insert("id".into(), t.id.clone().into());
                        if let Some(p) = &t.parent {
                            m.insert("parent".into(), p.clone().into());
                        }
                        m.insert("title".into(), t.title.clone().into());
                        m.insert("status".into(), t.status.as_str().into());
                        if !(t.done[0] == 0.0 && t.done[1] == 1.0) {
                            m.insert("done".into(), to_value(&t.done));
                        }
                        if !t.note.is_empty() {
                            let (head, cut) =
                                super::tasks::js_slice_units(&t.note, CONTEXT_NOTE_LIMIT);
                            let note = match cut {
                                Some(unit) => head + &mark(unit),
                                None => head,
                            };
                            m.insert("note".into(), note.into());
                        }
                        if let Some(Some(p)) = priorities.get(&t.id) {
                            m.insert("priority".into(), p.clone().into());
                        }
                        Value::Object(m)
                    })
                    .collect();
                out.insert("tasks".into(), Value::Array(list));
            }
            Value::Object(out)
        })
        .collect();
    let open: Vec<_> = view
        .annotations
        .iter()
        .filter(|a| a.reply.is_none() && a.control.as_ref().is_none_or(|c| c.outcome.is_none()))
        .collect();
    let priorities =
        prioritized_tasks(view.trees.iter().map(|t| (t.id.as_str(), &t.tasks[..])), 12);
    if trees.is_empty() && open.is_empty() {
        return String::new();
    }
    let mut body = Map::new();
    body.insert(
        "selectedTree".into(),
        view.active_tree_id.clone().map_or(Value::Null, Value::from),
    );
    body.insert("trees".into(), Value::Array(trees));
    if !priorities.is_empty() {
        body.insert("priorities".into(), to_value(&priorities));
    }
    if !open.is_empty() {
        let list: Vec<Value> = open
            .iter()
            .take(CONTEXT_ITEM_LIMIT)
            .map(|a| {
                let mut m = Map::new();
                m.insert("id".into(), a.id.clone().into());
                m.insert("target".into(), to_value(&a.target));
                if let Some(c) = &a.control {
                    m.insert("requestedAction".into(), c.action.clone().into());
                }
                Value::Object(m)
            })
            .collect();
        body.insert("openAnnotations".into(), Value::Array(list));
    }
    format!(
        "Current Timeline plan (turn-start state, not a new request): {}{}",
        stringify(&Value::Object(body)),
        if open.is_empty() {
            ""
        } else {
            "\nAddress open discussions at a safe checkpoint. Use timeline_read with annotation set to the ID if you need the full message or context. Save replies with timeline_reply. Apply pause or continue to the requested scope before confirming it."
        }
    )
}
