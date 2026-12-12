//! `@deepseek-ai/dsh-sandbox` (packages/sandbox/sandbox): the process
//! confinement seam's vocabulary — modes, the per-call execution policy, the
//! provider contract, its structured errors, the escalation choreography
//! (`escalation.ts`), the writable-root derivation (`roots.ts`), the runner
//! diagnostics (`diagnostics.ts`) and the localized escalation prompt
//! (`locales.ts`). The package has no `apply`: concrete providers
//! (`dsh-sandbox-local`, `dsh-sandbox-windows-acl`) provide `sandbox`.
//!
//! Provider contract (Rust): a provider registers
//! `ctx.provide("sandbox", Arc::new(handle), bridge)` where `handle` is a
//! [`SandboxHandle`] (`Arc<dyn SandboxProvider>`); consumers read it with
//! `ctx.get::<SandboxHandle>("sandbox")`.
use super::user_approval::{ApprovalOutcome, ApprovalRequest, ApprovalService};
use crate::plugin_host::registries::{AgentRef, Signal};
use crate::plugin_host::BoxFuture;
use serde_json::{json, Map, Value};
use std::sync::Arc;

/// File-effect policy for confined processes (`SandboxMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SandboxMode {
    ReadOnly,
    WorkspaceWrite,
    DangerFullAccess,
}

/// Every mode, in advertisement order (`SANDBOX_MODES` of dsh-sandbox-policy).
pub const SANDBOX_MODES: [SandboxMode; 3] = [
    SandboxMode::ReadOnly,
    SandboxMode::WorkspaceWrite,
    SandboxMode::DangerFullAccess,
];

impl SandboxMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ReadOnly => "read-only",
            Self::WorkspaceWrite => "workspace-write",
            Self::DangerFullAccess => "danger-full-access",
        }
    }

    /// Validate an untrusted mode string.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "read-only" => Some(Self::ReadOnly),
            "workspace-write" => Some(Self::WorkspaceWrite),
            "danger-full-access" => Some(Self::DangerFullAccess),
            _ => None,
        }
    }

    /// Whether the mode confines (`ConfinedSandboxMode`).
    pub fn is_confined(self) -> bool {
        self != Self::DangerFullAccess
    }
}

impl std::fmt::Display for SandboxMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The complete file-effect policy resolved for one capability call
/// (`SandboxExecutionPolicy`). A [`SandboxProvider`] receives it only with a
/// confined mode (`SandboxPolicy`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SandboxExecutionPolicy {
    pub mode: SandboxMode,
    /// Absolute root directory `workspace-write` may write under.
    pub workspace_root: String,
    /// Extra physical absolute directories `workspace-write` may also write
    /// under; `None` means none. Grants nothing under other modes.
    pub additional_writable_roots: Option<Vec<String>>,
    /// The calling Session's id; absent for agentless calls.
    pub session_id: Option<String>,
}

impl SandboxExecutionPolicy {
    /// The wire shape: optional fields are omitted, not null.
    pub fn to_json(&self) -> Value {
        let mut out = Map::new();
        out.insert("mode".into(), self.mode.as_str().into());
        out.insert("workspaceRoot".into(), self.workspace_root.clone().into());
        if let Some(roots) = &self.additional_writable_roots {
            out.insert("additionalWritableRoots".into(), json!(roots));
        }
        if let Some(id) = &self.session_id {
            out.insert("sessionId".into(), id.clone().into());
        }
        Value::Object(out)
    }
}

/// Enforcement completeness for this host (`SandboxEnforcement`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SandboxEnforcement {
    Full,
    Partial,
}

/// Evidence that a sandbox runner failed before executing the wrapped command.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RunnerFailureRule {
    /// Nonzero exit codes this rule may match on; `None` permits any nonzero exit.
    pub allowed_exit_codes: Option<Vec<i32>>,
    /// Substrings identifying a fatal runner diagnostic on one stderr line.
    pub fatal_signatures: Vec<String>,
    /// Benign stderr lines excluded by exact (case-insensitive) line equality.
    pub informational_lines: Option<Vec<String>>,
}

