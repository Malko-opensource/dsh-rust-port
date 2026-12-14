//! The agent-team package's specs (packages/team/agent-team/tests:
//! projection-events.spec.ts, team.spec.ts, persistence.spec.ts) over the
//! in-memory tree of `testkit`. Pure-function cases compare with data
//! recorded from the original (core-team/expected/record.mjs → pure.json).
use super::error::TeamFailure;
use super::projection::{apply_event, empty_team_state, team_projection_view, TeamProjectionState};
use super::service::TeamConfig;
use super::task_graph::{assert_task_graph_candidate, Violation};
use super::testkit::*;
use super::types::*;
use super::validation::{required_text, write_scope};
use crate::plugins::subagent::error::{Failure, SubagentErrorCode};
use crate::plugin_host::registries::Signal;
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::watch;

fn snapshot_json(state: &TeamProjectionState) -> Value {
    let mut map = serde_json::Map::new();
    map.insert("inheritedEventCount".into(), state.inherited_event_count.into());
    map.insert("id".into(), state.id.clone().into());
    map.insert("tasks".into(), Value::Array(state.tasks.iter().map(|task| task.to_json(false)).collect()));
    map.insert("nextTaskNumber".into(), state.next_task_number.into());
    if let Some(enabled) = state.enabled {
        map.insert("enabled".into(), enabled.into());
    }
    if let Some(failure) = &state.failure {
        map.insert("failure".into(), failure.clone().into());
    }
    Value::Object(map)
}

fn create(subject: &str, description: &str) -> CreateTaskRequest {
    CreateTaskRequest { subject: subject.into(), description: description.into(), ..Default::default() }
}

fn update(task: &TaskView, action: TaskAction) -> UpdateTaskRequest {
    UpdateTaskRequest::new(task.id.clone(), task.revision, action)
}

fn abort_signal() -> (watch::Sender<bool>, Signal) {
    watch::channel(false)
}

// ---- projection-events.spec.ts (recorded folds) ----

/// Every recorded fold: each step's client view (exact JSON, key order
/// included) and the final state (persisted task key order included).
#[test]
fn projection_folds_match_the_original() {
    let recorded = recorded();
    let folds = recorded["fold"].as_object().unwrap();
    assert!(folds.len() >= 40);
    for (name, case) in folds {
        let inherited = case["inherited"].as_u64().unwrap();
        let mut state = empty_team_state("team-root", inherited);
        for (index, event) in case["events"].as_array().unwrap().iter().enumerate() {
            state = apply_event(&state, event);
            assert_eq!(
                serde_json::to_string(&team_projection_view(&state)).unwrap(),
                serde_json::to_string(&case["steps"][index]).unwrap(),
                "{name} step {index}"
            );
        }
        assert_eq!(snapshot_json(&state), case["final"], "{name} final state");
        assert_eq!(
            serde_json::to_string(&snapshot_json(&state)["tasks"]).unwrap(),
            serde_json::to_string(&case["final"]["tasks"]).unwrap(),
            "{name} task key order"
        );
    }
}

/// "keeps mode and tasks together …": mode records keep the task
/// collection; a failed mode record keeps it too.
#[test]
fn mode_records_keep_the_task_collection() {
    let task = json!({ "id": "task-1", "revision": 1, "subject": "s", "description": "d", "status": "pending", "blockedBy": [], "writeScopes": [] });
    let legacy = apply_event(&empty_team_state("team-root", 0), &json!({ "type": "team/task", "seq": 0, "data": { "version": 2, "teamId": "team-root", "task": task } }));
    let off = apply_event(&legacy, &json!({ "type": "team/mode", "seq": 1, "data": { "enabled": false } }));
    assert!(Arc::ptr_eq(&off.tasks, &legacy.tasks));
    let failed = apply_event(&off, &json!({ "type": "team/mode", "seq": 2, "data": { "enabled": "yes" } }));
    assert!(Arc::ptr_eq(&failed.tasks, &legacy.tasks));
    assert_eq!(failed.failure.as_deref(), Some("persisted Agent Teams team/mode payload is invalid"));
    // A retired record leaves the state as it was.
    let retired = apply_event(&legacy, &json!({ "type": "team/member", "seq": 3, "data": { "version": 2, "teamId": "team-root" } }));
    assert_eq!(retired, legacy);
}

#[test]
fn write_scopes_and_required_text_match_the_original() {
    let recorded = recorded();
    for case in recorded["writeScope"].as_array().unwrap() {
        let input = case[0].as_str().unwrap();
        match write_scope(input) {
            Ok(scope) => assert_eq!(json!({ "ok": scope }), case[1], "{input:?}"),
            Err(error) => {
                assert_eq!(case[1]["err"], json!(error.message), "{input:?}");
                assert_eq!(case[1]["code"], json!(error.code));
            }
        }
    }
    for case in recorded["requiredText"].as_array().unwrap() {
        let (input, field, max) = (case[0].as_str().unwrap(), case[1].as_str().unwrap(), case[2].as_u64().unwrap());
        match required_text(input, field, max as usize) {
            Ok(text) => assert_eq!(json!({ "ok": text }), case[3], "{input:?}"),
            Err(error) => assert_eq!((json!(error.message), json!(error.code)), (case[3]["err"].clone(), case[3]["code"].clone())),
        }
    }
}

#[test]
fn task_graph_validation_matches_the_original() {
    let recorded = recorded();
    let parse = |value: &Value| super::projection::parse_task_snapshot(value).unwrap();
    for case in recorded["graph"].as_array().unwrap() {
        let current: Vec<TaskSnapshot> = case[0].as_array().unwrap().iter().map(parse).collect();
        let candidate = parse(&case[1]);
        match assert_task_graph_candidate(&current, &candidate) {
            Ok(()) => assert_eq!(case[2], json!({ "ok": null })),
            Err(error) => {
                assert_eq!(case[2]["err"], json!(error.message));
                let violation = match error.violation {
                    Violation::Missing => "missing",
                    Violation::Duplicate => "duplicate",
                    Violation::Cycle => "cycle",
                };
                assert_eq!(case[2]["violation"], json!(violation));
            }
        }
    }
}

