//! `projections.values.subagent` as `validateAddress` reads it: the view of
//! the mounted `subagent` identity unit (`@deepseek-ai/dsh-subagent`
//! `subagentIdentityProjectionDefinition`, registered natively from the
//! spine's `SubagentIdentityProjection`). Without that unit the value is
//! absent and a parent-addressed read is `unsupported`, as in the original;
//! nothing is folded here.
use super::{error::HostError, request::SubagentMode, SessionHost};
use crate::session_history::Snapshot;
use serde_json::Value;

/// The projected identity view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Identity {
    /// `null`: no valid descriptor (missing, malformed or another version).
    Corrupt,
    /// `undefined`: no identity unit is mounted for this read.
    Missing,
    Valid { mode: SubagentMode, seq: u64 },
}

/// `projections.values.subagent` for this read.
pub fn identity(
    snapshot: &Snapshot,
    header: &crate::session_files::Header,
    host: &SessionHost,
) -> Result<Identity, HostError> {
    let Some(registry) = host.projections.as_ref().filter(|registry| registry.has("subagent")) else {
        return Ok(Identity::Missing);
    };
    let baseline = registry.replay_snapshot(header, snapshot).map_err(HostError::internal)?;
    Ok(match baseline.values.get("subagent") {
        None => Identity::Missing,
        Some(raw) => from_view(&serde_json::from_str(raw.get()).map_err(|e| HostError::internal(e.to_string()))?),
    })
}

/// The `subagent` wire view: `null`, or `{mode, label?, seq}`.
fn from_view(view: &Value) -> Identity {
    let mode = match view.get("mode").and_then(Value::as_str) {
        Some("one-shot") => SubagentMode::OneShot,
        Some("continuable") => SubagentMode::Continuable,
        _ => return Identity::Corrupt,
    };
    match view.get("seq").and_then(Value::as_u64) {
        Some(seq) => Identity::Valid { mode, seq },
        None => Identity::Corrupt,
    }
}