/// A [`SandboxProvider::confine`] result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfinedArgv {
    /// The wrapped argv (runner, profile, separator, then the caller's argv).
    pub argv: Vec<String>,
    pub enforcement: SandboxEnforcement,
    /// The selected backend's case-insensitive denial stderr substrings.
    pub denial_signatures: Vec<String>,
    pub runner_failure_rules: Vec<RunnerFailureRule>,
}

/// A structured harness error (`HarnessError` subclasses of this seam):
/// `name` and `code` are what tool results and consumers key on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SandboxError {
    pub name: &'static str,
    pub code: &'static str,
    pub message: String,
    /// The platform failure behind it (`cause`), when there is one.
    pub cause: Option<Box<ErrorCause>>,
}

/// A failure carried as a harness error's `cause`: its `name`, optional
/// `code` and `message`; an `AggregateError` also carries its `errors`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErrorCause {
    pub name: String,
    pub code: Option<String>,
    pub message: String,
    pub errors: Vec<ErrorCause>,
    /// `Win32Error.api`: the Win32 function whose checked result failed.
    pub api: Option<String>,
    /// `Win32Error.win32Code`: the exact GetLastError or direct API code.
    pub win32_code: Option<u32>,
    /// A Node fs error's `syscall`.
    pub syscall: Option<String>,
    /// A Node fs error's `path`.
    pub path: Option<String>,
}

impl ErrorCause {
    pub fn new(name: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            code: None,
            message: message.into(),
            errors: Vec::new(),
            api: None,
            win32_code: None,
            syscall: None,
            path: None,
        }
    }

    /// `String(error)`: `name: message` (just the name when the message is empty).
    pub fn to_js_string(&self) -> String {
        if self.message.is_empty() {
            self.name.clone()
        } else {
            format!("{}: {}", self.name, self.message)
        }
    }
}

impl std::fmt::Display for SandboxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for SandboxError {}

/// `SANDBOX_UNAVAILABLE`: a confined mode was requested but no backend is usable.
pub const SANDBOX_UNAVAILABLE: &str = "SANDBOX_UNAVAILABLE";

/// Every `SandboxPreparationError` code.
pub const SANDBOX_PREPARATION_ERROR_CODES: [&str; 2] =
    ["SANDBOX_PREPARATION_FAILED", "SANDBOX_INVALID_TEMP_ROOT"];

/// Every `SandboxEscalationError` code.
pub const SANDBOX_ESCALATION_ERROR_CODES: [&str; 4] = [
    "SANDBOX_ESCALATION_INVALID_ARGUMENT",
    "SANDBOX_ESCALATION_UNAVAILABLE",
    "SANDBOX_ESCALATION_REJECTED",
    "SANDBOX_ESCALATION_CANCELLED",
];

impl SandboxError {
    /// The same error with `cause` attached.
    pub fn with_cause(mut self, cause: ErrorCause) -> Self {
        self.cause = Some(Box::new(cause));
        self
    }

    /// `new SandboxUnavailableError(mode, detail?)`.
    pub fn unavailable(mode: SandboxMode, detail: Option<&str>) -> Self {
        let mut message = format!(
            "sandbox mode \"{mode}\" is requested but no sandbox backend is usable on this host; \
refusing to run the command unconfined. Install bubblewrap or run a Landlock-enforcing \
kernel (Linux), ensure sandbox-exec is usable (macOS), or ensure the ACL \
restricted-token runner can start (Windows) — otherwise switch the consumer to \
danger-full-access."
        );
        if let Some(detail) = detail {
            message.push_str(&format!(" Runner failure: {detail}"));
        }
        Self {
            name: "SandboxUnavailableError",
            code: SANDBOX_UNAVAILABLE,
            message,
            cause: None,
        }
    }

    /// `new SandboxPreparationError(message, code)`; `code` is one of
    /// [`SANDBOX_PREPARATION_ERROR_CODES`].
    pub fn preparation(message: impl Into<String>, code: &'static str) -> Self {
        Self {
            name: "SandboxPreparationError",
            code,
            message: message.into(),
            cause: None,
        }
    }

    /// `new SandboxInvalidRootError(path, detail, subject)`.
    pub fn invalid_root(path: &str, detail: &str, subject: &str) -> Self {
        Self {
            name: "SandboxInvalidRootError",
            code: "SANDBOX_INVALID_ROOT",
            message: format!("Invalid {subject} {}: {detail}", Value::String(path.into())),
            cause: None,
        }
    }

