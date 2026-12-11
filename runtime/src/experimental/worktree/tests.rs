//! Cases from `packages/experimental/worktree/tests/worktree.spec.ts` that need no Git process.

use super::spec::*;
use super::tool::*;
use serde_json::json;

#[test]
fn names_a_generated_worktree_after_the_uuid_in_the_session_id() {
    let name = generated_worktree_name(
        "dsh-",
        "session-6B1F02C4-61de-44ee-813f-1191894bc2c5",
        |n| vec![0xab; n],
    );
    assert_eq!(name, "dsh-6b1f02c4-abab");
    assert_eq!(
        generated_worktree_name("p-", "plain", |n| vec![1; n]),
        "p-01010101"
    );
}

#[test]
fn refuses_invalid_requests_before_any_command() {
    let generated = || "dsh-gen".to_string();
    assert!(resolve(Some("../escape"), None, None, generated)
        .unwrap_err()
        .message
        .contains("relative Git branch"));
    assert!(resolve(Some("-x"), None, None, generated).is_err());
    assert!(resolve(None, Some(""), None, generated)
        .unwrap_err()
        .message
        .contains("from must name"));
    assert_eq!(
        resolve(Some("local"), Some("main"), Some(true), generated)
            .unwrap_err()
            .code,
        "WORKTREE_INVALID_ARGUMENT"
    );
    assert_eq!(
        resolve(None, None, None, generated).unwrap(),
        WorktreeSpec {
            branch: "dsh-gen".into(),
            revision: "HEAD".into(),
            fetch: false
        }
    );
    assert!(
        relative_path("a/b")
            && !relative_path("a//b")
            && !relative_path("a:b")
            && !relative_path("a\\b")
    );
}

#[test]
fn fetches_from_the_longest_remote_that_owns_the_ref() {
    let args = remote_fetch("origin\nteam\nteam/fork\n", "refs/remotes/team/fork/main").unwrap();
    assert_eq!(args[7], "team/fork");
    assert_eq!(args[8], "+refs/heads/main:refs/remotes/team/fork/main");
    for from in ["refs/remotes/gone/main", "refs/remotes/origin/"] {
        let err = remote_fetch("origin\n", from).unwrap_err();
        assert!(err.message.contains(from));
    }
}

#[test]
fn reads_worktree_records_and_projects_creations() {
    let fields = vec![
        "worktree /r/.agents/worktrees/x".to_string(),
        "branch refs/heads/x".into(),
        "locked reason".into(),
    ];
    assert_eq!(branch_of(&fields).as_deref(), Some("x"));
    assert!(is_locked(&fields));
    assert_eq!(
        git_argv("git", &["status"])[..5],
        [
            "git",
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "core.fsmonitor=false"
        ]
    );
    let mut state = WorktreeProjectionState::init(2);
    let created = json!({ "path": "/w", "branch": "b", "baseCommit": "c", "repositoryRoot": "/r" });
    state.apply(CREATED_RECORD, 1, &created);
    state.apply(CREATED_RECORD, 2, &created);
    state.apply(
        CREATED_RECORD,
        3,
        &json!({ "path": "/w", "branch": "b", "baseCommit": "c", "repositoryRoot": "/r", "x": 1 }),
    );
    assert_eq!(
        state.created,
        vec![(created.clone(), false), (created, true)]
    );
    state.apply(
        ENTERED_RECORD,
        4,
        &json!({ "path": "/e", "repositoryRoot": "/r" }),
    );
    state.apply(
        ENTERED_RECORD,
        5,
        &json!({ "path": "/e", "branch": "t", "repositoryRoot": "/r" }),
    );
    assert_eq!(
        state.entered,
        vec![json!({ "path": "/e", "branch": "t", "repositoryRoot": "/r" })]
    );
    assert!(within("/r", "/r/a", '/') && !within("/r", "/ra", '/'));
}

#[test]
fn plans_enter_worktree() {
    assert_eq!(
        enter_plan(Some("x"), None),
        EnterPlan::EnterThenCreate { name: "x".into() }
    );
    assert_eq!(
        enter_plan(Some("x"), Some("main")),
        EnterPlan::Create {
            name: Some("x".into()),
            from: Some("main".into())
        }
    );
    assert_eq!(tool_declarations()[1]["name"], "exit_worktree");
}
