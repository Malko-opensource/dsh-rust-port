//! packages/boot/plugin-manager/src/tools.ts: the `plugin_manager` agent
//! tool (`@deepseek-ai/dsh-plugin-manager/tools`), over the same service as
//! the clients. Its definition (description and parameter schema) is the
//! original's, recorded from `defineTool` in `tools-definition.json`.
use super::failure::Failure;
use super::service::PluginManager;
use super::service_ops::InstallOptions;
use crate::plugin_host::registries::tools::{ToolDefinition, ToolErrorInfo, ToolHandler, ToolInvocation, ToolOutcome, Tools};
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::permissions::sandbox::{approve_escalation, EscalationApproval, EscalationFailure, EscalationRequest};
use crate::plugins::permissions::sandbox_policy::SandboxPolicyService;
use crate::plugins::permissions::user_approval::ApprovalService;
use serde_json::{json, Map, Value};
use std::sync::Arc;

const DEFINITION: &str = include_str!("tools-definition.json");

/// The recorded definition.
pub fn definition() -> ToolDefinition {
    let value: Value = serde_json::from_str(DEFINITION).expect("tool definition");
    ToolDefinition {
        name: value["name"].as_str().unwrap_or_default().to_owned(),
        description: value["description"].as_str().unwrap_or_default().to_owned(),
        parameters: value["parameters"].clone(),
        defer_loading: false,
    }
}

fn error_step(code: &str) -> &'static str {
    match code {
        "management-required" => "This entry belongs to plugin management itself and cannot be changed.",
        "unaddressable" => "This entry has no unique profile patch target; tell the user to edit the profile patch file directly.",
        "unknown-plugin" => "Call list_plugins and retry with an exact entryId.",
        "invalid-spec" => "Retry with an npm package name, a git URL, a tarball URL, or an absolute local directory.",
        "already-installed" => "The package is already installed. To reload its files after an in-place change, call set_plugin with enabled true on its entry from list_plugins; to install another version, call remove_bundle first, then install_bundle again.",
        "ambiguous-install" => "The dependency change named no single package; call list_bundles to see what was installed.",
        "not-bundle" => "The package declares no dsh.bundle and cannot be managed as a plugin; install a DSH plugin bundle instead.",
        "not-removable" => "Call list_bundles; only bundles marked removable can be removed.",
        "stop-profile" => "This profile runs without HMR; tell the user to stop DSH and run `dsh plugin --profile <profile> remove <bundle>`.",
        "bundle-in-use" => "Call list_plugins, disable the entries from other layers that still use this bundle, then retry.",
        "stale-approval" => "Call install_bundle again without approvedBuilds to read the current pendingBuilds.",
        "incompatible-version" => "Install a version compatible with the running DSH. A version exemption needs the user's explicit acceptance of crash and data-loss risk.",
        "unsupported-platform" => "This bundle cannot run on the current Host platform; ask the user to use a supported Host.",
        "unexpected-package" => "The source installed another package or version than requested and was rolled back; report this to the user.",
        _ => "Report the diagnostic to the user; retry only after its cause is addressed.",
    }
}

fn failure_step(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "pnpm-missing" => "pnpm is not available to DSH; tell the user to install pnpm.",
        "timeout" => "Retry, or retry with another registry.",
        "not-found" => "Check the package name and version with the user, then retry.",
        "no-matching-version" => "Retry with a published version.",
        "network" => "Retry later or pass another registry.",
        "disk-full" => "Tell the user to free disk space, then retry.",
        "permission" => "Tell the user DSH cannot write the profile directory; retry after they fix its permissions.",
        "build-blocked" => "Ask the user whether to allow the install scripts of the packages in pendingBuilds; if they approve, retry with approvedBuilds.",
        _ => return None,
    })
}

