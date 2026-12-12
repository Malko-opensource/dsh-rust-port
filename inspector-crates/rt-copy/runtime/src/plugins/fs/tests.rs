//! End-to-end cases on a real plugin host with real agents and Session logs:
//! the recorded snapshot scenarios (snapshots/session/fs-*, apply-patch-*)
//! and cases from packages/fs/*/tests. Expected texts are the recorded
//! results with `{{cwd}}` replaced by the agent's directory, or values
//! recorded by running the original modules under Node (noted per case).
use super::search::set_rg_path;
use crate::plugin_host::context::Scope;
use crate::plugin_host::registries::tools::Tools;
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{Context, FiberState, Plugin, Root, RootFacts};
use crate::plugins::agent_loop::{Agent, Agents};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::watch;

// This copy sits at dsh-rust-port-checks/inspector-crates/rt-copy/runtime.
const CHECKS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../core-fs");
const RG: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../original-841f76d/node_modules/.pnpm/@vscode+ripgrep-darwin-arm64@1.18.0/node_modules/@vscode/ripgrep-darwin-arm64/bin/rg");

struct Harness {
    ctx: Context,
    dir: tempfile::TempDir,
}

fn package(name: &str) -> Arc<dyn Plugin> {
    super::plugin(name)
        .or_else(|| crate::plugins::core::plugin(name))
        .or_else(|| crate::plugins::agent_loop::plugin(name))
        .or_else(|| crate::plugins::session_persistence_jsonl::plugin(name))
        .or_else(|| crate::plugins::interim::plugin(name))
        .unwrap_or_else(|| panic!("no plugin {name}"))
}