// ---- team.spec.ts: configuration and mode ----

#[test]
fn configuration_defaults_limits_and_removed_keys() {
    assert_eq!(TeamConfig::parse(&Value::Null).unwrap(), TeamConfig { max_tasks: 256, default_enabled: false });
    assert_eq!(
        TeamConfig::parse(&json!({ "maxTasks": 3, "defaultEnabled": true })).unwrap(),
        TeamConfig { max_tasks: 3, default_enabled: true }
    );
    for value in [json!(0), json!(1.5), json!(9_007_199_254_740_992.0_f64)] {
        assert!(TeamConfig::parse(&json!({ "maxTasks": value })).is_err(), "{value}");
    }
    assert_eq!(
        TeamConfig::parse(&json!({ "maxTasks": 9_007_199_254_740_992.0_f64 })).unwrap_err(),
        "maxTasks must be a positive safe integer"
    );
    for key in ["maxMembers", "maxMessageBytes", "disposalTimeoutMs"] {
        let error = TeamConfig::parse(&json!({ key: 1 })).unwrap_err();
        assert!(error.contains(&format!("{key} is no longer supported")), "{error}");
    }
}

/// "rejects disabled task access and descendant mode changes without appending".
#[tokio::test]
async fn disabled_access_and_descendant_mode_changes_are_rejected() {
    let team = Team::new(256, false);
    let child = team.tree.child(&team.lead, "mode-child", Some("agent-1"));
    let lead = team.lead.rc();
    assert!(!team.service.is_enabled(&lead).unwrap());
    let listed = team.service.list_tasks(&lead);
    assert_eq!(code(&listed), Some("TEAM_DISABLED"));
    assert!(listed.unwrap_err().message().contains("enable Agent Teams"));
    let created = team.service.create_task(&lead, create("off", "off"), None).await;
    assert_eq!(code(&created), Some("TEAM_DISABLED"));
    let descendant = team.service.set_enabled(&child.rc(), true, None).await;
    assert_eq!(code(&descendant), Some("TEAM_LEAD_REQUIRED"));
    assert_eq!(descendant.unwrap_err().message(), "change Team mode from the root Session");
    let (abort, signal) = abort_signal();
    abort.send_replace(true);
    let cancelled = team.service.set_enabled(&lead, true, Some(signal)).await;
    assert_eq!(cancelled, Err(TeamFailure::Other(Failure::Aborted)));
    assert!(team.lead.own("team/mode").is_empty());
}

/// "leaves new roots off" / "shares the configured root mode" (the
/// `defaultEnabled` initialization) and "preserves a selection saved during setup".
#[tokio::test]
async fn default_initialization_enables_only_new_roots_without_a_selection() {
    let team = Team::new(256, false);
    let handle: crate::plugin_host::registries::AgentRef = team.lead.clone();
    team.service.initialize_default(&handle).await.unwrap();
    assert_eq!(team.lead.own("team/mode"), vec![json!({ "enabled": true })]);
    // A second announcement finds the saved selection.
    team.service.initialize_default(&handle).await.unwrap();
    assert_eq!(team.lead.own("team/mode").len(), 1);
    // A saved `false` is kept.
    let selected = FakeAgent::new("selected-root", json!({}), Vec::new());
    team.tree.add(&selected);
    selected.push("team/mode", json!({ "enabled": false }));
    let handle: crate::plugin_host::registries::AgentRef = selected.clone();
    team.service.initialize_default(&handle).await.unwrap();
    assert_eq!(selected.own("team/mode").len(), 1);
    // A subagent child is not initialized (its tree root decides).
    let child = team.tree.child(&team.lead, "child", Some("agent-1"));
    let handle: crate::plugin_host::registries::AgentRef = child.clone();
    team.service.initialize_default(&handle).await.unwrap();
    assert!(child.own("team/mode").is_empty());
    assert!(team.service.is_enabled(&child.rc()).unwrap());
    // Disabling the root reaches the child.
    team.service.set_enabled(&team.lead.rc(), false, None).await.unwrap();
    assert!(!team.service.is_enabled(&child.rc()).unwrap());
}

/// "rejects Agent creation if saving the configured mode fails".
#[tokio::test]
async fn default_initialization_fails_with_its_flush() {
    let team = Team::new(256, false);
    team.lead.script_flush(Flush::Done(Err("mode save failed".into())));
    let handle: crate::plugin_host::registries::AgentRef = team.lead.clone();
    let failed = team.service.initialize_default(&handle).await;
    assert_eq!(failed.unwrap_err().message(), "mode save failed");
}

/// tool-team.spec "keeps tools consistent with an appended selection if
/// flushing fails, and permits retry".
#[tokio::test]
async fn a_failed_mode_flush_keeps_the_selection_and_retries_without_duplicates() {
    let team = Team::new(256, false);
    let lead = team.lead.rc();
    team.lead.script_flush(Flush::Done(Err("storage unavailable".into())));
    let failed = team.service.set_enabled(&lead, true, None).await;
    assert_eq!(failed, Err(TeamFailure::Other(Failure::Other("storage unavailable".into()))));
    assert!(team.service.is_enabled(&lead).unwrap());
    team.service.set_enabled(&lead, true, None).await.unwrap();
    assert_eq!(team.lead.own("team/mode").len(), 1);
    assert_eq!(*team.lead.flushed.lock().unwrap(), 2);
}

