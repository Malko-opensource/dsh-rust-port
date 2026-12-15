//! `@deepseek-ai/dsh-tool-present` (packages/deliverables/tool-present):
//! the `present` tool, which declares existing regular files as final
//! deliverables, and the `deliverables/presented` event its successful
//! final result records in the calling Session.
//!
//! The open-turn check reads the caller's `TurnBoundary`, folded from its
//! committed events (what `ctx.agents.turnBoundaryOf(session)` serves).
//! A delivery is recorded by the `tools/result` listener of the plugin
//! instance whose tool body ran, only when the final result is a success
//! (post-execute may still block it).
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::TurnBoundary;
use crate::plugin_host::registries::tools::{
    ToolDefinition, ToolErrorInfo, ToolExecution, TOOL_ABORTED, ToolHandler, ToolInvocation, ToolOutcome, Tools, ToolsResult,
};
use crate::plugin_host::registries::working_directory::working_directory;
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::fs::service::{FileType, FsError, FsErrorCode, FsService, PathType};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub const PACKAGE: &str = "@deepseek-ai/dsh-tool-present";
/// Stable Loader identity.
pub const NAME: &str = "tool-present";
pub const TOOL: &str = "present";

const DESCRIPTION: &str = concat!(
    "Declare existing files as final deliverables for the user. ",
    "Hosts may show presented files only after your turn ends, so call it once the files are final. ",
    "If the user needs to review files earlier, such as before a tool call that waits for their answer, link them in your message instead. ",
    "Use it when the user needs a separate file, especially Office documents, spreadsheets, and slide decks; ",
    "prefer your final response when that suffices. The user opens the current files; their contents are not copied.",
);

/// The projected parameter schema (snapshots/sdk/desktop-context/tool-schemas.expected.json).
pub fn parameters() -> Value {
    json!({
        "type": "object",
        "properties": {
            "files": {
                "type": "array",
                "description": "Usually the 1-2 most important deliverables; at most 4 per call.",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "properties": {
                        "path": {"type": "string", "description": "Path of an existing regular file. Relative paths use the Session working directory."},
                        "description": {"type": "string", "description": "Brief description for the user."},
                    },
                    "required": ["path"],
                },
            },
        },
        "required": ["files"],
    })
}

pub fn definition() -> ToolDefinition {
    ToolDefinition {
        name: TOOL.into(),
        description: DESCRIPTION.into(),
        parameters: parameters(),
        defer_loading: false,
    }
}

/// `Config.maxFiles` (default 8); a positive safe integer.
pub fn max_files(config: &Value) -> Result<u64, String> {
    let raw = match config.get("maxFiles") {
        None | Some(Value::Null) => return Ok(8),
        Some(value) => value,
    };
    let value = raw.as_f64().filter(|n| {
        n.is_finite() && n.fract() == 0.0 && *n >= 1.0 && *n <= 9_007_199_254_740_991.0
    });
    match (raw, value) {
        (Value::Number(_), Some(n)) => Ok(n as u64),
        (Value::Number(_), None) => Err("present requires a positive integer maxFiles".into()),
        // Schemastery `z.number()` rejects a non-number before apply runs.
        _ => Err(format!(
            "$.maxFiles expected number but got {}",
            match raw {
                Value::String(text) => text.clone(),
                other => other.to_string(),
            }
        )),
    }
}

fn failure(message: impl Into<String>, name: &str, code: &str) -> ToolOutcome {
    ToolOutcome::failure(
        message,
        Some(ToolErrorInfo { name: name.into(), code: code.into(), reason: None }),
    )
}

fn args_failure(violations: &[String]) -> ToolOutcome {
    failure(format!("invalid arguments: {}", violations.join("; ")), "ToolArgsError", "INVALID_ARGS")
}

fn context_unavailable(message: &str) -> ToolOutcome {
    failure(message, "ToolContextUnavailableError", "TOOL_CONTEXT_UNAVAILABLE")
}

fn fs_failure(error: FsError) -> ToolOutcome {
    match error.foreign {
        Some(foreign) if foreign.code.is_empty() => ToolOutcome::failure(error.message, None),
        Some(foreign) => failure(error.message, foreign.name, foreign.code),
        None => failure(error.message, "FsError", error.code.as_str()),
    }
}