fn restart_step(reason: &str) -> &'static str {
    match reason {
        "no-hmr" => "this profile applies changes only at startup",
        "package-moved" => "an installed package now resolves to another directory, or the change replaces a package the DSH installation provides; remove a package before installing it from another location",
        "host-module" => "the change reaches modules DSH itself loaded",
        "unmanaged-plugin" => "the change reaches a plugin running outside the plugin list",
        _ => "DSH could not compare loaded plugins with their files",
    }
}

/// `withNextStep(result)`.
pub fn with_next_step(mut result: Map<String, Value>) -> Map<String, Value> {
    let step = match result.get("application").and_then(Value::as_str) {
        Some("cancelled") => "The installation was cancelled and its files restored; nothing changed.".to_owned(),
        Some("overridden") => "Saved, but a higher-priority layer such as the agent preset overrides it; tell the user it is not in effect.".to_owned(),
        Some("restart-required") => {
            let reason = result.get("restartReason").and_then(Value::as_str).map(|r| format!(": {}", restart_step(r))).unwrap_or_default();
            format!("Tell the user to restart DSH to apply this change{reason}.")
        }
        Some("failed") => {
            let code = result.get("error").and_then(|e| e.get("code")).and_then(Value::as_str).unwrap_or("operation-error");
            let kind = if code == "operation-error" { result.get("packageResult").and_then(|p| p.get("kind")).and_then(Value::as_str) } else { None };
            kind.and_then(failure_step).unwrap_or_else(|| error_step(code)).to_owned()
        }
        _ => return result,
    };
    result.insert("nextStep".into(), json!(step));
    result
}

fn args_error(violation: &str) -> ToolOutcome {
    ToolOutcome::failure(
        format!("invalid arguments: {violation}"),
        Some(ToolErrorInfo { name: "ToolArgsError".into(), code: "INVALID_ARGS".into(), reason: None }),
    )
}

fn failure_outcome(error: Failure) -> ToolOutcome {
    match error {
        Failure::Manager { code, message } => {
            ToolOutcome::failure(message, Some(ToolErrorInfo { name: "PluginManagerError".into(), code: code.into(), reason: None }))
        }
        other => ToolOutcome::failure(other.message(), None),
    }
}

/// Validate the call's arguments against the recorded schema.
fn checked(arguments: &Value) -> Result<Value, ToolOutcome> {
    let args = super::args::parse_arguments(arguments);
    let violations = super::args::validate(&definition().parameters, &args, "");
    if violations.is_empty() {
        Ok(args)
    } else {
        Err(args_error(&violations.join("; ")))
    }
}

struct Handler {
    ctx: Context,
}

impl Handler {
    async fn run(ctx: Context, call: ToolInvocation) -> ToolOutcome {
        let args = match checked(&call.arguments) {
            Ok(args) => args,
            Err(outcome) => return outcome,
        };
        let Some(manager) = ctx.get::<super::remote::ManagerService>("pluginManager").map(|s| s.0.clone()) else {
            return ToolOutcome::failure("the pluginManager service is unavailable", None);
        };
        let Some(policy) = ctx.get::<SandboxPolicyService>("sandboxPolicy") else {
            return ToolOutcome::failure("the sandboxPolicy service is unavailable", None);
        };
        let resolved = match policy.resolve(Some(&call.agent), None) {
            Ok(resolved) => resolved,
            Err(error) => return ToolOutcome::failure(error.message.clone(), Some(ToolErrorInfo { name: error.name.into(), code: error.code.into(), reason: None })),
        };
        let approved = approve_escalation(
            EscalationRequest {
                requested_mode: "danger-full-access".into(),
                justification: format!(
                    "plugin_manager {}. Profile changes persist across sessions; installed Host code runs outside the workspace sandbox.",
                    serde_json::to_string(&args).unwrap_or_default()
                ),
                effective_mode: resolved.mode,
                subject: "plugin management operation".into(),
            },
            EscalationApproval {
                approver: ctx.get::<ApprovalService>("approval"),
                agent: Some(call.agent.clone()),
                call_id: call.call_id.clone(),
                tool_name: "plugin_manager".into(),
                signal: Some(call.signal.clone()),
            },
        )
        .await;
        match approved {
            Ok(_) => {}
            Err(EscalationFailure::Refused(error)) => {
                return ToolOutcome::failure(error.message.clone(), Some(ToolErrorInfo { name: error.name.into(), code: error.code.into(), reason: None }))
            }
            Err(EscalationFailure::Aborted) => {
                return ToolOutcome::failure("This operation was aborted", Some(ToolErrorInfo { name: "AbortError".into(), code: crate::plugin_host::registries::tools::TOOL_ABORTED.into(), reason: None }))
            }
            Err(EscalationFailure::Approval(message)) => return ToolOutcome::failure(message, None),
        }
        if *call.signal.borrow() {
            return ToolOutcome::failure("This operation was aborted", Some(ToolErrorInfo { name: "AbortError".into(), code: crate::plugin_host::registries::tools::TOOL_ABORTED.into(), reason: None }));
        }
        match execute(&manager, &args).await {
            Ok(text) => ToolOutcome::success(vec![json!({"type": "text", "text": text})], Value::String(text)),
            Err(outcome) => outcome,
        }
    }
}