/// "admits queued work using the latest selection after off then on".
#[tokio::test]
async fn queued_work_uses_the_latest_selection() {
    let team = Team::new(256, true);
    let lead = team.lead.rc();
    let (entered, release) = team.lead.hold_flush();
    let admitted = tokio::spawn(team.service.create_task(&lead, create("first", "awaiting persistence"), None));
    settle(entered).await.unwrap();
    let queued = tokio::spawn(team.service.create_task(&lead, create("second", "uses latest mode"), None));
    let disabling = team.service.set_enabled(&lead, false, None);
    let enabling = team.service.set_enabled(&lead, true, None);
    assert!(team.service.is_enabled(&lead).unwrap());
    let modes: Vec<Value> = team.lead.own("team/mode").iter().map(|data| data["enabled"].clone()).collect();
    assert_eq!(modes, vec![json!(true), json!(false), json!(true)]);
    disabling.await.unwrap();
    enabling.await.unwrap();
    release.send(()).unwrap();
    settle(admitted).await.unwrap().unwrap();
    assert_eq!(settle(queued).await.unwrap().unwrap().subject, "second");
    let subjects: Vec<String> = team.service.list_tasks(&lead).unwrap().into_iter().map(|task| task.subject).collect();
    assert_eq!(subjects, ["first", "second"]);
    assert_eq!(team.service.pending_leads(), 0);
}

/// "disables queued create/claim while an admitted reassignment finishes".
#[tokio::test]
async fn disabling_rejects_queued_work_while_an_admitted_reassignment_finishes() {
    for action in ["create", "claim"] {
        let team = Team::new(256, true);
        let lead = team.lead.rc();
        let child = team.tree.child(&team.lead, "worker-1", Some("agent-1"));
        let task = team.service.create_task(&lead, create("work", "retained assignment"), None).await.unwrap();
        let (entered, release) = team.tree.hold_discovery();
        let mut request = update(&task, TaskAction::Reassign);
        request.owner = Some("worker-1".into());
        let admitted = tokio::spawn(team.service.update_task(&lead, request, None));
        settle(entered).await.unwrap();
        let queued = if action == "create" {
            tokio::spawn(team.service.create_task(&child.rc(), create("queued", "must not start"), None))
        } else {
            let mut claim = update(&task, TaskAction::Claim);
            claim.expected_revision = 2.0;
            tokio::spawn(team.service.update_task(&child.rc(), claim, None))
        };
        let disabling = team.service.set_enabled(&lead, false, None);
        assert!(!team.service.is_enabled(&child.rc()).unwrap());
        disabling.await.unwrap();
        release.send(()).unwrap();
        let assigned = settle(admitted).await.unwrap().unwrap();
        assert_eq!((assigned.revision, assigned.owner_id.as_deref()), (2, Some("worker-1")));
        assert_eq!(code(&settle(queued).await.unwrap()), Some("TEAM_DISABLED"), "{action}");
        team.service.set_enabled(&lead, true, None).await.unwrap();
        let listed = team.service.list_tasks(&lead).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!((listed[0].revision, listed[0].owner_id.as_deref()), (2, Some("worker-1")));
    }
}

/// "rejects reads and mutations after a Team projection fails".
#[tokio::test]
async fn a_failed_projection_rejects_reads_and_mutations() {
    let team = Team::new(256, true);
    let lead = team.lead.rc();
    team.lead.push(
        "team/task",
        json!({ "version": 2, "teamId": "team-root", "task": { "id": "task-1", "revision": 2, "subject": "invalid", "description": "missing initial revision", "status": "pending", "blockedBy": [], "writeScopes": [] } }),
    );
    let listed = team.service.list_tasks(&lead);
    assert_eq!(code(&listed), Some("TEAM_STATE_CORRUPT"));
    assert!(listed.unwrap_err().message().contains("must begin at revision 1"));
    let count = team.lead.count();
    let created = team.service.create_task(&lead, create("blocked", "blocked"), None).await;
    assert_eq!(code(&created), Some("TEAM_STATE_CORRUPT"));
    assert_eq!(team.lead.count(), count);
}

/// "propagates unavailable subagent runtime errors".
#[test]
fn subagent_runtime_errors_propagate() {
    let team = Team::new(256, true);
    let failure = Failure::Other("runtime unavailable".into());
    *team.tree.root_failure.lock().unwrap() = Some(failure.clone());
    assert_eq!(team.service.list_tasks(&team.lead.rc()), Err(TeamFailure::Other(failure.clone())));
    assert_eq!(team.service.is_enabled(&team.lead.rc()), Err(failure));
}

/// "makes every root a Lead and every live subagent below it a teammate".
#[tokio::test]
async fn every_member_of_the_tree_shares_the_board() {
    let team = Team::new(256, true);
    let lead = team.lead.rc();
    let named = team.tree.child(&team.lead, "named", Some("alpha"));
    let unnamed = team.tree.child(&team.lead, "unnamed", None);
    let grandchild = team.tree.child(&team.lead, "grand", Some("alpha/agent-1"));
    let shared = team.service.create_task(&lead, create("shared", "visible at every depth"), None).await.unwrap();
    for agent in [&team.lead, &named, &unnamed, &grandchild] {
        assert_eq!(team.service.get_task(&agent.rc(), &shared.id).unwrap().id, shared.id);
    }
    team.tree.dispose(&named);
    let task = team.service.create_task(&grandchild.rc(), create("still active", "creator offline"), None).await.unwrap();
    assert!(team.service.list_tasks(&lead).unwrap().iter().any(|row| row.id == task.id));
    // An impostor with the Lead's id is not the Lead.
    let impostor = FakeAgent::new("team-root", json!({}), Vec::new());
    let denied = team.service.list_tasks(&impostor.rc());
    assert!(matches!(denied, Err(TeamFailure::Other(ref failure)) if failure.subagent_code() == Some(SubagentErrorCode::Unauthorized)));
}