    /// A plain `Error` from reading Session state (a projection's `stateOf`
    /// throwing): no harness code.
    pub fn state(message: String) -> Self {
        Self {
            name: "Error",
            code: "",
            message,
            cause: None,
        }
    }

    /// `new SandboxEscalationError(message, code)`.
    pub fn escalation(message: impl Into<String>, code: &'static str) -> Self {
        Self {
            name: "SandboxEscalationError",
            code,
            message: message.into(),
            cause: None,
        }
    }
}

/// Abstract process-sandbox service (`SandboxProvider`). `confine` must
/// return enforcing argv or fail closed; silent unconfined passthrough is
/// forbidden. The policy's mode is always confined.
pub trait SandboxProvider: Send + Sync {
    fn confine(
        &self,
        argv: Vec<String>,
        policy: SandboxExecutionPolicy,
        signal: Option<Signal>,
    ) -> BoxFuture<'static, Result<ConfinedArgv, SandboxError>>;
}

/// The value a provider registers as the `sandbox` service.
pub type SandboxHandle = Arc<dyn SandboxProvider>;

// ---------------------------------------------------------------- escalation

/// The strictly-wider table (`WIDER_MODES`): what a call whose effective
/// mode is `mode` may escalate to.
pub fn wider_modes(mode: SandboxMode) -> &'static [SandboxMode] {
    match mode {
        SandboxMode::ReadOnly => &[SandboxMode::WorkspaceWrite, SandboxMode::DangerFullAccess],
        SandboxMode::WorkspaceWrite => &[SandboxMode::DangerFullAccess],
        SandboxMode::DangerFullAccess => &[],
    }
}

/// The closed escalation-target vocabulary (`ESCALATION_TARGETS`).
pub const ESCALATION_TARGETS: [SandboxMode; 2] =
    [SandboxMode::WorkspaceWrite, SandboxMode::DangerFullAccess];

/// `validateEscalationArgs`: `sandbox_permissions` and `justification`
/// travel together, and the justification is a non-empty sentence.
pub fn validate_escalation_args(
    sandbox_permissions: Option<&str>,
    justification: Option<&str>,
) -> Result<(), SandboxError> {
    const CODE: &str = "SANDBOX_ESCALATION_INVALID_ARGUMENT";
    if sandbox_permissions.is_some() && justification.is_none() {
        return Err(SandboxError::escalation(
            "invalid escalation: sandbox_permissions requires a justification",
            CODE,
        ));
    }
    if justification.is_some() && sandbox_permissions.is_none() {
        return Err(SandboxError::escalation(
            "invalid escalation: justification is only valid together with sandbox_permissions",
            CODE,
        ));
    }
    if justification.is_some_and(|text| js_trim(text).is_empty()) {
        return Err(SandboxError::escalation(
            "invalid justification: expected a non-empty sentence",
            CODE,
        ));
    }
    Ok(())
}

/// `String.prototype.trim`: ECMAScript white space and line terminators.
pub(crate) fn js_trim(text: &str) -> &str {
    text.trim_matches(|c: char| {
        matches!(
            c,
            '\u{9}' | '\u{a}' | '\u{b}' | '\u{c}' | '\u{d}' | ' ' | '\u{a0}' | '\u{1680}'
                | '\u{2000}'..='\u{200a}'
                | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
        )
    })
}

/// `sandboxDenialMarker(mode)`.
pub fn sandbox_denial_marker(mode: SandboxMode) -> String {
    format!("[sandbox: file access denied under {mode} mode]")
}

/// `escalationHintMarker(subject)`.
pub fn escalation_hint_marker(subject: &str) -> String {
    format!("[sandbox: escalation available — retry this exact {subject} once with sandbox_permissions (the narrowest wider mode that suffices) + justification; the approval prompt asks the user]")
}

/// `sandboxPermissionsDescription(subject)`.
pub fn sandbox_permissions_description(subject: &str) -> String {
    format!("The narrowest wider sandbox mode for a one-shot retry of the exact {subject} the sandbox just denied; the retry asks the user for approval.")
}

