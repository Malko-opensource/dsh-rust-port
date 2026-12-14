use super::*;
use crate::workspace_files::SearchRequest;

fn query(s: &str) -> SearchRequest {
    SearchRequest {
        f_query: s.into(),
        f_includeHidden: false,
        f_excludedPaths: Vec::new(),
        f_respectGitignore: true,
    }
}
fn reply(
    files: &OfficeWorkspaceFiles,
    scope: &Scope,
    q: &str,
    cancelled: bool,
) -> serde_json::Value {
    serde_json::from_str(
        &files
            .search(scope, &query(q), &|| cancelled)
            .unwrap_err()
            .into_ipc(),
    )
    .unwrap()
}

#[test]
fn search_rejects_blank_input_before_cancellation_and_preserves_absent_provider() {
    let dir = tempfile::tempdir().unwrap();
    let (_, files, scope) = setup(dir.path());
    let blank = reply(&files, &scope, " \u{feff}\t", true);
    assert_eq!(blank["code"], "gateway/bad-request");
    assert_eq!(blank["message"], "query must not be blank");
    assert_eq!(
        reply(&files, &scope, "x", true)["code"],
        "gateway/cancelled"
    );
    let provider = reply(&files, &scope, "x", false);
    assert_eq!(provider["code"], "workspace-file/search-failed");
    assert_eq!(
        provider["message"],
        "Workspace file search requires a subprocess provider"
    );
}
#[test]
fn search_rechecks_the_stored_root_and_requires_a_directory() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("entry");
    fs::create_dir(&root).unwrap();
    let (_, files, scope) = setup(&root);
    fs::remove_dir(&root).unwrap();
    let absent = reply(&files, &scope, "x", false);
    assert_eq!(absent["code"], "workspace-file/not-found");
    assert_eq!(absent["details"]["path"], root.to_str().unwrap());
    fs::write(&root, b"file").unwrap();
    let kind = reply(&files, &scope, "x", false);
    assert_eq!(kind["code"], "workspace-file/not-directory");
    assert_eq!(
        kind["details"],
        serde_json::json!({"path":root,"kind":"file"})
    );
}

#[cfg(windows)]
#[test]
fn successful_search_revalidates_the_session_while_process_failure_keeps_precedence() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("needle"), b"").unwrap();
    let packaged =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../node_modules/.dsh-ripgrep/bin/rg.exe");
    for (exe, expected) in [
        (packaged, "gateway/internal"),
        (
            dir.path().join("missing-rg.exe"),
            "workspace-file/search-failed",
        ),
    ] {
        let (sessions, files, scope) = setup(dir.path());
        let files = files
            .with_search(crate::workspace_files::SearchLimits::default(), Some(exe))
            .unwrap();
        let checks = AtomicUsize::new(0);
        let lost = || {
            // The starting scope and directory have passed their checks.
            // Revoke the stored header as the process is being acquired.
            if checks.fetch_add(1, Ordering::SeqCst) == 4 {
                sessions.0.lock().unwrap().take();
            }
            false
        };
        let error = files.search(&scope, &query("needle"), &lost).unwrap_err();
        assert!(sessions.0.lock().unwrap().is_none());
        let carrier: serde_json::Value = serde_json::from_str(&error.into_ipc()).unwrap();
        assert_eq!(carrier["code"], expected);
    }
}
