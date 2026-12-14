use super::*;
#[cfg(windows)]
use crate::workspace_files::list::collator;
use crate::workspace_files::list::expected_entries;

fn listed(files: &OfficeWorkspaceFiles, scope: &Scope, path: &str) -> serde_json::Value {
    serde_json::to_value(
        files
            .list_directory(scope, &path.into(), &|| false)
            .unwrap(),
    )
    .unwrap()
}
fn expected(links: bool) -> Vec<serde_json::Value> {
    expected_entries(links)
        .iter()
        .map(|(name, kind, size)| {
            let mut result = serde_json::json!({"name":name,"type":kind});
            if let Some(size) = size {
                // `JSON.stringify` writes a whole size without a fraction (ask 45).
                result["size"] = serde_json::json!(*size);
            }
            result
        })
        .collect()
}
fn error(files: &OfficeWorkspaceFiles, scope: &Scope, path: &WireText) -> serde_json::Value {
    serde_json::from_str(
        &files
            .list_directory(scope, path, &|| false)
            .unwrap_err()
            .into_ipc(),
    )
    .unwrap()
}

#[test]
fn lists_the_root_through_relative_and_absolute_spelling_and_caps_only_after_sorting() {
    let dir = tempfile::tempdir().unwrap();
    let (_, mut files, scope) = setup(dir.path());
    fs::create_dir(dir.path().join("src")).unwrap();
    fs::write(dir.path().join("notes.txt"), b"hello").unwrap();
    fs::write(dir.path().join(".hidden"), b"").unwrap();
    let whole = serde_json::json!({"path":"","entries":expected(false),"truncated":false});
    assert_eq!(listed(&files, &scope, "."), whole);
    assert_eq!(listed(&files, &scope, dir.path().to_str().unwrap()), whole);
    files.max_entries = 3.0;
    assert_eq!(listed(&files, &scope, "."), whole);
    files.max_entries = 2.0;
    let short = listed(&files, &scope, ".");
    assert_eq!(short["entries"], serde_json::json!(&expected(false)[..2]));
    assert_eq!(short["truncated"], true);
    fs::create_dir_all(dir.path().join("src/my dir/子目录")).unwrap();
    assert_eq!(
        listed(&files, &scope, "src/my dir/子目录")["path"],
        "src/my dir/子目录"
    );
}

#[test]
fn gates_files_missing_names_outside_paths_and_empty_strings() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("workspace");
    fs::create_dir(&root).unwrap();
    fs::write(root.join("file"), b"x").unwrap();
    let (_, files, scope) = setup(&root);
    for (path, code, msg) in [
        ("file", "workspace-file/not-directory", "\"file\" is a file"),
        (
            "missing",
            "workspace-file/not-found",
            "no entry at \"missing\"",
        ),
        (
            "..",
            "workspace-file/outside-workspace",
            "\"..\" is outside the workspace",
        ),
        ("", "gateway/bad-request", "path is required"),
    ] {
        let failure = error(&files, &scope, &path.into());
        assert_eq!(failure["code"], code);
        assert_eq!(failure["message"], msg);
        if !path.is_empty() {
            assert_eq!(failure["details"]["path"], path);
        }
        if path == "file" {
            assert_eq!(failure["details"]["kind"], "file");
        }
    }
    let external = WireText(path_units(parent.path()).unwrap());
    assert_eq!(
        error(&files, &scope, &external)["code"],
        "workspace-file/outside-workspace"
    );
    let cancelled = files
        .list_directory(&scope, &".".into(), &|| true)
        .unwrap_err()
        .into_ipc();
    assert!(cancelled.contains("gateway/cancelled"));
}

#[cfg(unix)]
fn dir_link(target: &Path, link: &Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}
#[cfg(windows)]
fn dir_link(target: &Path, link: &Path) {
    junction::create(target, link).unwrap();
}

#[test]
fn accepts_workspace_child_links_but_names_inside_targets_by_their_physical_location() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("root");
    let external = parent.path().join("outside");
    fs::create_dir_all(root.join("inside")).unwrap();
    fs::create_dir_all(external.join("nested")).unwrap();
    dir_link(&external, &root.join("escape"));
    dir_link(&root.join("inside"), &external.join("back"));
    dir_link(&root.join("inside"), &root.join("alias"));
    dir_link(&external, &external.join("again"));
    let (_, files, scope) = setup(&root);
    assert_eq!(
        listed(&files, &scope, "escape/nested")["path"],
        "escape/nested"
    );
    assert_eq!(listed(&files, &scope, "escape/back")["path"], "inside");
    assert_eq!(listed(&files, &scope, "alias")["path"], "inside");
    assert_eq!(
        listed(&files, &scope, "escape/again/again")["path"],
        "escape/again/again"
    );
    #[cfg(windows)]
    assert_eq!(listed(&files, &scope, "escape/..")["path"], "");
    #[cfg(unix)]
    assert_eq!(
        error(&files, &scope, &"escape/..".into())["code"],
        "workspace-file/outside-workspace"
    );
    let vanished = external.join("vanishing");
    fs::create_dir(&vanished).unwrap();
    dir_link(&vanished, &root.join("dangling"));
    fs::remove_dir(vanished).unwrap();
    let dangling = error(&files, &scope, &"dangling".into());
    assert_eq!(dangling["code"], "workspace-file/not-directory");
    assert_eq!(dangling["details"]["kind"], "symlink");
}