/// `escalationDisplayReason(mode, justification)` (`locales.ts`), keyed by
/// locale in the original's order.
pub fn escalation_display_reason(mode: &str, justification: &str) -> Vec<(&'static str, String)> {
    vec![
        ("en", format!("Allow this operation with {mode} permissions: {justification}")),
        ("zh", format!("允许本次操作使用 {mode} 权限：{justification}")),
        ("ja", format!("{mode} 権限でこの操作を許可します：{justification}")),
        ("es", format!("Permitir esta operación con permisos {mode}: {justification}")),
        ("fr", format!("Autoriser cette opération avec les permissions {mode} : {justification}")),
        ("de", format!("Diesen Vorgang mit {mode}-Berechtigungen zulassen: {justification}")),
        ("ru", format!("Разрешить эту операцию с правами {mode}: {justification}")),
        ("pt", format!("Permitir esta operação com permissões {mode}: {justification}")),
    ]
}

/// One escalation request (`EscalationRequest`).
#[derive(Clone, Debug)]
pub struct EscalationRequest {
    /// The requested target mode, as the model spelled it.
    pub requested_mode: String,
    pub justification: String,
    /// The call's effective mode; requesting it or a weaker mode needs no approval.
    pub effective_mode: SandboxMode,
    /// The family's noun for the action (`command` for bash, `operation` for fs).
    pub subject: String,
}

/// The approval ingredients an escalating tool holds (`EscalationApproval`).
#[derive(Clone)]
pub struct EscalationApproval {
    /// `ctx.approval`, or `None` when no approval service is composed.
    pub approver: Option<Arc<ApprovalService>>,
    /// The calling agent, or `None` for an agentless execution.
    pub agent: Option<AgentRef>,
    pub call_id: String,
    pub tool_name: String,
    /// The tool-execution abort signal the approval request rides.
    pub signal: Option<Signal>,
}

/// Why [`approve_escalation`] produced no grant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EscalationFailure {
    /// A `SandboxEscalationError`; nothing executed.
    Refused(SandboxError),
    /// The approval was cancelled because the call itself was aborted: the
    /// caller keeps its own cancellation (`signal.throwIfAborted()`).
    Aborted,
    /// The approval service could not log the audit pair or was asked
    /// outside an open turn (the `request()` rejection, propagated).
    Approval(String),
}

impl std::fmt::Display for EscalationFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Refused(error) => f.write_str(&error.message),
            Self::Aborted => f.write_str("This operation was aborted"),
            Self::Approval(error) => f.write_str(error),
        }
    }
}

/// `approveEscalation`: resolve a `sandbox_permissions` request before
/// execution. A target that is the effective mode or weaker returns the
/// effective mode without approval; a strictly wider mode asks through the
/// approval service and applies only to this call.
pub async fn approve_escalation(
    request: EscalationRequest,
    approval: EscalationApproval,
) -> Result<SandboxMode, EscalationFailure> {
    let EscalationRequest {
        requested_mode: mode,
        justification,
        effective_mode,
        subject,
    } = request;
    let requested = SandboxMode::parse(&mode);
    if requested == Some(effective_mode)
        || requested.is_some_and(|requested| wider_modes(requested).contains(&effective_mode))
    {
        return Ok(effective_mode);
    }
    let Some(target) = requested.filter(|target| wider_modes(effective_mode).contains(target))
    else {
        return Err(EscalationFailure::Refused(SandboxError::escalation(
            format!("unsupported sandbox escalation from \"{effective_mode}\" to \"{mode}\""),
            "SANDBOX_ESCALATION_INVALID_ARGUMENT",
        )));
    };
    let Some(approver) = approval.approver else {
        return Err(EscalationFailure::Refused(SandboxError::escalation(
            format!("sandbox escalation to \"{mode}\" requires approval, but no approval service is composed"),
            "SANDBOX_ESCALATION_UNAVAILABLE",
        )));
    };
    let Some(agent) = approval.agent else {
        return Err(EscalationFailure::Refused(SandboxError::escalation(
            format!("sandbox escalation to \"{mode}\" requires approval, but the call has no agent to route it through"),
            "SANDBOX_ESCALATION_UNAVAILABLE",
        )));
    };
    let signal = approval.signal.clone();
    let outcome = approver
        .request(ApprovalRequest {
            agent,
            tool_name: approval.tool_name,
            call_id: Some(approval.call_id),
            reason: Some(format!("escalate sandbox to {mode}: {justification}")),
            display_reason: Some(
                escalation_display_reason(&mode, &justification)
                    .into_iter()
                    .map(|(locale, text)| (locale.to_owned(), text))
                    .collect(),
            ),
            signal: approval.signal,
        })
        .await
        .map_err(EscalationFailure::Approval)?;
    match outcome {
        ApprovalOutcome::AllowedOnce => Ok(target),
        ApprovalOutcome::Rejected => Err(EscalationFailure::Refused(SandboxError::escalation(
            format!("the user rejected escalating this {subject} to \"{mode}\"; it stays denied, so stop and explain instead of working around it"),
            "SANDBOX_ESCALATION_REJECTED",
        ))),
        ApprovalOutcome::Cancelled => {
            if signal.is_some_and(|signal| *signal.borrow()) {
                return Err(EscalationFailure::Aborted);
            }
            Err(EscalationFailure::Refused(SandboxError::escalation(
                format!("approval for escalating to \"{mode}\" was cancelled"),
                "SANDBOX_ESCALATION_CANCELLED",
            )))
        }
        ApprovalOutcome::Unavailable => Err(EscalationFailure::Refused(SandboxError::escalation(
            format!("sandbox escalation to \"{mode}\" requires approval, but no approval channel is available"),
            "SANDBOX_ESCALATION_UNAVAILABLE",
        ))),
    }
}