fn host(packages: &[(&str, Value)]) -> Harness {
    let dir = tempfile::Builder::new().prefix("fs-test-").tempdir_in(CHECKS).unwrap();
    let ctx = Root::new(RootFacts {
        home: dir.path().to_path_buf(),
        cwd: dir.path().to_string_lossy().into_owned(),
        env: HashMap::new(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    });
    let h = Harness { ctx, dir };
    let root = h.dir.path().join("sessions").to_string_lossy().into_owned();
    h.mount("@deepseek-ai/dsh-session-persistence-jsonl", json!({"root": root, "compression": "none"}));
    for name in ["@deepseek-ai/dsh-llm", "@deepseek-ai/dsh-agent", "@deepseek-ai/dsh-system-prompt", "@deepseek-ai/dsh-tools", "@deepseek-ai/dsh-working-directory"] {
        h.mount(name, json!({}));
    }
    for (name, config) in packages {
        h.mount(name, config.clone());
    }
    h
}

/// The default composition of these cases: fs-local, the observation policy
/// and every fs tool.
fn standard() -> Harness {
    host(&[
        ("@deepseek-ai/dsh-fs-local", json!({})),
        ("@deepseek-ai/dsh-fs-observation-policy", json!({})),
        ("@deepseek-ai/dsh-tool-fs", json!({})),
        ("@deepseek-ai/dsh-tool-fs-search", json!({"sampleOverCapGlobResults": false})),
        ("@deepseek-ai/dsh-tool-str-replace-editor", json!({})),
    ])
}

impl Harness {
    fn mount(&self, name: &str, config: Value) {
        let fiber = self.ctx.plugin(package(name), config, Scope::default()).expect("plugin");
        assert_eq!(fiber.state(), FiberState::Active, "{name}: {:?}", fiber.error());
    }

    fn workspace(&self) -> PathBuf {
        let path = self.dir.path().join("ws");
        std::fs::create_dir_all(&path).unwrap();
        dunce::canonicalize(path).unwrap()
    }

    fn cwd(&self) -> String {
        self.workspace().to_string_lossy().into_owned()
    }

    fn write(&self, relative: &str, content: &str) {
        let path = self.workspace().join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn read(&self, relative: &str) -> String {
        std::fs::read_to_string(self.workspace().join(relative)).unwrap()
    }

    async fn agent(&self, id: &str) -> AgentRef {
        let agents = self.ctx.get::<Agents>("agents").unwrap();
        let agent: Arc<Agent> = agents.create(id, &self.cwd(), "mock", "mock").await.unwrap();
        let agent: AgentRef = agent;
        agent.append("turn/start", json!({"turn": 1}), None, false).unwrap();
        agent
    }

    /// Run one call through the tools registry; returns the recorded
    /// `tool/result` data (`message.content[0].text`, `isError`, `meta`).
    async fn call(&self, agent: &AgentRef, name: &str, args: Value) -> Called {
        let tools = self.ctx.get::<Tools>("tools").unwrap();
        let (_tx, signal) = watch::channel(false);
        let id = format!("call-{}", uuid::Uuid::new_v4());
        let arguments = Value::String(args.to_string());
        tools
            .execute(agent, 1, 1, &[json!({"id": id, "name": name, "arguments": arguments})], &signal)
            .await
            .unwrap();
        let agents = self.ctx.get::<Agents>("agents").unwrap();
        let live = agents.get(&agent.id()).unwrap();
        let events = live.session().logical_events().unwrap();
        let result = events
            .iter()
            .rev()
            .map(|text| serde_json::from_str::<Value>(text).unwrap())
            .find(|event| event["type"] == "tool/result")
            .unwrap();
        let data = &result["data"];
        Called {
            text: data["message"]["content"][0]["text"].as_str().unwrap_or_default().replace(&self.cwd(), "{{cwd}}"),
            is_error: data["message"]["isError"].as_bool().unwrap(),
            meta: serde_json::from_str(&data.get("meta").cloned().unwrap_or(Value::Null).to_string().replace(&self.cwd(), "{{cwd}}")).unwrap(),
        }
    }

    fn tool_names(&self) -> Vec<String> {
        self.ctx.get::<Tools>("tools").unwrap().definitions().into_iter().map(|d| d.name).collect()
    }
}

#[derive(Debug)]
struct Called {
    text: String,
    is_error: bool,
    meta: Value,
}

// ----------------------------------------------------- snapshot scenarios

#[tokio::test]
async fn fs_read_matches_the_recorded_scenario() {
    let h = standard();
    h.write("greeting.txt", "hello\n");
    let agent = h.agent("s-read").await;
    let out = h.call(&agent, "read", json!({"file_path": "greeting.txt"})).await;
    assert_eq!(out.text, "<path>{{cwd}}/greeting.txt</path>\n<type>file</type>\n<content>\n1: hello\n\n(End of file - total 1 lines)\n</content>");
    assert!(!out.is_error);
    assert_eq!(out.meta, json!({"path": "{{cwd}}/greeting.txt", "offset": 1, "lines": [{"number": 1, "text": "hello"}], "totalLines": 1}));
}

#[tokio::test]
async fn fs_read_window_matches_the_recorded_scenario() {
    let h = standard();
    let words = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
    h.write("big.txt", &words.iter().map(|w| format!("line {w}\n")).collect::<String>());
    let agent = h.agent("s-window").await;
    let out = h.call(&agent, "read", json!({"file_path": "big.txt", "offset": 5, "limit": 4})).await;
    assert_eq!(out.text, "<path>{{cwd}}/big.txt</path>\n<type>file</type>\n<content>\n5: line five\n6: line six\n7: line seven\n8: line eight\n\n(Showing lines 5-8 of 10. Use offset=9 to continue.)\n</content>");
    assert_eq!(out.meta["totalLines"], json!(10));
}

#[tokio::test]
async fn fs_write_overwrite_and_edit_match_the_recorded_scenarios() {
    let h = standard();
    h.write("data.txt", "original contents");
    h.write("config.txt", "mode=DEBUG\nlevel=info");
    let agent = h.agent("s-write").await;
    h.call(&agent, "read", json!({"file_path": "data.txt"})).await;
    let out = h.call(&agent, "write", json!({"file_path": "data.txt", "content": "replaced"})).await;
    assert_eq!(out.text, "<path>{{cwd}}/data.txt</path>\n<type>file</type>\n<content>\nUpdated file\n</content>");
    assert_eq!(out.meta, json!({"operation": "update", "path": "{{cwd}}/data.txt", "diffs": [{"path": "{{cwd}}/data.txt", "oldText": "original contents", "newText": "replaced"}]}));
    assert_eq!(h.read("data.txt"), "replaced");

    h.call(&agent, "read", json!({"file_path": "config.txt"})).await;
    let out = h.call(&agent, "edit", json!({"file_path": "config.txt", "old_string": "DEBUG", "new_string": "RELEASE"})).await;
    assert_eq!(out.text, "The file {{cwd}}/config.txt has been updated successfully.");
    assert_eq!(out.meta, json!({"path": "{{cwd}}/config.txt", "diffs": [{"path": "{{cwd}}/config.txt", "oldText": "mode=DEBUG\nlevel=info", "newText": "mode=RELEASE\nlevel=info"}]}));
    assert_eq!(h.read("config.txt"), "mode=RELEASE\nlevel=info");
}

#[tokio::test]
async fn fs_write_creates_a_new_file() {
    let h = standard();
    let agent = h.agent("s-create").await;
    let out = h.call(&agent, "write", json!({"file_path": "new/notes.md", "content": "hi"})).await;
    assert_eq!(out.text, "<path>{{cwd}}/new/notes.md</path>\n<type>file</type>\n<content>\nCreated file\n</content>");
    assert_eq!(out.meta, json!({"operation": "create", "path": "{{cwd}}/new/notes.md", "diffs": []}));
}

#[tokio::test]
async fn fs_policy_reject_matches_the_recorded_scenario() {
    let h = standard();
    h.write("settings.txt", "x=1");
    let agent = h.agent("s-policy").await;
    let out = h.call(&agent, "write", json!({"file_path": "settings.txt", "content": "x=2"})).await;
    assert!(out.is_error);
    assert_eq!(out.text, "Error: cannot modify \"{{cwd}}/settings.txt\": file has not been read — read the file, then retry");
    assert_eq!(h.read("settings.txt"), "x=1");
}

#[tokio::test]
async fn apply_patch_update_matches_the_recorded_scenario() {
    let h = standard();
    h.write("src/a.ts", "export const alpha = 1;\n");
    h.write("src/b.ts", "export const beta = 2;\n");
    let agent = h.agent("s-patch").await;
    let read = h.call(&agent, "read", json!({"file_path": "src/a.ts"})).await;
    assert_eq!(read.meta["lang"], json!("ts"));
    h.call(&agent, "read", json!({"file_path": "src/b.ts"})).await;
    let patch = "*** Begin Patch\n*** Update File: src/a.ts\n@@\n-export const alpha = 1;\n+export const ALPHA = 1;\n*** Update File: src/b.ts\n@@\n-export const beta = 2;\n+export const BETA = 2;\n*** Add File: src/c.ts\n+export const c = 3;\n*** End Patch";
    let out = h.call(&agent, "apply_patch", json!({"input": patch})).await;
    assert_eq!(out.text, "Success. Updated the following files:\nA {{cwd}}/src/c.ts\nM {{cwd}}/src/a.ts\nM {{cwd}}/src/b.ts");
    assert_eq!(out.meta, json!({"diffs": [{"path": "{{cwd}}/src/a.ts", "oldText": "export const alpha = 1;", "newText": "export const ALPHA = 1;"}, {"path": "{{cwd}}/src/b.ts", "oldText": "export const beta = 2;", "newText": "export const BETA = 2;"}], "stopped": false}));
    assert_eq!(h.read("src/a.ts"), "export const ALPHA = 1;\n");
    assert_eq!(h.read("src/c.ts"), "export const c = 3;\n");
}

#[tokio::test]
async fn apply_patch_rejected_matches_the_recorded_scenario() {
    let h = standard();
    h.write("src/unread.txt", "a\n");
    let agent = h.agent("s-reject").await;
    let patch = "*** Begin Patch\n*** Update File: src/unread.txt\n@@\n-a\n+b\n*** End Patch";
    let out = h.call(&agent, "apply_patch", json!({"input": patch})).await;
    assert!(out.is_error);
    assert_eq!(out.text, "Error: Patch rejected before any change (1 problems):\n- operation 1 (update {{cwd}}/src/unread.txt, patch line 2): cannot modify \"{{cwd}}/src/unread.txt\": file has not been read — read the file, then retry");
}

#[cfg(unix)]
#[tokio::test]
async fn apply_patch_partial_matches_the_recorded_scenario() {
    use std::os::unix::fs::PermissionsExt;
    let h = standard();
    let locked = h.workspace().join("locked");
    std::fs::create_dir_all(&locked).unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o555)).unwrap();
    let agent = h.agent("s-partial").await;
    let patch = "*** Begin Patch\n*** Add File: first.txt\n+published\n*** Add File: locked/second.txt\n+blocked\n*** End Patch";
    let out = h.call(&agent, "apply_patch", json!({"input": patch})).await;
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(out.text, "Patch stopped after 1 of 2 operations.\nCompleted:\nA {{cwd}}/first.txt\nFailed:\n- operation 2 (add {{cwd}}/locked/second.txt, patch line 4): cannot write \"{{cwd}}/locked/second.txt\": permission denied");
    assert_eq!(out.meta, json!({"diffs": [], "stopped": true}));
}