#[test]
fn child_metadata_follows_file_and_directory_links_and_dangling_is_other() {
    #[cfg(unix)]
    use std::os::unix::fs::symlink as file_link;
    #[cfg(windows)]
    use std::os::windows::fs::symlink_file as file_link;
    let root = tempfile::tempdir().unwrap();
    let (_, files, scope) = setup(root.path());
    fs::write(root.path().join("real.txt"), b"x").unwrap();
    fs::create_dir(root.path().join("dir")).unwrap();
    for (name, target) in [
        ("to-file", "real.txt"),
        ("to-dir", "dir"),
        ("dangling", "missing"),
    ] {
        if target == "dir" {
            dir_link(&root.path().join(target), &root.path().join(name));
        } else {
            file_link(root.path().join(target), root.path().join(name)).unwrap();
        }
    }
    assert_eq!(
        listed(&files, &scope, ".")["entries"],
        serde_json::json!(expected(true))
    );
    assert_eq!(
        error(&files, &scope, &"to-file".into())["details"]["kind"],
        "symlink"
    );
}

#[test]
fn cancellation_or_scope_revocation_during_enumeration_returns_no_partial_listing() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let parent = tempfile::tempdir().unwrap();
    let (sessions, files, scope) = setup(parent.path());
    for i in 0..30 {
        fs::write(parent.path().join(i.to_string()), b"x").unwrap();
    }
    let calls = AtomicUsize::new(0);
    let stop = || calls.fetch_add(1, Ordering::SeqCst) >= 12;
    assert!(files
        .list_directory(&scope, &".".into(), &stop)
        .unwrap_err()
        .into_ipc()
        .contains("gateway/cancelled"));
    let calls = AtomicUsize::new(0);
    let revoke = || {
        if calls.fetch_add(1, Ordering::SeqCst) == 12 {
            sessions.0.lock().unwrap().take();
        }
        false
    };
    assert!(files.list_directory(&scope, &".".into(), &revoke).is_err());
}

#[cfg(unix)]
#[test]
fn replacing_the_listed_directory_midway_discards_the_held_result() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("workspace");
    let place = root.join("visible");
    let external = directory.path().join("external");
    fs::create_dir_all(&place).unwrap();
    fs::create_dir(&external).unwrap();
    fs::write(external.join("outside-only"), b"").unwrap();
    for n in 0..24 {
        fs::write(place.join(n.to_string()), b"").unwrap();
    }
    let (_, files, scope) = setup(&root);
    let calls = AtomicUsize::new(0);
    let change = || {
        if calls.fetch_add(1, Ordering::SeqCst) == 14 {
            fs::rename(&place, root.join("moved")).unwrap();
            dir_link(&external, &place);
        }
        false
    };
    assert!(files
        .list_directory(&scope, &"visible".into(), &change)
        .is_err());
    assert_eq!(
        listed(&files, &scope, "visible")["entries"][0]["name"],
        "outside-only"
    );
}

#[cfg(windows)]
#[test]
fn compares_the_installed_nodes_icu_and_host_locale_before_the_entry_cap() {
    use std::process::Command;
    let root = tempfile::tempdir().unwrap();
    let (_, mut files, scope) = setup(root.path());
    let names = [
        "A good", "ábc", "abc", "孩子", "가", "Äther", "Örebro", "file2", "file10", "ßet", "é",
        "100", "a-b", "ı", "e\u{301}",
    ];
    for name in names {
        fs::write(root.path().join(name), b"x").unwrap();
    }
    // Also exercise locale tailorings independent of the Windows test account's locale.
    let script = r#"
      const fs=require('node:fs');
      const names=fs.readdirSync(process.argv[1],{withFileTypes:true,encoding:'utf8'}).map(e=>e.name);
      const sorted=locale=>names.slice().sort((a,b)=>a.localeCompare(b,locale));
      console.log(JSON.stringify({node:process.version,icu:process.versions.icu,
        locale:Intl.Collator().resolvedOptions().locale,names,actual:sorted(),
        locales:Object.fromEntries(['en-US','sv-SE','de-DE','ko-KR','tr-TR'].map(l=>[l,sorted(l)]))}));"#;
    let node = std::env::var_os("npm_node_execpath").unwrap_or_else(|| "node".into());
    let output = Command::new(node)
        .arg("-e")
        .arg(script)
        .arg(root.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let observed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let actual: Vec<_> = listed(&files, &scope, ".")["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["name"].clone())
        .collect();
    assert_eq!(serde_json::json!(actual), observed["actual"], "{observed}");
    files.max_entries = 3.0;
    let first = listed(&files, &scope, ".");
    assert_eq!(
        &actual[..3],
        first["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["name"].clone())
            .collect::<Vec<_>>()
            .as_slice(),
        "{observed}"
    );
    for (locale, wanted) in observed["locales"].as_object().unwrap() {
        let sorter = collator(locale).unwrap();
        let mut sorted: Vec<_> = observed["names"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s.as_str().unwrap())
            .collect();
        sorted.sort_by(|a, b| sorter.compare(a, b));
        assert_eq!(serde_json::json!(sorted), *wanted, "{locale}: {observed}");
    }
}