// --------------------------------------------------------------------- roots

/// `realpathSync.native`: on Windows the ordinary drive or UNC spelling,
/// never the `\\?\` verbatim form `std::fs::canonicalize` returns. A real
/// path that is not valid Unicode is refused (`InvalidData`) rather than
/// lossily respelled: a respelled path would name a different file than the
/// one a grant or launcher check resolved.
pub(crate) fn realpath(path: &str) -> std::io::Result<String> {
    let physical = unicode_path(std::fs::canonicalize(path)?.into_os_string(), "the real path")?;
    Ok(if cfg!(windows) { node_realpath_spelling(&physical) } else { physical })
}

/// An OS path as text, or `InvalidData` when it is not valid Unicode (never
/// a lossy respelling).
pub(crate) fn unicode_path(raw: std::ffi::OsString, what: &str) -> std::io::Result<String> {
    raw.into_string().map_err(|raw| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("{what} is not valid Unicode: {}", raw.to_string_lossy()),
        )
    })
}

/// libuv's `fs__realpath_handle` rewrite of a final path: `\\?\UNC\` becomes
/// `\\` and `\\?\` is dropped, at any length (unlike `dunce`, which keeps
/// UNC and over-long paths verbatim).
pub(crate) fn node_realpath_spelling(verbatim: &str) -> String {
    if let Some(rest) = verbatim.strip_prefix("\\\\?\\UNC\\") {
        format!("\\\\{rest}")
    } else if let Some(rest) = verbatim.strip_prefix("\\\\?\\") {
        rest.to_owned()
    } else {
        verbatim.to_owned()
    }
}

/// `path.relative(from, to) !== ''`: whether two spellings name different
/// paths after lexical resolution (the alias check of an extra root).
fn lexically_differs(from: &str, to: &str) -> bool {
    lexically_differs_for(from, to, cfg!(windows))
}

pub(crate) fn lexically_differs_for(from: &str, to: &str, windows: bool) -> bool {
    let from = super::lexical_resolve_for(from, windows);
    let to = super::lexical_resolve_for(to, windows);
    if windows {
        from.to_lowercase() != to.to_lowercase()
    } else {
        from != to
    }
}

/// Resolve an existing extra directory, rejecting aliases (`additionalRoot`).
fn additional_root(path: &str) -> Result<String, SandboxError> {
    const SUBJECT: &str = "additional writable directory";
    let inspected = realpath(path).and_then(|physical| {
        std::fs::metadata(&physical).map(|meta| (physical, meta.is_dir()))
    });
    let (physical, directory) = inspected.map_err(|error| {
        SandboxError::invalid_root(path, &format!("cannot read the directory: {error}"), SUBJECT)
    })?;
    if !directory {
        return Err(SandboxError::invalid_root(path, "expected an existing directory", SUBJECT));
    }
    if lexically_differs(path, &physical) {
        return Err(SandboxError::invalid_root(
            path,
            &format!(
                "use the physical directory path {}; symlinked grants are not supported",
                Value::String(physical)
            ),
            SUBJECT,
        ));
    }
    Ok(physical)
}