#[tokio::test]
async fn glob_over_cap_without_a_spill_store_keeps_the_head() {
    set_rg_path(Some(RG.into()));
    let h = host(&[
        ("@deepseek-ai/dsh-tool-fs-search", json!({"sampleOverCapGlobResults": true, "globMaxResults": 4})),
    ]);
    for path in ["tree/archive/a.ts", "tree/docs/guide.md", "tree/src/index.ts", "tree/src/b.ts", "tree/test/spec.ts", "tree/lib/x.ts", "tree/vendor/y.ts", "tree/test/two.ts"] {
        h.write(path, "x");
    }
    let agent = h.agent("s-glob").await;
    let out = h.call(&agent, "glob", json!({"pattern": "*", "path": "tree"})).await;
    assert!(!out.is_error, "{}", out.text);
    assert_eq!(out.meta["total"], json!(8));
    assert_eq!(out.meta["truncated"], json!(true));
    assert_eq!(out.meta["paths"].as_array().unwrap().len(), 4);
    assert!(out.text.ends_with(", sampled across 4 of the 6 top-level entries this pattern matched instead of taken in modification-time order. Narrow path to inspect a specific subtree. The complete result could not be saved; narrow pattern or path to see more.)"), "{}", out.text);
}

#[tokio::test]
async fn grep_groups_matches_by_file() {
    set_rg_path(Some(RG.into()));
    let h = host(&[("@deepseek-ai/dsh-tool-fs-search", json!({"sampleOverCapGlobResults": false}))]);
    h.write("a.txt", "alpha\nbeta\nalphabet\n");
    let agent = h.agent("s-grep").await;
    let out = h.call(&agent, "grep", json!({"pattern": "alpha"})).await;
    assert_eq!(out.text, "Found 2 matches\n\na.txt\nLine 1: alpha\nLine 3: alphabet");
    assert_eq!(out.meta, json!({"shape": "matches", "files": [{"path": "a.txt", "matches": [{"lineNumber": 1, "line": "alpha"}, {"lineNumber": 3, "line": "alphabet"}]}], "truncated": false, "total": 2}));
    let none = h.call(&agent, "grep", json!({"pattern": "zzz"})).await;
    assert_eq!(none.text, "No matches found");
    let bad = h.call(&agent, "grep", json!({"pattern": "("})).await;
    assert!(bad.is_error);
    assert!(bad.text.starts_with("Error: grep pattern rejected by ripgrep: rg: regex parse error:\n"), "{}", bad.text);
    let list = h.call(&agent, "grep", json!({"pattern": "a", "include": "*.ts,*.js"})).await;
    assert_eq!(list.text, "Error: invalid arguments: include must be one glob, not a comma-separated list (use {a,b} alternation instead)");
}