/// One accepted delivery awaiting its final result.
struct Delivery {
    agent: AgentRef,
    turn: u64,
    files: Vec<Value>,
}

type Pending = Arc<Mutex<HashMap<(String, String), Delivery>>>;

struct Present {
    ctx: Context,
    max_files: u64,
    pending: Pending,
}

impl Present {
    async fn run(&self, call: &ToolInvocation) -> Result<(u64, Vec<Value>), ToolOutcome> {
        let agent = &call.agent;
        let violations = crate::plugins::fs::schema::validate(&parameters(), &call.arguments, "");
        if !violations.is_empty() {
            return Err(args_failure(&violations));
        }
        let mut boundary = TurnBoundary::default();
        for event in agent.snapshot_events(0, None) {
            boundary.apply(&event);
        }
        if boundary.open_turn_start_seq.is_none() {
            return Err(context_unavailable("present requires an open turn"));
        }
        let requested = call.arguments["files"].as_array().cloned().unwrap_or_default();
        if requested.is_empty() || requested.len() as u64 > self.max_files {
            return Err(args_failure(&[format!("present accepts 1 to {} files", self.max_files)]));
        }
        let directory = working_directory(&self.ctx)
            .ok_or_else(|| ToolOutcome::failure("the workingDirectory service is unavailable", None))?;
        let cwd = directory
            .ensure(agent, Some(call.signal.clone()))
            .await
            .map_err(|error| ToolOutcome::failure(error, None))?;
        let fs = self
            .ctx
            .get::<FsService>("fs")
            .ok_or_else(|| ToolOutcome::failure("the fs service is unavailable", None))?;
        let signal = Some(&call.signal);
        let mut files = Vec::with_capacity(requested.len());
        for file in requested {
            let path = file["path"].as_str().unwrap_or_default();
            if crate::plugins::fs::schema::js_trim(path).is_empty() {
                return Err(args_failure(&["present requires a non-empty file path".into()]));
            }
            let not_regular = || {
                fs_failure(FsError::new(
                    format!("Cannot present {path}: not a regular file"),
                    FsErrorCode::NotRegularFile,
                ))
            };
            let entry = fs.lstat(path, Some(&cwd), signal).map_err(fs_failure)?;
            if entry.is_some_and(|entry| entry.path_type != PathType::File) {
                return Err(not_regular());
            }
            let target = fs.resolve(path, Some(&cwd), signal).map_err(fs_failure)?;
            let Some(info) = fs.stat(&target, signal).map_err(fs_failure)? else {
                return Err(fs_failure(FsError::new(
                    format!("Cannot present {path}: file not found. Check the path, create the file if needed, and retry."),
                    FsErrorCode::NotFound,
                )));
            };
            if info.file_type != FileType::File {
                return Err(not_regular());
            }
            // `{ ...file, path }`: the declared fields in their order, with
            // `path` replaced by the process path.
            let mut presented: Map<String, Value> = file.as_object().cloned().unwrap_or_default();
            presented.insert("path".into(), Value::String(fs.process_path(&target)));
            files.push(Value::Object(presented));
        }
        if *call.signal.borrow() {
            return Err(ToolOutcome::failure("This operation was aborted", None));
        }
        Ok((boundary.last_turn, files))
    }
}

/// `output.schema` as `defineTool` normalizes it (recorded from the original:
/// record/output-schemas.ts in the core-replay check crate).
pub fn output_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "turn": {"type": "integer"},
            "files": {
                "type": "array",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "properties": {"path": {"type": "string"}, "description": {"type": "string"}},
                    "required": ["path"],
                },
            },
        },
        "required": ["turn", "files"],
    })
}