/// `canonicalPath`: the symlink-resolved path, or the spelling as-is when
/// resolution fails.
pub fn canonical_path(path: &str) -> String {
    realpath(path).unwrap_or_else(|_| path.to_owned())
}

fn dedup(paths: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for path in paths {
        if !out.contains(&path) {
            out.push(path);
        }
    }
    out
}

/// `workspaceWritableRoots`: the workspace root plus its explicit extra
/// directories, canonical and deduplicated; empty unless `workspace-write`.
pub fn workspace_writable_roots(
    policy: &SandboxExecutionPolicy,
) -> Result<Vec<String>, SandboxError> {
    if policy.mode != SandboxMode::WorkspaceWrite {
        return Ok(Vec::new());
    }
    let additional = policy
        .additional_writable_roots
        .iter()
        .flatten()
        .map(|root| additional_root(root))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(dedup(
        std::iter::once(canonical_path(&policy.workspace_root)).chain(additional),
    ))
}

/// `os.tmpdir()`.
pub(crate) fn tmpdir() -> String {
    node_tmpdir(cfg!(windows), |name| {
        std::env::var(name).ok().filter(|value| !value.is_empty())
    })
}

/// Node's `os.tmpdir()` over an environment: POSIX reads `TMPDIR`, `TMP`,
/// `TEMP`, else `/tmp`, and strips one trailing `/`; Windows reads `TEMP`,
/// `TMP`, else `%SystemRoot%\temp` (or `%windir%`), and strips one trailing
/// `\\` unless it ends a drive root (`C:\\`).
pub(crate) fn node_tmpdir(windows: bool, env: impl Fn(&str) -> Option<String>) -> String {
    if windows {
        let dir = env("TEMP").or_else(|| env("TMP")).unwrap_or_else(|| {
            format!("{}\\temp", env("SystemRoot").or_else(|| env("windir")).unwrap_or_default())
        });
        if dir.len() > 1 && dir.ends_with('\\') && !dir.ends_with(":\\") {
            dir[..dir.len() - 1].to_owned()
        } else {
            dir
        }
    } else {
        let dir = env("TMPDIR")
            .or_else(|| env("TMP"))
            .or_else(|| env("TEMP"))
            .unwrap_or_else(|| "/tmp".into());
        if dir.len() > 1 && dir.ends_with('/') {
            dir[..dir.len() - 1].to_owned()
        } else {
            dir
        }
    }
}

/// `writableRoots`: the workspace-owned roots plus `/tmp` and `os.tmpdir()`,
/// canonical and deduplicated; empty unless `workspace-write`.
pub fn writable_roots(policy: &SandboxExecutionPolicy) -> Result<Vec<String>, SandboxError> {
    if policy.mode != SandboxMode::WorkspaceWrite {
        return Ok(Vec::new());
    }
    let mut roots = workspace_writable_roots(policy)?;
    roots.push(canonical_path("/tmp"));
    roots.push(canonical_path(&tmpdir()));
    Ok(dedup(roots))
}

// --------------------------------------------------------------- diagnostics

/// Fatal runner evidence (`RunnerFailureMatch`): the matching stderr line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerFailureMatch {
    pub detail: String,
}

/// `classifyRunnerFailure`: the first fatal stderr line any rule matches.
pub fn classify_runner_failure(
    exit_code: Option<i32>,
    stderr: &str,
    rules: &[RunnerFailureRule],
) -> Option<RunnerFailureMatch> {
    let code = exit_code.filter(|code| *code != 0)?;
    let lines: Vec<&str> = split_lines(stderr);
    for rule in rules {
        if rule
            .allowed_exit_codes
            .as_ref()
            .is_some_and(|codes| !codes.contains(&code))
        {
            continue;
        }
        let informational: Vec<String> = rule
            .informational_lines
            .iter()
            .flatten()
            .map(|line| js_lower(line))
            .collect();
        let fatal: Vec<String> = rule
            .fatal_signatures
            .iter()
            .filter(|signature| !js_trim(signature).is_empty())
            .map(|signature| js_lower(signature))
            .collect();
        for line in &lines {
            let lowered = js_lower(line);
            if informational.contains(&lowered) {
                continue;
            }
            if fatal.iter().any(|signature| lowered.contains(signature.as_str())) {
                return Some(RunnerFailureMatch {
                    detail: (*line).to_owned(),
                });
            }
        }
    }
    None
}