#[tokio::test]
async fn str_replace_editor_view_create_replace_insert() {
    let h = standard();
    h.write("f.txt", "one\ntwo\nthree");
    let agent = h.agent("s-editor").await;
    let path = format!("{}/f.txt", h.cwd());
    let view = h.call(&agent, "str_replace_editor", json!({"command": "view", "path": path})).await;
    assert_eq!(view.text, "Here's the content of {{cwd}}/f.txt with line numbers (which has a total of 3 lines):\n     1  one\n     2  two\n     3  three\n");
    let replaced = h.call(&agent, "str_replace_editor", json!({"command": "str_replace", "path": path, "old_str": "two", "new_str": "2"})).await;
    assert_eq!(replaced.text, "The file {{cwd}}/f.txt has been edited successfully.");
    let inserted = h.call(&agent, "str_replace_editor", json!({"command": "insert", "path": path, "insert_line": 0, "new_str": "zero"})).await;
    assert_eq!(inserted.text, "The file {{cwd}}/f.txt has been edited successfully.");
    assert_eq!(h.read("f.txt"), "zero\none\n2\nthree");
    let created = h.call(&agent, "str_replace_editor", json!({"command": "create", "path": format!("{}/g.txt", h.cwd()), "file_text": "g"})).await;
    assert_eq!(created.text, "New file created successfully at: {{cwd}}/g.txt");
    let again = h.call(&agent, "str_replace_editor", json!({"command": "create", "path": format!("{}/g.txt", h.cwd()), "file_text": "g"})).await;
    assert_eq!(again.text, "Error: File already exists at: {{cwd}}/g.txt. Cannot overwrite files using command `create`.");
    let relative = h.call(&agent, "str_replace_editor", json!({"command": "view", "path": "f.txt"})).await;
    assert_eq!(relative.text, "Error: invalid arguments: The path f.txt is not an absolute path, it should start with `/`. Maybe you meant /f.txt?");
    h.write("dup.txt", "x\ny\nx");
    h.call(&agent, "str_replace_editor", json!({"command": "view", "path": format!("{}/dup.txt", h.cwd())})).await;
    let dup = h.call(&agent, "str_replace_editor", json!({"command": "str_replace", "path": format!("{}/dup.txt", h.cwd()), "old_str": "x"})).await;
    assert_eq!(dup.text, "Error: No replacement was performed. Multiple occurrences of old_str `x` in lines [1, 3]. Please ensure it is unique");
    // tools.spec.ts: multiline ambiguity and a CRLF needle matched verbatim.
    h.write("amb.txt", "alpha\nbeta\nmiddle\nalpha\nbeta");
    h.call(&agent, "str_replace_editor", json!({"command": "view", "path": format!("{}/amb.txt", h.cwd())})).await;
    let multi = h.call(&agent, "str_replace_editor", json!({"command": "str_replace", "path": format!("{}/amb.txt", h.cwd()), "old_str": "alpha\nbeta", "new_str": "x"})).await;
    assert!(multi.text.contains("Multiple occurrences of old_str `alpha\nbeta` in lines [1, 4]"), "{}", multi.text);
    assert_eq!(h.read("amb.txt"), "alpha\nbeta\nmiddle\nalpha\nbeta");
    h.write("mixed.txt", "alpha\r\nbeta\nmiddle\nalpha\nbeta");
    h.call(&agent, "str_replace_editor", json!({"command": "view", "path": format!("{}/mixed.txt", h.cwd())})).await;
    let mixed = h.call(&agent, "str_replace_editor", json!({"command": "str_replace", "path": format!("{}/mixed.txt", h.cwd()), "old_str": "alpha\r\nbeta", "new_str": "replaced"})).await;
    assert!(!mixed.is_error, "{}", mixed.text);
    assert_eq!(h.read("mixed.txt"), "replaced\nmiddle\nalpha\nbeta");
    let null_new = h.call(&agent, "str_replace_editor", json!({"command": "str_replace", "path": format!("{}/mixed.txt", h.cwd()), "old_str": "middle", "new_str": null})).await;
    assert!(null_new.is_error);
    assert_eq!(null_new.text, "Error: invalid arguments: Parameter `new_str` must be omitted or contain a string for command: str_replace");
}