impl ToolHandler for Present {
    /// `ToolDefinition.output.schema`: the program SDK types `present` with it.
    fn output_schema(&self) -> Option<Value> {
        Some(output_schema())
    }

    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let this = Present {
            ctx: self.ctx.clone(),
            max_files: self.max_files,
            pending: self.pending.clone(),
        };
        Box::pin(async move {
            match this.run(&call).await {
                // A throw after cancellation is the pipeline's aborted result.
                Err(outcome) if *call.signal.borrow() => {
                    let message = outcome.error.map(|error| error.message).unwrap_or_default();
                    failure(message, "AbortError", TOOL_ABORTED)
                }
                Err(outcome) => outcome,
                Ok((turn, files)) => {
                    let text = files
                        .iter()
                        .map(|file| format!("Presented {}", file["path"].as_str().unwrap_or_default()))
                        .collect::<Vec<_>>()
                        .join("\n");
                    let value = json!({"turn": turn, "files": files});
                    this.pending.lock().unwrap().insert(
                        (call.agent.id(), call.call_id.clone()),
                        Delivery { agent: call.agent.clone(), turn, files },
                    );
                    ToolOutcome::success(vec![json!({"type": "text", "text": text})], value)
                }
            }
        })
    }
}

/// `apply(ctx, config)`.
pub fn apply(ctx: &Context, config: Value) -> Result<(), String> {
    let max_files = max_files(&config)?;
    let tools = ctx.get::<Tools>("tools").ok_or("the tools service is unavailable")?;
    let pending: Pending = Arc::default();
    tools.register(
        ctx,
        definition(),
        Some(Arc::new(Present { ctx: ctx.clone(), max_files, pending: pending.clone() })),
    )?;
    let warn = ctx.clone();
    ctx.on::<ToolsResult>(Arc::new(move |exec: &ToolExecution, result: &ToolOutcome| {
        let Some(agent) = exec.agent.as_ref() else { return };
        let delivery = pending.lock().unwrap().remove(&(agent.id(), exec.call_id.clone()));
        let Some(delivery) = delivery else { return };
        if result.is_error {
            return;
        }
        let data = json!({"turn": delivery.turn, "callId": exec.call_id, "files": delivery.files});
        // An observer failure is logged and the call keeps its result, as the
        // original pipeline's `tools/result` dispatch does (core/tools
        // pipeline.ts:495).
        if let Err(error) = delivery.agent.append("deliverables/presented", data, None, false) {
            warn.warn(format!(
                "tool \"{}\" ({}): tools/result observer failed: {error}",
                exec.name, exec.call_id
            ));
        }
    }))?;
    Ok(())
}

struct ToolPresent;