/// "treats an ordinary fork as a new Root Team and filters inherited Team
/// state" / "initializes an ordinary fork independently of its inherited
/// mode and tasks".
#[tokio::test]
async fn an_ordinary_fork_is_a_new_team() {
    let team = Team::new(256, true);
    let lead = team.lead.rc();
    team.service.create_task(&lead, create("parent task", "belongs to parent"), None).await.unwrap();
    let seed: Vec<Value> = team.lead.all().iter().map(|event| (**event).clone()).collect();
    let fork = FakeAgent::new("ordinary-fork", json!({ "parentSession": "team-root", "isSeeded": true }), seed);
    team.tree.add(&fork);
    let fork_rc = fork.rc();
    assert!(team.service.projected(&fork_rc).tasks.is_empty());
    assert!(!team.service.is_enabled(&fork_rc).unwrap());
    team.service.set_enabled(&fork_rc, true, None).await.unwrap();
    assert!(team.service.list_tasks(&fork_rc).unwrap().is_empty());
    let task = team.service.create_task(&fork_rc, create("fork task", "independent"), None).await.unwrap();
    assert_eq!(task.id, "task-1");
    let mut request = update(&task, TaskAction::Reassign);
    request.owner = Some("alpha".into());
    assert_eq!(code(&team.service.update_task(&fork_rc, request, None).await), Some("TEAM_MEMBER_NOT_FOUND"));
}

/// "clears a prior owner name when reassigning to an unnamed historical member".
#[tokio::test]
async fn reassigning_to_an_unnamed_member_clears_the_owner_name() {
    let team = Team::new(256, true);
    let lead = team.lead.rc();
    team.tree.child(&team.lead, "legacy-worker", None);
    let created = team.service.create_task(&lead, create("Review", "Historical assignment"), None).await.unwrap();
    let claimed = team.service.update_task(&lead, update(&created, TaskAction::Claim), None).await.unwrap();
    assert_eq!(claimed.owner_name.as_deref(), Some("lead"));
    let mut request = update(&claimed, TaskAction::Reassign);
    request.owner = Some("legacy-worker".into());
    let reassigned = team.service.update_task(&lead, request, None).await.unwrap();
    assert_eq!(reassigned.owner_id.as_deref(), Some("legacy-worker"));
    assert_eq!(reassigned.owner_name, None);
    assert!(reassigned.to_json().get("ownerName").is_none());
}

/// "assigns deep descendants by id and rejects historical roster authority".
#[tokio::test]
async fn deep_descendants_are_assignable_and_rosters_are_not() {
    let team = Team::new(256, true);
    let lead = team.lead.rc();
    team.tree.child(&team.lead, "parent", Some("agent-1"));
    team.tree.child(&team.lead, "grand", Some("agent-1/agent-1"));
    team.tree.extra_rows.lock().unwrap().push(("team-root".into(), json!({ "kind": "diagnostic", "id": "broken", "mode": "continuable", "reason": "corrupt" })));
    team.tree.extra_rows.lock().unwrap().push(("team-root".into(), json!({ "kind": "child", "id": "one-shot", "mode": "one-shot" })));
    let task = team.service.create_task(&lead, create("nested work", "deep assignment"), None).await.unwrap();
    let mut request = update(&task, TaskAction::Reassign);
    request.owner = Some("grand".into());
    let assigned = team.service.update_task(&lead, request, None).await.unwrap();
    assert_eq!((assigned.owner_id.as_deref(), assigned.owner_name.as_deref()), (Some("grand"), Some("agent-1/agent-1")));
    for phase in ["provisioning", "active"] {
        team.lead.push("team/member", json!({ "version": 2, "teamId": "team-root", "member": { "id": "old-child", "name": "legacy", "description": "old", "provider": "spawn", "context": "fresh", "phase": phase } }));
    }
    for owner in ["old-child", "nested", "unrelated-root", "broken", "one-shot"] {
        let mut request = update(&assigned, TaskAction::Reassign);
        request.owner = Some(owner.into());
        let rejected = team.service.update_task(&lead, request, None).await;
        assert_eq!(code(&rejected), Some("TEAM_MEMBER_NOT_FOUND"), "{owner}");
        assert_eq!(
            rejected.unwrap_err().message(),
            format!("agent \"{owner}\" is not a continuable descendant of this task board's root")
        );
    }
}

/// "constructs with the default task limit and serializes concurrent task commits".
#[tokio::test]
async fn concurrent_commits_are_serialized_in_call_order() {
    let team = Team::new(256, true);
    let lead = team.lead.rc();
    let (entered, release) = team.lead.hold_flush();
    let first = tokio::spawn(team.service.create_task(&lead, create("one", "one"), None));
    let second = tokio::spawn(team.service.create_task(&lead, create("two", "two"), None));
    settle(entered).await.unwrap();
    // The second waits for the first's flush.
    tokio::task::yield_now().await;
    assert_eq!(team.lead.own("team/task").len(), 1);
    release.send(()).unwrap();
    let (first, second) = (settle(first).await.unwrap().unwrap(), settle(second).await.unwrap().unwrap());
    assert_eq!((first.id.as_str(), second.id.as_str()), ("task-1", "task-2"));
}

/// "rejects a queued create/claim after its caller is disposed/cancelled".
#[tokio::test]
async fn queued_work_of_a_stopped_caller_is_rejected() {
    for (action, stopped) in [("create", "disposed"), ("claim", "disposed"), ("create", "cancelled"), ("claim", "cancelled")] {
        let team = Team::new(256, true);
        let lead = team.lead.rc();
        let child = team.tree.child(&team.lead, "queued-caller", Some("agent-1"));
        let task = team.service.create_task(&lead, create("existing", "remains unclaimed"), None).await.unwrap();
        let (entered, release) = team.lead.hold_flush();
        let creating = tokio::spawn(team.service.create_task(&lead, create("blocking", "holds the transaction queue"), None));
        settle(entered).await.unwrap();
        let (abort, signal) = abort_signal();
        let queued = if action == "create" {
            tokio::spawn(team.service.create_task(&child.rc(), create("stopped", "must not be committed"), Some(signal)))
        } else {
            tokio::spawn(team.service.update_task(&child.rc(), update(&task, TaskAction::Claim), Some(signal)))
        };
        if stopped == "disposed" {
            team.tree.dispose(&child);
        } else {
            abort.send_replace(true);
        }
        release.send(()).unwrap();
        settle(creating).await.unwrap().unwrap();
        let rejected = settle(queued).await.unwrap();
        match stopped {
            "disposed" => assert!(matches!(rejected, Err(TeamFailure::Other(ref f)) if f.subagent_code() == Some(SubagentErrorCode::Unauthorized)), "{action}: {rejected:?}"),
            _ => assert_eq!(rejected.unwrap_err(), TeamFailure::Other(Failure::Aborted), "{action}"),
        }
        let subjects: Vec<String> = team.service.list_tasks(&lead).unwrap().into_iter().map(|task| task.subject).collect();
        assert_eq!(subjects, ["existing", "blocking"]);
        let existing = team.service.get_task(&lead, &task.id).unwrap();
        assert_eq!((existing.revision, existing.status), (1, TaskStatus::Pending));
    }
}