/// `stderr.split(/\r?\n/)`: a `\r` is dropped only before a `\n`, so a
/// final lone `\r` stays on the last line.
pub(crate) fn split_lines(text: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = text.split('\n').collect();
    let last = lines.len() - 1;
    for line in &mut lines[..last] {
        *line = line.strip_suffix('\r').unwrap_or(line);
    }
    lines
}

/// `String.prototype.toLowerCase` for the ASCII-dominated diagnostic text.
fn js_lower(text: &str) -> String {
    text.to_lowercase()
}

/// `matchesSignature`: a non-zero exit whose stderr contains a signature.
pub fn matches_signature(exit_code: Option<i32>, stderr: &str, signatures: &[String]) -> bool {
    if exit_code.is_none_or(|code| code == 0) {
        return false;
    }
    let lowered = js_lower(stderr);
    signatures
        .iter()
        .any(|signature| lowered.contains(&js_lower(signature)))
}

/// Whether the caller-owned spawn cwd can be entered.
fn is_usable_workdir(path: &str) -> bool {
    match std::fs::metadata(path) {
        Ok(meta) if meta.is_dir() => {}
        _ => return false,
    }
    #[cfg(unix)]
    {
        let Ok(path) = std::ffi::CString::new(path) else {
            return false;
        };
        // SAFETY: a valid NUL-terminated path.
        unsafe { libc::access(path.as_ptr(), libc::X_OK) == 0 }
    }
    #[cfg(not(unix))]
    {
        true
    }
}

/// A spawn rejection with the facts Node's spawn error carries: its error
/// `code` (`ENOENT`, `EACCES`, ...), `syscall` and `path`. The spawn
/// boundary that knows which program it started records them
/// ([`SpawnFailure::of_spawn`]); `io::Error` alone carries none of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpawnFailure {
    pub code: Option<String>,
    pub syscall: Option<String>,
    pub path: Option<String>,
}

impl SpawnFailure {
    /// The rejection of spawning `program` (libuv's `spawn <file>` syscall
    /// with the file as its path).
    pub fn of_spawn(program: &str, error: &std::io::Error) -> Self {
        Self {
            code: node_error_code(error).map(str::to_owned),
            syscall: Some(format!("spawn {program}")),
            path: Some(program.to_owned()),
        }
    }
}

/// The libuv code of the OS errors this classification reads.
fn node_error_code(error: &std::io::Error) -> Option<&'static str> {
    #[cfg(unix)]
    {
        match error.raw_os_error() {
            Some(libc::ENOENT) => Some("ENOENT"),
            Some(libc::EACCES) => Some("EACCES"),
            _ => None,
        }
    }
    #[cfg(not(unix))]
    {
        // libuv maps ERROR_FILE_NOT_FOUND / ERROR_PATH_NOT_FOUND to ENOENT
        // and ERROR_ACCESS_DENIED to EACCES.
        match error.raw_os_error() {
            Some(2) | Some(3) => Some("ENOENT"),
            Some(5) => Some("EACCES"),
            _ => None,
        }
    }
}

/// `isRunnerSpawnFailure`: attribute only ENOENT/EACCES rejections whose
/// path equals argv[0] after independently ruling out the caller-owned cwd.
/// A supplied path must exactly identify the runner; without one, the
/// syscall must. Unknown provenance is never attributed.
pub fn is_runner_spawn_failure(
    failure: &SpawnFailure,
    runner_program: Option<&str>,
    workdir: &str,
) -> bool {
    let Some(runner) = runner_program else {
        return false;
    };
    if !is_usable_workdir(workdir) {
        return false;
    }
    if !matches!(failure.code.as_deref(), Some("EACCES" | "ENOENT")) {
        return false;
    }
    let Some(syscall) = failure.syscall.as_deref() else {
        return false;
    };
    let exact = format!("spawn {runner}");
    match failure.path.as_deref() {
        None => syscall == exact,
        Some(path) => !path.is_empty() && path == runner && (syscall == "spawn" || syscall == exact),
    }
}