#[tokio::test]
async fn tool_definitions_match_the_captured_catalog() {
    set_rg_path(Some(RG.into()));
    let h = standard();
    assert_eq!(h.tool_names(), ["apply_patch", "edit", "glob", "grep", "read", "str_replace_editor", "write"]);
    let catalog: Value = serde_json::from_str(include_str!("../../../resources/sdk-cli-catalog.json")).unwrap();
    let tools = h.ctx.get::<Tools>("tools").unwrap().definitions();
    for definition in tools {
        let Some(captured) = catalog["tools"].get(&definition.name) else { continue };
        let mut expected = captured["parameters"].clone();
        // The capture ran with dsh-fs-sandbox mounted: drop its escalation fields.
        if let Some(properties) = expected["properties"].as_object_mut() {
            properties.remove("sandbox_permissions");
            properties.remove("justification");
        }
        assert_eq!(definition.parameters, expected, "{}", definition.name);
        if definition.name != "glob" {
            assert_eq!(Value::String(definition.description.clone()), captured["description"], "{}", definition.name);
        }
    }
}

#[test]
fn search_config_errors_follow_schemastery_and_the_original() {
    use super::search::SearchConfig;
    assert_eq!(SearchConfig::parse(&json!({})).unwrap_err(), "$.sampleOverCapGlobResults missing required value");
    assert_eq!(
        SearchConfig::parse(&json!({"sampleOverCapGlobResults": true, "graceMs": 0})).unwrap_err(),
        "tool-fs-search: graceMs must be a positive integer"
    );
    assert_eq!(
        SearchConfig::parse(&json!({"sampleOverCapGlobResults": "yes"})).unwrap_err(),
        "$.sampleOverCapGlobResults expected boolean but got yes"
    );
}