/// "does not treat a descriptor-backed Session without a parent as a Team
/// member" / "does not reinterpret an orphaned subagent child as a Team root".
#[tokio::test]
async fn an_orphaned_subagent_is_not_a_team_root() {
    let team = Team::new(256, true);
    let orphan = FakeAgent::new("orphan", json!({ "origin": "subagent", "parentSession": "temporary-parent" }), Vec::new());
    team.tree.add(&orphan);
    let denied = team.service.list_tasks(&orphan.rc());
    assert!(matches!(denied, Err(TeamFailure::Other(ref f)) if f.subagent_code() == Some(SubagentErrorCode::Unauthorized)));
    // An ordinary root whose source parent is offline is its own Lead.
    let root = FakeAgent::new("orphan-ordinary-root", json!({ "parentSession": "absent-parent" }), Vec::new());
    team.tree.add(&root);
    team.service.set_enabled(&root.rc(), true, None).await.unwrap();
    assert!(team.service.list_tasks(&root.rc()).unwrap().is_empty());
}

// ---- team.spec.ts: the shared task DAG ----

/// "fails loudly when the durable numeric task id space is exhausted".
#[tokio::test]
async fn numeric_id_space_exhaustion_fails_loudly() {
    let team = Team::new(256, true);
    team.lead.push(
        "team/task",
        json!({ "version": 2, "teamId": "team-root", "task": { "id": "task-9007199254740991", "revision": 1, "subject": "last numeric task", "description": "occupies the final safe numeric task id", "status": "pending", "blockedBy": [], "writeScopes": [] } }),
    );
    let created = team.service.create_task(&team.lead.rc(), create("cannot allocate", "no safe numeric task id remains"), None).await;
    assert_eq!(code(&created), Some("TEAM_TASK_LIMIT"));
    assert_eq!(created.unwrap_err().message(), "Team task id space exhausted");
}

/// "bounds non-deleted tasks while retaining deleted task ids as tombstones".
#[tokio::test]
async fn the_task_limit_counts_live_tasks_and_keeps_tombstones() {
    let team = Team::new(1, true);
    let lead = team.lead.rc();
    let first = team.service.create_task(&lead, create("first", "first task"), None).await.unwrap();
    let overflow = team.service.create_task(&lead, create("overflow", "overflow task"), None).await;
    assert_eq!(code(&overflow), Some("TEAM_TASK_LIMIT"));
    assert_eq!(overflow.unwrap_err().message(), "Team task limit 1 reached");
    let deleted = team.service.update_task(&lead, update(&first, TaskAction::Delete), None).await.unwrap();
    let second = team.service.create_task(&lead, create("second", "second task"), None).await.unwrap();
    assert_eq!(deleted.status, TaskStatus::Deleted);
    assert_eq!(second.id, "task-2");
    assert_eq!(team.service.get_task(&lead, &first.id).unwrap().status, TaskStatus::Deleted);
    let ids: Vec<String> = team.service.list_tasks(&lead).unwrap().into_iter().map(|task| task.id).collect();
    assert_eq!(ids, ["task-2"]);
}

/// "enforces CAS, ownership, dependencies, transitions, and write-scope warnings".
#[tokio::test]
async fn cas_ownership_dependencies_transitions_and_warnings() {
    let team = Team::new(256, true);
    let alpha = team.tree.child(&team.lead, "alpha", Some("agent-1")).rc();
    let beta = team.tree.child(&team.lead, "beta", Some("agent-2")).rc();
    let mut request = create("first", "first task");
    request.write_scopes = Some(vec!["src".into(), "./src".into(), "src".into()]);
    let first = team.service.create_task(&alpha, request, None).await.unwrap();
    let mut request = create("second", "second task");
    request.blocked_by = Some(vec![first.id.clone()]);
    request.write_scopes = Some(vec!["src/feature".into()]);
    let second = team.service.create_task(&beta, request, None).await.unwrap();
    assert_eq!(first.write_scopes, ["src"]);
    let blocked = team.service.update_task(&beta, update(&second, TaskAction::Claim), None).await;
    assert_eq!(code(&blocked), Some("TEAM_TASK_BLOCKED"));
    let claimed = team.service.update_task(&alpha, update(&first, TaskAction::Claim), None).await.unwrap();
    assert_eq!(claimed.owner_name.as_deref(), Some("agent-1"));
    assert_eq!(code(&team.service.update_task(&beta, update(&claimed, TaskAction::Claim), None).await), Some("TEAM_TASK_ALREADY_CLAIMED"));
    let viewed = team.service.get_task(&beta, &second.id).unwrap();
    assert!(!viewed.ready);
    assert_eq!(viewed.write_scope_warnings, [format!("write scopes overlap with {}", first.id)]);
    let mut steal = update(&claimed, TaskAction::Edit);
    steal.subject = Some("stolen".into());
    assert_eq!(code(&team.service.update_task(&beta, steal, None).await), Some("TEAM_TASK_UNAUTHORIZED"));
    let stale = team.service.update_task(&alpha, update(&first, TaskAction::Complete), None).await;
    assert_eq!(code(&stale), Some("TEAM_TASK_STALE_REVISION"));
    assert_eq!(stale.unwrap_err().message(), "stale team task \"task-1\" revision 1; current revision is 2");
    let completed = team.service.update_task(&alpha, update(&claimed, TaskAction::Complete), None).await.unwrap();
    assert_eq!(completed.status, TaskStatus::Completed);
    assert!(team.service.get_task(&beta, &second.id).unwrap().ready);
    let second_claim = team.service.update_task(&beta, update(&second, TaskAction::Claim), None).await.unwrap();
    let released = team.service.update_task(&beta, update(&second_claim, TaskAction::Release), None).await.unwrap();
    assert_eq!((released.status, released.ready), (TaskStatus::Pending, true));
    let json = released.to_json();
    assert!(json.get("ownerId").is_none() && json.get("ownerName").is_none());
}

