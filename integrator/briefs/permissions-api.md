# Permissions service API (from the permissions worker, stable)

Source of truth: /Volumes/Backup/dsh-rust-port-checks/core-permissions/runtime/src/plugins/permissions/mod.rs (module doc).
Module path once registered: crate::plugins::permissions. Files: mod.rs, sandbox.rs, sandbox_policy.rs, user_approval.rs, permission_presets.rs, session_log.rs.

## 1. sandboxPolicy service

`ctx.get::<SandboxPolicyService>("sandboxPolicy")`

- `default_mode: SandboxMode`. The original bash-sandbox does `this.mode = ctx.sandboxPolicy.defaultMode`.
- `resolve(Some(&agent), None) -> Result<SandboxExecutionPolicy, SandboxError>`.
  - Returns `{mode, workspace_root, additional_writable_roots: Option<Vec<String>>, session_id}`.
  - A session override (the last `sandbox/mode` event) wins over the default.
  - The workspace root is the session cwd.
- `resolve(None, None)` returns the agentless policy.
- `resolve(Some(&agent), Some(granted))` applies an approved escalation to the same root.
- `override_of(&agent)`
- `register_writable_root(&caller_ctx, &agent, dir) -> Effect`

## 2. approval service

`ctx.get::<ApprovalService>("approval")`

- `async request(ApprovalRequest{agent: AgentRef, tool_name, call_id: Option<String>, reason: Option<String>, display_reason: Option<Vec<(&'static str,String)>>, signal: Option<Signal>}) -> Result<ApprovalOutcome, String>`
  - `ApprovalOutcome` is one of `AllowedOnce | Rejected | Cancelled | Unavailable`.
  - Needs an open turn. Without one it returns `Err` with the original's message.
  - Logs `approval/asked` and `approval/decided`.
  - Policy `never` gives `Rejected` before any answerer runs.
  - No answerer, an `Err` or a panic gives `Unavailable`.
  - An aborted signal gives `Cancelled`.
- `set_policy(&agent, ApprovalPolicy)`: writes `approval/policy` and adds the model notice.
- `effective_policy`, `override_of`, and `policy` (the configured default).

## 3. Escalation helpers (permissions::sandbox)

- `validate_escalation_args(Option<&str> sandbox_permissions, Option<&str> justification) -> Result<(), SandboxError>`
- `async approve_escalation(EscalationRequest{requested_mode: String, justification, effective_mode: policy.mode, subject: "command"}, EscalationApproval{approver: ctx.get("approval"), agent: Some(agent), call_id, tool_name: "bash", signal}) -> Result<SandboxMode, EscalationFailure>`
- `EscalationFailure` is one of:
  - `Refused(SandboxError{name, code, message})`: nothing ran; return the message and code to the model.
  - `Aborted`: keep the call's own cancellation.
  - `Approval(String)`: the rejection from `request()`.
- Texts shown to the model:
  - `sandbox_denial_marker(mode)`
  - `escalation_hint_marker("command")`
  - `sandbox_permissions_description("command")`
  - `ESCALATION_TARGETS` (the schema enum)
  - `SANDBOX_MODES`
- Provider seam:
  - `trait SandboxProvider { fn confine(&self, argv: Vec<String>, policy: SandboxExecutionPolicy, signal: Option<Signal>) -> BoxFuture<'static, Result<ConfinedArgv, SandboxError>> }`
  - `type SandboxHandle = Arc<dyn SandboxProvider>`
- Error constructors: `SandboxError::unavailable(mode, detail)` and `SandboxError::preparation(msg, code)`.
- Root helpers: `writable_roots`, `workspace_writable_roots`, `canonical_path`.
- Diagnostics: `classify_runner_failure`, `matches_signature`, `is_runner_spawn_failure`.

## 4. Answerers (the SDK/UI bridge)

- Register with `ctx.on::<ApprovalRequestEvent>(Arc<dyn Fn(Arc<ApprovalRequest>, ApprovalNext) -> BoxFuture<'static, Result<ApprovalOutcome,String>>>)`.
- Call `next()` to pass the request on.
- `ApprovalRequest::to_json()` gives the wire payload `{sessionId, toolName, callId?, reason?, displayReason?}`.
- `ApprovalOutcome::normalize(&Value)` maps an untrusted answer and fails closed.

## 5. What the permissions packages need from the shell service

- `ServiceBridge::project()` for the "shell" service must return an object with `"sandboxMode": "<mode>"`.
  - Leave the field out for an unconfined executor.
  - The original reads this as `ctx.shell.sandboxMode`.
- Presets inject `["shell","approval","agents"]`, so they stay Pending until `shell` exists.

## For the spine

- session/resume `permissionMode` → `permissionPresets.resolve(mode)`, then `permissionPresets.set(&agent, mode)`. Both are on `PermissionPresetService`.
- `set_preset(session_id, preset)` is the `set` Remote. It fails with code `gateway/bad-request`.