fn change_text(result: Result<Map<String, Value>, Failure>) -> Result<String, ToolOutcome> {
    let result = result.map_err(failure_outcome)?;
    Ok(Value::Object(with_next_step(result)).to_string())
}

/// The tool body after approval.
pub async fn execute(manager: &Arc<PluginManager>, args: &Value) -> Result<String, ToolOutcome> {
    let target = args.get("target").and_then(Value::as_str);
    let enabled = args.get("enabled").and_then(Value::as_bool);
    match args["action"].as_str().unwrap_or_default() {
        "list_version_exemptions" => {
            let runtime = super::profile::runtime_version().map_err(|e| ToolOutcome::failure(e, None))?;
            let mut out = Map::new();
            out.insert("runtimeVersion".into(), json!(runtime));
            if let Value::Object(read) = manager.list_version_exemptions() {
                out.extend(read);
            }
            Ok(Value::Object(out).to_string())
        }
        "set_version_exemption" => {
            let runtime = args.get("runtimeVersion").and_then(Value::as_str);
            let (Some(target), Some(runtime), Some(enabled)) = (target, runtime, enabled) else {
                return Err(args_error("target package-name@version, runtimeVersion, and enabled are required"));
            };
            let accept = args.get("acceptRisk").and_then(Value::as_bool) == Some(true);
            change_text(manager.set_version_exemption(target, runtime, enabled, accept).await)
        }
        action @ ("list_plugins" | "list_bundles") => {
            let offset = args.get("offset").and_then(Value::as_f64).unwrap_or(0.0);
            let limit = args.get("limit").and_then(Value::as_f64).unwrap_or(25.0);
            if offset.fract() != 0.0 || offset < 0.0 || limit.fract() != 0.0 || !(1.0..=100.0).contains(&limit) {
                return Err(args_error("offset must be a non-negative integer and limit must be an integer from 1 to 100"));
            }
            let rows = if action == "list_plugins" { manager.list_plugins().await } else { manager.list_bundles() }.map_err(failure_outcome)?;
            let (offset, limit) = (offset as usize, limit as usize);
            let entries: Vec<Value> = rows
                .iter()
                .skip(offset)
                .take(limit)
                .map(|row| {
                    let mut row = row.as_object().cloned().unwrap_or_default();
                    row.shift_remove("meta");
                    if row.contains_key("rows") {
                        row.shift_remove("update");
                        row.shift_remove("listedByDefault");
                        if let Some(Value::Array(declared)) = row.get_mut("rows") {
                            for declared in declared.iter_mut() {
                                if let Some(object) = declared.as_object_mut() {
                                    object.shift_remove("meta");
                                }
                            }
                        }
                    }
                    Value::Object(row)
                })
                .collect();
            let next = offset + entries.len();
            Ok(json!({"entries": entries, "total": rows.len(), "nextOffset": if next < rows.len() { json!(next) } else { Value::Null }}).to_string())
        }
        action @ ("set_plugin" | "set_bundle") => {
            let (Some(target), Some(enabled)) = (target, enabled) else { return Err(args_error("target and enabled are required")) };
            change_text(if action == "set_plugin" { manager.set_plugin_enabled(target, enabled).await } else { manager.set_bundle_enabled(target, enabled).await })
        }
        "install_bundle" => {
            let Some(target) = target else { return Err(args_error("target package spec is required")) };
            let options = InstallOptions {
                enabled,
                approved_builds: args.get("approvedBuilds").and_then(Value::as_array).map(|list| list.iter().filter_map(Value::as_str).map(str::to_owned).collect()),
                registry: args.get("registry").and_then(Value::as_str).map(|r| Some(r.to_owned())),
                ..Default::default()
            };
            change_text(manager.install_bundle(target, options).await)
        }
        "remove_bundle" => {
            let Some(target) = target else { return Err(args_error("target bundle name is required")) };
            change_text(manager.remove_bundle(target).await)
        }
        other => Err(ToolOutcome::failure(format!("Unexpected value: {other}"), None)),
    }
}