/// "removes overlap warnings after complete/delete".
#[tokio::test]
async fn overlap_warnings_end_with_complete_or_delete() {
    for action in [TaskAction::Complete, TaskAction::Delete] {
        let team = Team::new(256, true);
        let lead = team.lead.rc();
        let mut request = create("active", "active");
        request.write_scopes = Some(vec!["src".into()]);
        let active = team.service.create_task(&lead, request, None).await.unwrap();
        team.service.update_task(&lead, update(&active, TaskAction::Claim), None).await.unwrap();
        let mut request = create("overlap", "overlap");
        request.write_scopes = Some(vec!["src/feature".into()]);
        let task = team.service.create_task(&lead, request, None).await.unwrap();
        let warnings = vec![format!("write scopes overlap with {}", active.id)];
        assert_eq!(task.write_scope_warnings, warnings);
        let claimed = team.service.update_task(&lead, update(&task, TaskAction::Claim), None).await.unwrap();
        assert_eq!(claimed.write_scope_warnings, warnings);
        let finished = team.service.update_task(&lead, update(&claimed, action), None).await.unwrap();
        assert!(finished.write_scope_warnings.is_empty());
        assert!(team.service.get_task(&lead, &task.id).unwrap().write_scope_warnings.is_empty());
        let listed = team.service.list_tasks(&lead).unwrap();
        let row = listed.iter().find(|row| row.id == task.id);
        assert_eq!(row.map(|row| row.write_scope_warnings.is_empty()), (action == TaskAction::Complete).then_some(true));
        assert!(team.service.get_task(&lead, &active.id).unwrap().write_scope_warnings.is_empty());
        if action == TaskAction::Complete {
            let reopened = team.service.update_task(&lead, update(&finished, TaskAction::Reopen), None).await.unwrap();
            assert_eq!(reopened.write_scope_warnings, warnings);
        }
    }
}

/// "rejects malformed scopes and every invalid dependency relation".
#[tokio::test]
async fn malformed_scopes_and_invalid_dependencies_are_rejected() {
    let team = Team::new(256, true);
    let lead = team.lead.rc();
    let first = team.service.create_task(&lead, create("one", "one"), None).await.unwrap();
    let mut request = create("two", "two");
    request.blocked_by = Some(vec![first.id.clone()]);
    let second = team.service.create_task(&lead, request, None).await.unwrap();
    let mut request = create("bad", "bad");
    request.blocked_by = Some(vec!["missing".into()]);
    let missing = team.service.create_task(&lead, request, None).await;
    assert_eq!(code(&missing), Some("TEAM_TASK_NOT_FOUND"));
    assert_eq!(missing.unwrap_err().message(), "blocker task \"missing\" not found");
    let cases = [
        (vec![second.id.clone()], "TEAM_TASK_DEPENDENCY_CYCLE", "task dependency cycle includes \"task-1\""),
        (vec![first.id.clone()], "TEAM_TASK_DEPENDENCY_CYCLE", "a team task cannot block itself"),
        (vec![second.id.clone(), second.id.clone()], "TEAM_INVALID_ARGUMENT", "duplicate blocker \"task-2\""),
    ];
    for (blocked_by, expected, message) in cases {
        let mut request = update(&first, TaskAction::SetDependencies);
        request.blocked_by = Some(blocked_by);
        let rejected = team.service.update_task(&lead, request, None).await;
        assert_eq!(code(&rejected), Some(expected));
        assert_eq!(rejected.unwrap_err().message(), message);
    }
    for scope in ["", ".", "..", "/root", "C:\\root", "C:root", "a//b", "a/../b"] {
        let mut request = create("scope", "scope");
        request.write_scopes = Some(vec![scope.into()]);
        assert_eq!(code(&team.service.create_task(&lead, request, None).await), Some("TEAM_INVALID_WRITE_SCOPE"), "{scope:?}");
    }
}

/// "rejects incomplete mutations, invalid transitions, and deletion of a live blocker".
#[tokio::test]
async fn incomplete_mutations_invalid_transitions_and_live_blockers() {
    let team = Team::new(256, true);
    let lead = team.lead.rc();
    for (subject, description) in [(" ", "invalid"), ("invalid", ""), (&"x".repeat(201)[..], "too long")] {
        assert_eq!(code(&team.service.create_task(&lead, create(subject, description), None).await), Some("TEAM_INVALID_ARGUMENT"));
    }
    let blocker = team.service.create_task(&lead, create("blocker", "blocker"), None).await.unwrap();
    let mut request = create("dependent", "dependent");
    request.blocked_by = Some(vec![blocker.id.clone()]);
    team.service.create_task(&lead, request, None).await.unwrap();
    assert_eq!(code(&team.service.get_task(&lead, "missing")), Some("TEAM_TASK_NOT_FOUND"));
    for (action, message) in [
        (TaskAction::Release, "only an in-progress task can be released"),
        (TaskAction::Complete, "only an in-progress task can complete"),
        (TaskAction::Reopen, "only a completed task can reopen"),
    ] {
        let rejected = team.service.update_task(&lead, update(&blocker, action), None).await;
        assert_eq!(code(&rejected), Some("TEAM_TASK_INVALID_TRANSITION"));
        assert_eq!(rejected.unwrap_err().message(), message);
    }
    let edit = team.service.update_task(&lead, update(&blocker, TaskAction::Edit), None).await;
    assert_eq!(edit.unwrap_err().message(), "task edit requires subject, description, or write_scopes");
    let dependencies = team.service.update_task(&lead, update(&blocker, TaskAction::SetDependencies), None).await;
    assert_eq!(dependencies.unwrap_err().message(), "set_dependencies requires blocked_by");
    let deleted = team.service.update_task(&lead, update(&blocker, TaskAction::Delete), None).await;
    assert_eq!(code(&deleted), Some("TEAM_TASK_HAS_DEPENDENTS"));
    assert_eq!(deleted.unwrap_err().message(), "team task \"task-1\" still blocks \"task-2\"");
}