#[test]
fn glob_command_and_sampling_follow_the_original() {
    use super::search::{build_glob_command, sample_across_top_level, GlobInput};
    // Recorded with buildGlobCommand under Node.
    let argv = build_glob_command(&GlobInput { pattern: "src/lib/*.ts".into(), path: None });
    assert_eq!(&argv[..4], ["--files", "--glob=!**", "--glob={src,lib}/", "--glob=src/lib/*.ts"]);
    assert_eq!(argv.len(), 4 + 3 + 12);
    let plain = build_glob_command(&GlobInput { pattern: "*.ts".into(), path: Some("dir".into()) });
    assert_eq!(&plain[plain.len() - 2..], ["--", "dir"]);
    assert_eq!(plain[1], "--glob=*.ts");
    let all: Vec<String> = ["a/1", "a/2", "b/1", "c/1", "a/3"].iter().map(|s| s.to_string()).collect();
    let sample = sample_across_top_level(&all, 4, ".");
    assert_eq!(sample.items, ["a/1", "a/2", "b/1", "c/1"]);
    assert_eq!((sample.shown, sample.total), (3, 3));
}

#[test]
fn hunk_diffs_match_jsdiff_recordings() {
    // Recorded with computeHunkDiffs (tool-fs/src/diff.ts, jsdiff 9) under Node:
    // dsh-rust-port-checks/core-fs/node/diff.mts.
    let cases: [(&str, &str); 8] = [
        ("a\nb\nc\n", "a\nB\nc\n"),
        ("", "x\n"),
        ("x", ""),
        ("1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n", "1\nX\n3\n4\n5\n6\n7\n8\n9\n10\nY\n12\n"),
        ("a\r\nb\r\n", "a\r\nc\r\n"),
        ("no newline", "no newline\n"),
        ("same\n", "same\n"),
        ("p\nq\nr\ns\nt\nu\nv\nw\n", "q\nr\nINS\ns\nt\nu\nv\nw\nz\n"),
    ];
    let expected: Value = serde_json::from_str(r#"[[{"path":"/f","oldText":"a\nb\nc","newText":"a\nB\nc"}],[{"path":"/f","oldText":null,"newText":"x"}],[{"path":"/f","oldText":"x","newText":""}],[{"path":"/f","oldText":"1\n2\n3\n4\n5","newText":"1\nX\n3\n4\n5"},{"path":"/f","oldText":"8\n9\n10\n11\n12","newText":"8\n9\n10\nY\n12"}],[{"path":"/f","oldText":"a\r\nb\r","newText":"a\r\nc\r"}],[{"path":"/f","oldText":"no newline","newText":"no newline"}],[],[{"path":"/f","oldText":"p\nq\nr\ns\nt\nu\nv\nw","newText":"q\nr\nINS\ns\nt\nu\nv\nw\nz"}]]"#).unwrap();
    for (index, (before, after)) in cases.iter().enumerate() {
        let actual = super::diff::diffs_json(&super::diff::compute_hunk_diffs("/f", before, after));
        assert_eq!(actual, expected[index], "case {index}");
    }
}

#[test]
fn fs_patch_parse_and_apply_match_node_recordings() {
    // Recorded with parsePatch/applyHunks (packages/fs/fs-patch/src) under tsx:
    // dsh-rust-port-checks/core-fs/node/patch.mts. Covers the reused crate::fs_patch.
    use crate::fs_patch::{apply_hunks, parse_patch, PatchOperation};
    let units = |text: &str| text.encode_utf16().collect::<Vec<u16>>();
    let parses = [
        "*** Begin Patch\n*** Add File: a.txt\n+x\n*** End Patch",
        "*** Begin Patch\r\n*** Update File: a.txt\r\n*** Move to: b.txt\r\n@@ ctx\r\n a\r\n-b\r\n+c\r\n*** End of File\r\n*** End Patch\r\n",
        "<<'EOF'\n*** Begin Patch\n*** Delete File: d.txt\n*** End Patch\nEOF",
        "*** Begin Patch\n*** Frobnicate: a\n*** End Patch",
        "no header",
        "*** Begin Patch\n*** Update File: a.txt\n*** End Patch",
        "  *** Begin Patch\n*** Add File: x\n+1\n*** End Patch  ",
    ];
    let expected: Value = serde_json::from_str(r#"[[{"kind":"add","path":"a.txt","lineNumber":2,"content":"x\n"}],[{"kind":"update","path":"a.txt","lineNumber":2,"hunks":[{"lineNumber":4,"oldLines":["a","b"],"newLines":["a","c"],"isEndOfFile":true,"context":"ctx"}],"moveTo":"b.txt"}],[{"kind":"delete","path":"d.txt","lineNumber":3}],{"error":"Invalid patch at line 2: Expected an Add File, Delete File, or Update File header; added content must start with +"},{"error":"Invalid patch at line 1: Expected '*** Begin Patch'"},{"error":"Invalid patch at line 2: Update for 'a.txt' requires at least one hunk"},[{"kind":"add","path":"x","lineNumber":2,"content":"1\n"}],{"ok":true,"after":"one\ntwo\nTHREE\nfour\n"},{"ok":true,"after":"one\ntwo\nTHREE\nfour\n"},{"ok":false,"failure":{"hunkLineNumber":3,"stage":"context","searchStart":0,"pattern":["two"]}},{"ok":true,"after":"last\nmid\nLAST\n"}]"#).unwrap();
    let mut actual = Vec::new();
    for patch in parses {
        actual.push(match parse_patch(&units(patch)) {
            Ok(operations) => serde_json::to_value(&operations).unwrap(),
            Err(error) => json!({"error": String::from_utf16_lossy(&error.message().0)}),
        });
    }
    let hunks = |patch: &str| match parse_patch(&units(patch)).unwrap().remove(0) {
        PatchOperation::V2(update) => update.f_hunks,
        _ => unreachable!(),
    };
    let middle = hunks("*** Begin Patch\n*** Update File: f\n@@ two\n-three\n+THREE\n four\n*** End Patch");
    for before in ["one\ntwo\nthree\nfour\n", "one\ntwo\nthree  \nfour\n", "one\nzzz\n"] {
        actual.push(serde_json::to_value(apply_hunks(&units(before), &middle)).unwrap());
    }
    let eof = hunks("*** Begin Patch\n*** Update File: f\n@@\n-last\n+LAST\n*** End of File\n*** End Patch");
    actual.push(serde_json::to_value(apply_hunks(&units("last\nmid\nlast\n"), &eof)).unwrap());
    for (index, (got, want)) in actual.iter().zip(expected.as_array().unwrap()).enumerate() {
        assert_eq!(&super::schema::js_json(got.clone()), want, "case {index}");
    }
    assert_eq!(actual.len(), expected.as_array().unwrap().len());
}

#[tokio::test]
async fn observation_gate_follows_policy_spec() {
    // packages/fs/fs-observation-policy/tests/policy.spec.ts, on the gate itself.
    use super::observation::ObservedStateGate;
    use super::service::{FsActor, FsObservation, FsTarget, FsWriteIntent};
    let h = standard();
    let a = h.agent("s-owner-a").await;
    let b = h.agent("s-owner-b").await;
    let gate = ObservedStateGate::default();
    let target = FsTarget { target_key: "k:a.txt".into(), display_path: "a.txt".into() };
    let by = |agent: &AgentRef| FsActor { agent: Some(agent.clone()), call_id: None, tool_name: None };
    let nobody = FsActor { agent: None, call_id: None, tool_name: None };
    let present = |v: &str| FsObservation::Present(v.to_owned());

    assert_eq!(gate.write_intent(&target, &by(&a)), FsWriteIntent::CreateIfAbsent);
    assert_eq!(gate.write_intent(&target, &nobody), FsWriteIntent::CreateIfAbsent);
    let unread = gate.edit_intent(&target, &by(&a)).unwrap_err();
    assert_eq!((unread.code.as_str(), unread.message.as_str()), ("FS_NOT_OBSERVED", "edit requires reading \"a.txt\" first"));
    assert_eq!(gate.delete_intent(&target, &nobody).unwrap_err().message, "delete requires reading \"a.txt\" first");

    gate.observe(&target, &present("v0"), &nobody);
    assert_eq!(gate.edit_intent(&target, &by(&a)).unwrap_err().code.as_str(), "FS_NOT_OBSERVED");

    gate.observe(&target, &present("v7"), &by(&a));
    assert_eq!(gate.write_intent(&target, &by(&a)), FsWriteIntent::ReplaceIfVersion("v7".into()));
    assert_eq!(gate.edit_intent(&target, &by(&a)).unwrap(), "v7");
    // Owner A observing does not grant owner B.
    assert_eq!(gate.edit_intent(&target, &by(&b)).unwrap_err().code.as_str(), "FS_NOT_OBSERVED");
    gate.observe(&target, &present("v1"), &by(&b));
    assert_eq!(gate.edit_intent(&target, &by(&b)).unwrap(), "v1");
    assert_eq!(gate.edit_intent(&target, &by(&a)).unwrap(), "v7");

    gate.observe(&target, &FsObservation::Absent, &by(&a));
    assert_eq!(gate.write_intent(&target, &by(&a)), FsWriteIntent::CreateIfAbsent);
    let absent = gate.edit_intent(&target, &by(&a)).unwrap_err();
    assert_eq!((absent.code.as_str(), absent.message.as_str()), ("FS_NOT_FOUND", "cannot edit \"a.txt\": not found"));
    gate.observe(&target, &present("v2"), &by(&a));
    assert_eq!(gate.delete_intent(&target, &by(&a)).unwrap(), "v2");

    gate.clear();
    assert_eq!(gate.edit_intent(&target, &by(&a)).unwrap_err().code.as_str(), "FS_NOT_OBSERVED");
}