/// `output.schema` as `defineTool` normalizes it.
pub fn output_schema() -> Value {
    json!({"type": "string"})
}

impl ToolHandler for Handler {
    /// `ToolDefinition.output.schema` (`{ type: 'string' }`): the program
    /// SDK types `plugin_manager` with it.
    fn output_schema(&self) -> Option<Value> {
        Some(output_schema())
    }

    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        Box::pin(Handler::run(self.ctx.clone(), call))
    }
}

/// `apply(ctx)` of the tools entry: inject `tools`, `pluginManager`, `sandboxPolicy`.
pub fn apply(ctx: &Context) -> Result<(), String> {
    let tools = ctx.get::<Tools>("tools").ok_or("the tools service is unavailable")?;
    tools.register(ctx, definition(), Some(Arc::new(Handler { ctx: ctx.clone() })))?;
    Ok(())
}

#[cfg(test)]
mod output_tests {
    use super::*;

    /// The output schema is the original's (`{ type: 'string' }`, recorded
    /// with record/output-schemas.ts in the core-replay check crate) and
    /// renders the run_code SDK member of the recorded
    /// snapshots/sdk/desktop-ptc-context system prompt (`plugin_manager: string;`).
    #[tokio::test]
    async fn the_output_schema_matches_the_recorded_one_and_its_program_typing() {
        let recorded: Value =
            serde_json::from_str(include_str!("../leaves2/testdata/output-schemas.json")).unwrap();
        let schema = output_schema();
        assert_eq!(schema, recorded["plugin_manager"]);
        assert_eq!(crate::plugins::ptc::registry::ts_types::json_schema_to_ts(&schema, 1), "string");
        // The registered handler declares it (the program SDK reads it from the entry).
        let dir = tempfile::tempdir_in(crate::plugins::fs::test_scratch()).unwrap();
        let ctx = crate::plugin_host::Root::new(crate::plugin_host::RootFacts {
            home: dir.path().to_path_buf(),
            cwd: dir.path().to_string_lossy().into_owned(),
            env: std::collections::HashMap::new(),
            platform: "darwin",
            resolve_package: Box::new(|_| None),
        });
        let tools = crate::plugins::core::plugin("@deepseek-ai/dsh-tools").unwrap();
        ctx.plugin(tools, json!({}), crate::plugin_host::context::Scope::default()).unwrap();
        apply(&ctx).unwrap();
        let entry = ctx.get::<Tools>("tools").unwrap().entry_for("plugin_manager", None).unwrap().unwrap();
        assert_eq!(entry.handler.unwrap().output_schema(), Some(schema));
    }
}