/// "supports Lead reassignment, completion, reopen, and deletion permissions".
#[tokio::test]
async fn lead_reassignment_completion_reopen_and_deletion() {
    let team = Team::new(256, true);
    let lead = team.lead.rc();
    let owner = team.tree.child(&team.lead, "owner", Some("agent-1")).rc();
    let task = team.service.create_task(&owner, create("lifecycle", "lifecycle"), None).await.unwrap();
    let mut request = update(&task, TaskAction::Reassign);
    request.owner = Some("owner".into());
    let assigned = team.service.update_task(&lead, request, None).await.unwrap();
    let mut request = update(&assigned, TaskAction::Reassign);
    request.owner = Some("team-root".into());
    let refused = team.service.update_task(&owner, request, None).await;
    assert_eq!(code(&refused), Some("TEAM_LEAD_REQUIRED"));
    assert_eq!(refused.unwrap_err().message(), "only the Team Lead can reassign tasks");
    let complete = team.service.update_task(&owner, update(&assigned, TaskAction::Complete), None).await.unwrap();
    let mut request = update(&complete, TaskAction::Reassign);
    request.owner = Some("team-root".into());
    let invalid = team.service.update_task(&lead, request, None).await;
    assert_eq!(invalid.unwrap_err().message(), "only a pending or in-progress task can be reassigned");
    let reopened = team.service.update_task(&owner, update(&complete, TaskAction::Reopen), None).await.unwrap();
    assert_eq!((reopened.owner_id.as_ref(), reopened.owner_name.as_ref()), (None, None));
    let claimed = team.service.update_task(&owner, update(&reopened, TaskAction::Claim), None).await.unwrap();
    let deleted = team.service.update_task(&owner, update(&claimed, TaskAction::Delete), None).await.unwrap();
    assert_eq!(deleted.status, TaskStatus::Deleted);
    assert!(team.service.list_tasks(&lead).unwrap().is_empty());
    let mut late = update(&deleted, TaskAction::Edit);
    late.subject = Some("late".into());
    let late = team.service.update_task(&owner, late, None).await;
    assert_eq!(code(&late), Some("TEAM_TASK_DELETED"));
    assert_eq!(late.unwrap_err().message(), "team task \"task-1\" is deleted");
}

/// "covers partial edits, Lead ownership, unassignment, and blocked reassignment".
#[tokio::test]
async fn partial_edits_lead_ownership_unassignment_and_blocked_reassignment() {
    let team = Team::new(256, true);
    let lead = team.lead.rc();
    let editor = team.tree.child(&team.lead, "editor", Some("agent-1")).rc();
    let blocker = team.service.create_task(&lead, create("blocker", "blocker"), None).await.unwrap();
    let mut request = create("draft", "draft description");
    request.blocked_by = Some(vec![blocker.id.clone()]);
    let task = team.service.create_task(&lead, request, None).await.unwrap();
    let missing = UpdateTaskRequest::new("missing-update", 1, TaskAction::Delete);
    assert_eq!(code(&team.service.update_task(&lead, missing, None).await), Some("TEAM_TASK_NOT_FOUND"));
    let mut request = update(&task, TaskAction::Reassign);
    request.owner = Some("editor".into());
    let blocked = team.service.update_task(&lead, request.clone(), None).await;
    assert_eq!(code(&blocked), Some("TEAM_TASK_BLOCKED"));
    assert_eq!(blocked.unwrap_err().message(), "team task \"task-2\" is blocked");
    let lead_claim = team.service.update_task(&lead, update(&blocker, TaskAction::Claim), None).await.unwrap();
    assert_eq!((lead_claim.owner_id.as_deref(), lead_claim.owner_name.as_deref()), (Some("team-root"), Some("lead")));
    let completed = team.service.update_task(&lead, update(&lead_claim, TaskAction::Complete), None).await.unwrap();
    assert_eq!(completed.status, TaskStatus::Completed);
    let assigned = team.service.update_task(&lead, request, None).await.unwrap();
    let mut edit = update(&assigned, TaskAction::Edit);
    edit.subject = Some("edited subject".into());
    let subject = team.service.update_task(&editor, edit, None).await.unwrap();
    let mut edit = update(&subject, TaskAction::Edit);
    edit.description = Some("edited description".into());
    let description = team.service.update_task(&editor, edit, None).await.unwrap();
    let mut edit = update(&description, TaskAction::Edit);
    edit.write_scopes = Some(vec!["src/nested".into()]);
    let scopes = team.service.update_task(&editor, edit, None).await.unwrap();
    assert_eq!((scopes.subject.as_str(), scopes.description.as_str()), ("edited subject", "edited description"));
    assert_eq!(scopes.write_scopes, ["src/nested"]);
    let unassigned = team.service.update_task(&lead, update(&scopes, TaskAction::Reassign), None).await.unwrap();
    assert_eq!((unassigned.status, unassigned.owner_id.as_ref()), (TaskStatus::Pending, None));
    let mut ids = Vec::new();
    for (subject, scope) in [("broad scope", "src"), ("narrow scope", "src/nested"), ("disjoint scope", "docs")] {
        let mut request = create(subject, subject);
        request.write_scopes = Some(vec![scope.into()]);
        let created = team.service.create_task(&lead, request, None).await.unwrap();
        team.service.update_task(&lead, update(&created, TaskAction::Claim), None).await.unwrap();
        ids.push(created.id);
    }
    assert_eq!(team.service.get_task(&lead, &ids[0]).unwrap().write_scope_warnings, [format!("write scopes overlap with {}", ids[1])]);
    let mut request = update(&unassigned, TaskAction::Reassign);
    request.owner = Some("team-root".into());
    let root_assigned = team.service.update_task(&lead, request, None).await.unwrap();
    assert_eq!(
        (root_assigned.status, root_assigned.owner_id.as_deref(), root_assigned.owner_name.as_deref()),
        (TaskStatus::InProgress, Some("team-root"), Some("lead"))
    );
}