impl Plugin for ToolPresent {
    fn name(&self) -> &str {
        NAME
    }
    fn inject(&self) -> Inject {
        Inject::required(&["tools", "fs", "agents", "workingDirectory"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        apply(ctx, config)
    }
}

pub fn plugin() -> Arc<dyn Plugin> {
    Arc::new(ToolPresent)
}

#[cfg(test)]
mod tests {
    //! packages/deliverables/tool-present/tests/present.spec.ts
    use super::*;
    use crate::plugin_host::context::Scope;
    use crate::plugin_host::registries::tools::{PostToolDecision, ToolsPostExecute, PostExecute};
    use crate::plugin_host::events::Next;
    use crate::plugin_host::{FiberState, Root, RootFacts};
    use crate::plugins::agent_loop::{Agent, Agents};
    use std::path::PathBuf;
    use tokio::sync::watch;

    struct Harness {
        ctx: Context,
        fiber: Arc<crate::plugin_host::Fiber>,
        dir: tempfile::TempDir,
    }

    fn package(name: &str) -> Arc<dyn Plugin> {
        crate::plugins::core::plugin(name)
            .or_else(|| crate::plugins::agent_loop::plugin(name))
            .or_else(|| crate::plugins::session_persistence_jsonl::plugin(name))
            .or_else(|| crate::plugins::fs::plugin(name))
            .or_else(|| crate::plugins::interim::plugin(name))
            .unwrap_or_else(|| panic!("no plugin {name}"))
    }

    fn mount(ctx: &Context, plugin: Arc<dyn Plugin>, config: Value) -> Arc<crate::plugin_host::Fiber> {
        let fiber = ctx.plugin(plugin, config, Scope::default()).unwrap();
        assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
        fiber
    }

    fn setup() -> Harness {
        let dir = tempfile::Builder::new()
            .prefix("present-")
            .tempdir_in(crate::plugins::fs::test_scratch())
            .unwrap();
        let ctx = Root::new(RootFacts {
            home: dir.path().to_path_buf(),
            cwd: dir.path().to_string_lossy().into_owned(),
            env: HashMap::new(),
            platform: if cfg!(windows) { "win32" } else if cfg!(target_os = "macos") { "darwin" } else { "linux" },
            resolve_package: Box::new(|_| None),
        });
        let sessions = dir.path().join("sessions").to_string_lossy().into_owned();
        mount(&ctx, package("@deepseek-ai/dsh-session-persistence-jsonl"), json!({"root": sessions, "compression": "none"}));
        for name in ["@deepseek-ai/dsh-llm", "@deepseek-ai/dsh-agent", "@deepseek-ai/dsh-agent-loop", "@deepseek-ai/dsh-system-prompt", "@deepseek-ai/dsh-tools", "@deepseek-ai/dsh-fs-local", "@deepseek-ai/dsh-working-directory"] {
            mount(&ctx, package(name), json!({}));
        }
        let fiber = mount(&ctx, plugin(), json!({"maxFiles": 2}));
        std::fs::create_dir_all(dir.path().join("ws")).unwrap();
        Harness { ctx, fiber, dir }
    }

    impl Harness {
        fn root(&self) -> PathBuf {
            dunce::canonicalize(self.dir.path().join("ws")).unwrap()
        }
        async fn owner(&self, id: &str) -> Arc<Agent> {
            let agents = self.ctx.get::<Agents>("agents").unwrap();
            let agent = agents.create(id, &self.root().to_string_lossy(), "mock", "mock").await.unwrap();
            AgentHandle::append(&*agent, "turn/start", json!({"turn": 1}), None, false).unwrap();
            agent
        }
        /// One call through the tools registry; the recorded `tool/result` data.
        async fn execute(&self, agent: &AgentRef, files: Value) -> Value {
            let tools = self.ctx.get::<Tools>("tools").unwrap();
            let (_tx, signal) = watch::channel(false);
            let id = format!("call-{}", uuid::Uuid::new_v4());
            let arguments = Value::String(json!({"files": files}).to_string());
            tools
                .execute(agent, 1, 1, &[json!({"id": id, "name": TOOL, "arguments": arguments})], &signal)
                .await
                .unwrap();
            events(agent).into_iter().rev().find(|event| event["type"] == "tool/result").unwrap()["data"].clone()
        }
    }

    use crate::plugin_host::registries::AgentHandle;

    fn events(agent: &AgentRef) -> Vec<Value> {
        agent.snapshot_events(0, None).iter().map(|event| (**event).clone()).collect()
    }

    fn deliveries(agent: &AgentRef) -> Vec<Value> {
        events(agent).into_iter().filter(|event| event["type"] == "deliverables/presented").collect()
    }

    fn is_error(result: &Value) -> bool {
        result["message"]["isError"].as_bool().unwrap()
    }

    fn real(path: PathBuf) -> String {
        dunce::canonicalize(path).unwrap().to_string_lossy().into_owned()
    }

    #[tokio::test]
    async fn declares_binary_files_without_reading_contents_and_records_one_delivery() {
        let h = setup();
        let owner: AgentRef = h.owner("present-owner-1").await;
        std::fs::write(h.root().join("报告.docx"), [80u8, 75, 0, 255]).unwrap();
        let result = h.execute(&owner, json!([{"path": "报告.docx", "description": "Report"}])).await;
        assert!(!is_error(&result), "{result}");
        let expected = json!([{"path": real(h.root().join("报告.docx")), "description": "Report"}]);
        let recorded = deliveries(&owner);
        assert_eq!(recorded.len(), 1);
        assert_eq!(recorded[0]["data"]["files"], expected);
        assert_eq!(recorded[0]["data"]["turn"], json!(1));
        assert_eq!(
            result["message"]["content"][0]["text"],
            json!(format!("Presented {}", real(h.root().join("报告.docx"))))
        );
        assert!(h.ctx.get_any("attachments").is_none());
        h.fiber.stop(&h.ctx);
        assert!(!h.ctx.get::<Tools>("tools").unwrap().definitions().iter().any(|d| d.name == TOOL));
    }

    #[tokio::test]
    async fn ignores_a_different_present_definition_in_the_calling_agent_scope() {
        struct Replacement;
        impl ToolHandler for Replacement {
            fn execute(&self, _call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
                Box::pin(async { ToolOutcome::success(vec![], json!({"turn": 1, "files": []})) })
            }
        }
        let h = setup();
        let owner = h.owner("present-owner-2").await;
        let tools = h.ctx.get::<Tools>("tools").unwrap();
        tools.register(&owner.context(), definition(), Some(Arc::new(Replacement))).unwrap();
        let owner: AgentRef = owner;
        let result = h.execute(&owner, json!([])).await;
        assert!(!is_error(&result));
        assert!(deliveries(&owner).is_empty());
    }

    #[tokio::test]
    async fn records_once_when_ancestor_and_agent_scopes_both_mount_present() {
        let h = setup();
        let owner = h.owner("present-owner-3").await;
        mount(&owner.context(), plugin(), json!({"maxFiles": 2}));
        let owner: AgentRef = owner;
        std::fs::write(h.root().join("a"), "a").unwrap();
        assert!(!is_error(&h.execute(&owner, json!([{"path": "a"}])).await));
        let recorded = deliveries(&owner);
        assert_eq!(recorded.len(), 1);
        assert_eq!(recorded[0]["data"]["files"][0]["path"], json!(real(h.root().join("a"))));
    }

    #[tokio::test]
    async fn does_not_publish_deliveries_after_post_execute_blocks_a_successful_declaration() {
        let h = setup();
        let owner: AgentRef = h.owner("present-owner-4").await;
        std::fs::write(h.root().join("a"), "a").unwrap();
        h.ctx
            .on::<ToolsPostExecute>(Arc::new(|_input: Arc<PostExecute>, next: Next<PostToolDecision>| {
                Box::pin(async move {
                    next().await?;
                    Ok(PostToolDecision::Block {
                        feedback: vec![json!({"type": "text", "text": "blocked"})],
                        info: None,
                        additional_contexts: vec![],
                    })
                })
            }))
            .unwrap();
        assert!(is_error(&h.execute(&owner, json!([{"path": "a"}])).await));
        assert!(deliveries(&owner).is_empty());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn rejects_missing_non_file_empty_and_excessive_inputs() {
        let h = setup();
        let owner: AgentRef = h.owner("present-owner-5").await;
        std::fs::write(h.root().join("large"), "four").unwrap();
        std::os::unix::fs::symlink(std::env::temp_dir(), h.root().join("outside")).unwrap();
        let invalid_args = json!({"name": "ToolArgsError", "code": "INVALID_ARGS"});
        let not_regular = json!({"name": "FsError", "code": "FS_NOT_REGULAR_FILE"});
        for (files, info) in [
            (json!([]), invalid_args.clone()),
            (json!([{"path": ""}]), invalid_args.clone()),
            (json!([{"path": "missing"}]), json!({"name": "FsError", "code": "FS_NOT_FOUND"})),
            (json!([{"path": "."}]), not_regular.clone()),
            (json!([{"path": "outside"}]), not_regular.clone()),
            (json!([{"path": "large"}, {"path": "large"}, {"path": "large"}]), invalid_args.clone()),
            // defineTool's schema validation (projected parameters).
            (json!([{"path": 1}]), invalid_args.clone()),
        ] {
            let result = h.execute(&owner, files.clone()).await;
            assert!(is_error(&result), "{files}");
            assert_eq!(result["error"], info, "{files}");
        }
        let missing = h.execute(&owner, json!([{"path": "missing"}])).await;
        assert_eq!(
            missing["message"]["content"][0]["text"],
            json!("Error: Cannot present missing: file not found. Check the path, create the file if needed, and retry.")
        );
        let excessive = h.execute(&owner, json!([{"path": "large"}, {"path": "large"}, {"path": "large"}])).await;
        assert_eq!(
            excessive["message"]["content"][0]["text"],
            json!("Error: invalid arguments: present accepts 1 to 2 files")
        );
        assert!(deliveries(&owner).is_empty());
    }

    #[test]
    fn validates_deployment_limits_before_registering_the_tool() {
        for config in [json!({"maxFiles": 0}), json!({"maxFiles": 1.5}), json!({"maxFiles": -3})] {
            assert_eq!(max_files(&config).unwrap_err(), "present requires a positive integer maxFiles");
        }
        assert_eq!(max_files(&json!({})).unwrap(), 8);
        // Recorded from the original's `Config` (schemastery): null takes the
        // default; a non-number is rejected.
        assert_eq!(max_files(&json!({"maxFiles": null})).unwrap(), 8);
        assert_eq!(max_files(&json!({"maxFiles": "3"})).unwrap_err(), "$.maxFiles expected number but got 3");
        assert_eq!(max_files(&json!({"maxFiles": 3})).unwrap(), 3);
    }

    #[tokio::test]
    async fn requires_an_open_turn() {
        let h = setup();
        let owner: AgentRef = h.owner("present-owner-6").await;
        owner.append("turn/end", json!({"turn": 1, "reason": {"kind": "completed"}}), None, false).unwrap();
        let closed = h.execute(&owner, json!([{"path": "a"}])).await;
        assert!(is_error(&closed));
        assert_eq!(closed["error"], json!({"name": "ToolContextUnavailableError", "code": "TOOL_CONTEXT_UNAVAILABLE"}));
    }

    #[tokio::test]
    async fn declares_readable_files_outside_the_session_directory() {
        let h = setup();
        let owner: AgentRef = h.owner("present-owner-7").await;
        let outside = h.dir.path().join("external");
        std::fs::create_dir_all(&outside).unwrap();
        let file = outside.join("report.txt");
        std::fs::write(&file, "external report").unwrap();
        let relative = format!("..{}external{}report.txt", std::path::MAIN_SEPARATOR, std::path::MAIN_SEPARATOR);
        let result = h.execute(&owner, json!([{"path": file.to_string_lossy()}, {"path": relative}])).await;
        assert!(!is_error(&result), "{result}");
        assert_eq!(
            deliveries(&owner)[0]["data"]["files"],
            json!([{"path": real(file.clone())}, {"path": real(file)}])
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn refuses_a_final_symlink_to_an_ordinary_file() {
        let h = setup();
        let owner: AgentRef = h.owner("present-owner-8").await;
        std::fs::write(h.root().join("source"), "source").unwrap();
        std::os::unix::fs::symlink(h.root().join("source"), h.root().join("link")).unwrap();
        let result = h.execute(&owner, json!([{"path": "link"}])).await;
        assert!(is_error(&result));
        assert_eq!(result["error"], json!({"name": "FsError", "code": "FS_NOT_REGULAR_FILE"}));
    }

    #[test]
    fn the_definition_matches_the_recorded_schema() {
        let definition = definition();
        assert_eq!(definition.name, "present");
        assert!(definition.description.starts_with("Declare existing files as final deliverables for the user. Hosts may show"));
        assert_eq!(definition.parameters["required"], json!(["files"]));
    }

    /// The output schema is the original's (recorded with
    /// record/output-schemas.ts) and renders the run_code SDK member of the
    /// recorded snapshots/sdk/desktop-ptc-context system prompt.
    #[tokio::test]
    async fn the_output_schema_matches_the_recorded_one_and_its_program_typing() {
        let recorded: Value = serde_json::from_str(include_str!("testdata/output-schemas.json")).unwrap();
        assert_eq!(output_schema(), recorded["present"]);
        // The registered handler declares it (the program SDK reads it from the entry).
        let h = setup();
        let entry = h.ctx.get::<Tools>("tools").unwrap().entry_for(TOOL, None).unwrap().unwrap();
        assert_eq!(entry.handler.unwrap().output_schema(), Some(output_schema()));
        assert_eq!(
            crate::plugins::ptc::registry::ts_types::json_schema_to_ts(&output_schema(), 1),
            "{\n    turn: number;\n    files: {\n      path: string;\n      description?: string;\n    }[];\n  }"
        );
    }
}
