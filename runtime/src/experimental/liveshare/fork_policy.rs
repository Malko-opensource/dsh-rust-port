//! Port of `src/host/fork-policy.ts` and `src/host/fork-ceiling.ts`: fork admission and the per-use
//! decision of what a forked child may do.

use super::shared_tools::{shared_tool_names, SharedToolTier};
use crate::experimental::liveshare_protocol::js_date::{date_parse_in, host_zone};

/// Tier a share was created with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewerSessionMode {
    View,
    Write,
}

impl ViewerSessionMode {
    pub const fn name(self) -> &'static str {
        match self {
            Self::View => "view",
            Self::Write => "write",
        }
    }
}

/// Whether the tier lets an admitted reader write the shared Session's workspace.
pub fn mode_allows_session_write(mode: ViewerSessionMode) -> bool {
    mode == ViewerSessionMode::Write
}

/// Read a stored or requested tier; `None` for absent (`undefined`/`null`) or unknown values.
pub fn parse_session_mode(input: Option<&serde_json::Value>) -> Option<ViewerSessionMode> {
    match input?.as_str()? {
        "view" => Some(ViewerSessionMode::View),
        "write" => Some(ViewerSessionMode::Write),
        _ => None,
    }
}

/// What a forked child may do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForkCeiling {
    pub read_only: bool,
    pub allowed_tools: Vec<&'static str>,
    pub denied_capabilities: Vec<&'static str>,
}

const DENIED: [&str; 16] = [
    "bash",
    "pwsh",
    "cua",
    "plugin_manager",
    "schedule_create",
    "schedule_list",
    "schedule_delete",
    "schedule_update",
    "write",
    "edit",
    "settings-write",
    "credentials",
    "plugin-self-modification",
    "subagent",
    "workspace-write",
    "share-management",
];

/// `READ_ONLY_FORK_CEILING`.
pub fn read_only_fork_ceiling() -> ForkCeiling {
    ForkCeiling {
        read_only: true,
        allowed_tools: shared_tool_names(SharedToolTier::View),
        denied_capabilities: DENIED.to_vec(),
    }
}

/// `WRITE_FORK_CEILING`.
pub fn write_fork_ceiling() -> ForkCeiling {
    ForkCeiling {
        read_only: true,
        allowed_tools: shared_tool_names(SharedToolTier::Write),
        denied_capabilities: DENIED
            .into_iter()
            .filter(|name| *name != "write" && *name != "edit")
            .collect(),
    }
}

/// The share facts one fork decision reads.
#[derive(Clone, Debug, PartialEq)]
pub struct ForkShareState {
    pub share_id: String,
    pub session_ids: Vec<String>,
    pub allows_fork: bool,
    pub viewer_admitted: bool,
    pub session_mode: Option<ViewerSessionMode>,
    pub stopped: bool,
    pub expires_at: Option<String>,
}

/// One fork request.
#[derive(Clone, Debug, PartialEq)]
pub struct ForkRequest {
    pub share_id: String,
    pub source_session_id: String,
    pub at_seq: Option<f64>,
    pub request_key: String,
}

/// Outcome of one fork decision.
#[derive(Clone, Debug, PartialEq)]
pub enum ForkDecision {
    Allowed {
        boundary: f64,
        ceiling: ForkCeiling,
        request_key: String,
    },
    Refused {
        code: &'static str,
        message: &'static str,
    },
}

/// Decide one fork request against the share it names.
pub fn decide_fork(
    share: Option<&ForkShareState>,
    request: &ForkRequest,
    now: f64,
) -> ForkDecision {
    let refuse = |code, message| ForkDecision::Refused { code, message };
    let Some(share) = share.filter(|s| s.share_id == request.share_id) else {
        return refuse("share-not-found", "share is not registered");
    };
    if share.stopped {
        return refuse("share-stopped", "share is stopped");
    }
    if is_expired(share.expires_at.as_deref(), now) {
        return refuse("share-expired", "share has expired");
    }
    if !share.allows_fork {
        return refuse(
            "fork-not-permitted",
            "the owner has not allowed forking this share",
        );
    }
    if !share.viewer_admitted {
        return refuse("viewer-not-authorized", "viewer may not fork this share");
    }
    if !share.session_ids.contains(&request.source_session_id) {
        return refuse(
            "source-session-mismatch",
            "the requested session is not one this share carries",
        );
    }
    ForkDecision::Allowed {
        boundary: request.at_seq.unwrap_or(0.0),
        ceiling: read_only_fork_ceiling(),
        request_key: request.request_key.clone(),
    }
}

/// Whether a share's deadline has passed (`Date.parse(expiresAt) <= now`); a deadline `Date.parse`
/// reads as `NaN` never expires. Local times use the host time zone.
pub fn is_expired(expires_at: Option<&str>, now: f64) -> bool {
    is_expired_in(expires_at, now, &host_zone())
}

/// [`is_expired`] with local deadlines read in `zone`.
pub fn is_expired_in(expires_at: Option<&str>, now: f64, zone: &jiff::tz::TimeZone) -> bool {
    expires_at
        .and_then(|text| date_parse_in(text, zone))
        .is_some_and(|parsed| parsed <= now)
}

/// One tool use a child is attempting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForkToolRequest {
    pub child_session_id: String,
    pub session_id: String,
    pub tool: String,
}

/// Outcome of one tool-use decision: `Ok(())`, or the refusal code and message.
pub type ForkToolDecision = Result<(), (&'static str, String)>;

/// Decide one tool use by a forked child.
pub fn fork_tool_decision(
    ceiling: Option<&ForkCeiling>,
    request: &ForkToolRequest,
) -> ForkToolDecision {
    let Some(ceiling) = ceiling else {
        return Err((
            "fork-ceiling-uninstalled",
            "read-only execution limits are not installed on this host".into(),
        ));
    };
    if request.session_id != request.child_session_id {
        return Err((
            "fork-child-mismatch",
            "this session is not the fork this tool use came from".into(),
        ));
    }
    let tool = request.tool.as_str();
    if !ceiling.allowed_tools.contains(&tool) || ceiling.denied_capabilities.contains(&tool) {
        return Err((
            "fork-tool-not-permitted",
            format!("a fork may not use {tool}"),
        ));
    }
    Ok(())
}