// ---- team.spec.ts: task-board persistence ----

/// "resolves task commits only after persistence succeeds".
#[tokio::test]
async fn commits_resolve_after_persistence_and_report_unconfirmed_flushes() {
    let team = Team::new(256, true);
    let lead = team.lead.rc();
    let (entered, release) = team.lead.hold_flush();
    let creating = tokio::spawn(team.service.create_task(&lead, create("one", "wait for flush"), None));
    settle(entered).await.unwrap();
    tokio::task::yield_now().await;
    assert!(!creating.is_finished());
    release.send(()).unwrap();
    settle(creating).await.unwrap().unwrap();
    team.lead.script_flush(Flush::Done(Err("storage unavailable".into())));
    let failed = team.service.create_task(&lead, create("two", "failed flush"), None).await;
    match failed {
        Err(TeamFailure::Team(error)) => {
            assert_eq!(error.code, "TEAM_TASK_PERSISTENCE_UNCONFIRMED");
            assert_eq!(error.message, "task \"task-2\" revision 1 is visible, but persistence was not confirmed; read the task before retrying");
            assert_eq!(error.cause.as_deref(), Some("storage unavailable"));
        }
        other => panic!("{other:?}"),
    }
    let visible = team.service.get_task(&lead, "task-2").unwrap();
    assert_eq!((visible.subject.as_str(), visible.revision), ("two", 1));
    assert_eq!(team.service.list_tasks(&lead).unwrap().len(), 2);
    let stale = UpdateTaskRequest::new("task-1", 99, TaskAction::Claim);
    assert_eq!(code(&team.service.update_task(&lead, stale, None).await), Some("TEAM_TASK_STALE_REVISION"));
}

/// "reports unconfirmed task revisions when no flush listener participates".
#[tokio::test]
async fn a_flush_without_a_durability_listener_is_unconfirmed() {
    let team = Team::new(256, true);
    let lead = team.lead.rc();
    team.lead.script_flush(Flush::Done(Ok(false)));
    let created = team.service.create_task(&lead, create("unconfirmed", "read before retrying"), None).await;
    match created {
        Err(TeamFailure::Team(error)) => {
            assert_eq!(error.code, "TEAM_TASK_PERSISTENCE_UNCONFIRMED");
            assert_eq!(error.cause.as_deref(), Some("No session durability listener participated"));
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(team.service.get_task(&lead, "task-1").unwrap().revision, 1);
    team.lead.script_flush(Flush::Done(Ok(false)));
    let claimed = team.service.update_task(&lead, UpdateTaskRequest::new("task-1", 1, TaskAction::Claim), None).await;
    assert_eq!(code(&claimed), Some("TEAM_TASK_PERSISTENCE_UNCONFIRMED"));
    let task = team.service.get_task(&lead, "task-1").unwrap();
    assert_eq!((task.revision, task.owner_id.as_deref()), (2, Some("team-root")));
}

/// The appended `team/task` records: `{ version: 2, teamId, task }` with the
/// original's key orders (a claim's owner keys follow the others; an edit
/// of an owned task keeps the schema order).
#[tokio::test]
async fn appended_task_records_keep_the_original_shape() {
    let team = Team::new(256, true);
    let lead = team.lead.rc();
    let task = team.service.create_task(&lead, create("one", "one"), None).await.unwrap();
    let claimed = team.service.update_task(&lead, update(&task, TaskAction::Claim), None).await.unwrap();
    let mut edit = update(&claimed, TaskAction::Edit);
    edit.subject = Some("two".into());
    team.service.update_task(&lead, edit, None).await.unwrap();
    let records: Vec<String> = team.lead.own("team/task").iter().map(|data| serde_json::to_string(data).unwrap()).collect();
    assert_eq!(records, [
        r#"{"version":2,"teamId":"team-root","task":{"id":"task-1","revision":1,"subject":"one","description":"one","status":"pending","blockedBy":[],"writeScopes":[]}}"#,
        r#"{"version":2,"teamId":"team-root","task":{"id":"task-1","revision":2,"subject":"one","description":"one","status":"in_progress","blockedBy":[],"writeScopes":[],"ownerId":"team-root","ownerName":"lead"}}"#,
        r#"{"version":2,"teamId":"team-root","task":{"id":"task-1","revision":3,"subject":"two","description":"one","status":"in_progress","ownerId":"team-root","ownerName":"lead","blockedBy":[],"writeScopes":[]}}"#,
    ]);
    // A child named by its id records no owner name.
    let child = team.tree.child(&team.lead, "named-by-id", None).rc();
    let other = team.service.create_task(&lead, create("three", "three"), None).await.unwrap();
    let claimed = team.service.update_task(&child, update(&other, TaskAction::Claim), None).await.unwrap();
    assert_eq!((claimed.owner_id.as_deref(), claimed.owner_name.as_deref()), (Some("named-by-id"), None));
}

/// "commits tasks without writing inboxes or starting idle agents": a
/// commit appends only its record to the Lead log.
#[tokio::test]
async fn commits_touch_only_the_lead_log() {
    let team = Team::new(256, true);
    let child = team.tree.child(&team.lead, "notify-alpha", Some("agent-1"));
    let first = team.service.create_task(&team.lead.rc(), create("one", "first change"), None).await.unwrap();
    team.service.update_task(&child.rc(), update(&first, TaskAction::Claim), None).await.unwrap();
    assert!(child.all().is_empty());
    let kinds: Vec<Value> = team.lead.all().iter().map(|event| event["type"].clone()).collect();
    assert_eq!(kinds, [json!("team/mode"), json!("team/task"), json!("team/task")]);
}
