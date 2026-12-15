//! `FsSandboxController` (packages/fs/tool-fs/src/sandbox.ts).
//!
//! Design note: `dsh-sandbox`, `dsh-sandbox-policy` and `dsh-user-approval`
//! are the permissions port (`crate::plugins::permissions`). This file calls
//! their services at the original's call points: `sandboxPolicy.resolve` and
//! `approveEscalation` (which asks `approval.request`) before resolution and
//! mutation, only when a confining `ctx.fs` (`sandboxMode` set, i.e.
//! dsh-fs-sandbox) is mounted.
use super::schema::ToolFailure;
use super::service::*;
use crate::plugin_host::registries::{AgentRef, Signal};
use crate::plugin_host::Context;
use crate::plugins::permissions::sandbox::{
    approve_escalation, escalation_hint_marker, sandbox_denial_marker, sandbox_permissions_description,
    validate_escalation_args, EscalationApproval, EscalationFailure, EscalationRequest, SandboxError,
    ESCALATION_TARGETS,
};
use crate::plugins::permissions::sandbox_policy::SandboxPolicyService;
use crate::plugins::permissions::user_approval::ApprovalService;
use serde_json::{json, Value};
use std::sync::Arc;

impl From<SandboxError> for ToolFailure {
    fn from(error: SandboxError) -> Self {
        ToolFailure::named(error.message, error.name, error.code)
    }
}

impl From<EscalationFailure> for ToolFailure {
    fn from(failure: EscalationFailure) -> Self {
        match failure {
            EscalationFailure::Refused(error) => error.into(),
            // `signal.throwIfAborted()`: the call's own AbortError.
            EscalationFailure::Aborted => ToolFailure::named("This operation was aborted", "AbortError", "ABORT_ERR"),
            EscalationFailure::Approval(message) => ToolFailure::plain(message),
        }
    }
}

/// The two escalation arguments of a mutating tool.
#[derive(Clone, Debug, Default)]
pub struct EscalationArgs {
    pub sandbox_permissions: Option<String>,
    pub justification: Option<String>,
}

impl EscalationArgs {
    pub fn from_args(args: &Value) -> Self {
        Self {
            sandbox_permissions: args.get("sandbox_permissions").and_then(Value::as_str).map(str::to_owned),
            justification: args.get("justification").and_then(Value::as_str).map(str::to_owned),
        }
    }
}

/// `FsSandboxController`.
pub struct FsSandboxController {
    ctx: Context,
    pub escalation_modes: Vec<&'static str>,
    policy: Option<Arc<SandboxPolicyService>>,
}

impl FsSandboxController {
    pub fn new(ctx: &Context, fs: &FsService) -> Result<Self, String> {
        let default_mode = fs.sandbox_mode();
        let escalation_modes = if default_mode.is_some() {
            ESCALATION_TARGETS.iter().map(|mode| mode.as_str()).collect()
        } else {
            Vec::new()
        };
        let policy = if default_mode.is_some() {
            ctx.get::<SandboxPolicyService>("sandboxPolicy")
        } else {
            None
        };
        if default_mode.is_some() && policy.is_none() {
            return Err("tool-fs: the mounted filesystem confines but ctx.sandboxPolicy is missing".into());
        }
        Ok(Self {
            ctx: ctx.clone(),
            escalation_modes,
            policy,
        })
    }

    /// `schemaFields()`, inserted into `properties` when escalation is advertised.
    pub fn extend_schema(&self, properties: &mut serde_json::Map<String, Value>) {
        if self.escalation_modes.is_empty() {
            return;
        }
        properties.insert(
            "sandbox_permissions".into(),
            json!({
                "type": "string",
                "description": sandbox_permissions_description("operation"),
                "enum": self.escalation_modes,
            }),
        );
        properties.insert(
            "justification".into(),
            json!({
                "type": "string",
                "description": "Required with sandbox_permissions: one sentence for the user explaining why this exact file operation needs the wider access. Use the language of the user’s current request.",
            }),
        );
    }

    /// `resolvePolicy(toolName, args, exec)`.
    pub async fn resolve_policy(
        &self,
        tool_name: &str,
        args: &EscalationArgs,
        agent: &AgentRef,
        call_id: &str,
        signal: &Signal,
    ) -> Result<Option<SandboxExecutionPolicy>, ToolFailure> {
        let blank_justification = args
            .justification
            .as_deref()
            .is_none_or(|j| super::schema::js_trim(j).is_empty());
        if self.escalation_modes.is_empty() && (args.sandbox_permissions.is_some() || !blank_justification) {
            return Err(ToolFailure::arg(
                "sandbox_permissions and justification are not available in this composition (no sandboxing filesystem to escalate)",
            ));
        }
        let standing = match &self.policy {
            Some(policy) => Some(policy.resolve(Some(agent), None)?),
            None => None,
        };
        if let (Some(requested), Some(standing)) = (&args.sandbox_permissions, &standing) {
            if requested == standing.mode.as_str() {
                return Ok(Some(standing.clone()));
            }
        }
        let justification = if args.sandbox_permissions.is_none()
            && args.justification.as_deref().is_some_and(|j| super::schema::js_trim(j).is_empty())
        {
            None
        } else {
            args.justification.as_deref()
        };
        validate_escalation_args(args.sandbox_permissions.as_deref(), justification)?;
        let (Some(requested), Some(justification)) = (&args.sandbox_permissions, &args.justification) else {
            return Ok(standing);
        };
        let Some(policy) = standing else {
            return Ok(None);
        };
        let approved = approve_escalation(
            EscalationRequest {
                requested_mode: requested.clone(),
                justification: justification.clone(),
                effective_mode: policy.mode,
                subject: "operation".into(),
            },
            EscalationApproval {
                approver: self.ctx.get::<ApprovalService>("approval"),
                agent: Some(agent.clone()),
                call_id: call_id.to_owned(),
                tool_name: tool_name.to_owned(),
                signal: Some(signal.clone()),
            },
        )
        .await?;
        Ok(Some(SandboxExecutionPolicy {
            mode: approved,
            ..policy
        }))
    }

    /// `mapError(error, policy)`.
    pub fn map_error(&self, error: FsError, policy: Option<&SandboxExecutionPolicy>) -> FsError {
        if error.code != FsErrorCode::SandboxDenied {
            return error;
        }
        // The original reads `(policy as SandboxExecutionPolicy).mode`; a
        // denial only arises under a confining policy.
        let marker = match policy {
            Some(policy) => sandbox_denial_marker(policy.mode),
            None => "[sandbox: file access denied under undefined mode]".to_owned(),
        };
        FsError::new(
            format!("{marker}\n{}", escalation_hint_marker("operation")),
            FsErrorCode::SandboxDenied,
        )
    }
}

/// `remediateFsError(error, displayPath)`.
pub fn remediate_fs_error(error: FsError, display_path: &str) -> FsError {
    match error.code {
        FsErrorCode::NotObserved => FsError::new(
            format!("cannot modify \"{display_path}\": file has not been read — read the file, then retry"),
            error.code,
        ),
        FsErrorCode::StaleVersion => FsError::new(
            format!("{} — re-read the file, then retry", error.message),
            error.code,
        ),
        _ => error,
    }
}
