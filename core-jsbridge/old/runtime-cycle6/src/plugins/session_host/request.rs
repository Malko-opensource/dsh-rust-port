//! Wire requests and their validation (`history.ts`, `history/controller.ts`).
use super::error::{Detail, HostError};
use crate::wire::WireText;
use serde::Deserialize;

/// `DEFAULT_MAX_MESSAGES`.
pub const DEFAULT_MAX_MESSAGES: usize = 50;
const MAX_SAFE: f64 = 9_007_199_254_740_991.0;

/// `SessionAddress`.
#[derive(Debug, Clone, PartialEq)]
pub enum Address {
    Session { session_id: WireText },
    Subagent {
        parent_session_id: WireText,
        child_session_id: WireText,
        mode: SubagentMode,
    },
}

// WireText reads its own raw JSON, which an internally tagged enum cannot buffer.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AddressWire {
    kind: String,
    #[serde(default)]
    session_id: Option<WireText>,
    #[serde(default)]
    parent_session_id: Option<WireText>,
    #[serde(default)]
    child_session_id: Option<WireText>,
    #[serde(default)]
    mode: Option<SubagentMode>,
}

impl<'de> Deserialize<'de> for Address {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let wire = AddressWire::deserialize(d)?;
        match (wire.kind.as_str(), wire.session_id, wire.parent_session_id, wire.child_session_id, wire.mode) {
            ("session", Some(session_id), None, None, None) => Ok(Self::Session { session_id }),
            ("subagent", None, Some(parent_session_id), Some(child_session_id), Some(mode)) => {
                Ok(Self::Subagent { parent_session_id, child_session_id, mode })
            }
            _ => Err(D::Error::custom("address does not match a SessionAddress variant")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SubagentMode {
    OneShot,
    Continuable,
    Unknown,
}

impl SubagentMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::OneShot => "one-shot",
            Self::Continuable => "continuable",
            Self::Unknown => "unknown",
        }
    }
}

impl Address {
    /// `addressId`: the Session whose log the address reads.
    pub fn id(&self) -> &WireText {
        match self {
            Self::Session { session_id } => session_id,
            Self::Subagent { child_session_id, .. } => child_session_id,
        }
    }

    /// `rejectNotFound`.
    pub fn not_found(&self) -> HostError {
        match self {
            Self::Session { session_id } => HostError::session_not_found(session_id),
            Self::Subagent { parent_session_id, child_session_id, .. } => {
                HostError::new("subagent/not-found", "subagent is unavailable")
                    .with("parentSessionId", Detail::Text(parent_session_id.clone()))
                    .with("childSessionId", Detail::Text(child_session_id.clone()))
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TurnWindowRequest {
    pub min_messages: f64,
    pub min_turns: f64,
}

/// `SessionPageRequest`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PageRequest {
    pub address: Address,
    #[serde(default)]
    pub through_seq: Option<f64>,
    #[serde(default)]
    pub before_seq: Option<f64>,
    #[serde(default)]
    pub max_messages: Option<f64>,
    #[serde(default)]
    pub turn_window: Option<TurnWindowRequest>,
}

/// `SessionFollowRequest`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FollowRequest {
    pub address: Address,
    #[serde(default)]
    pub activate: Option<bool>,
    #[serde(default)]
    pub assistant_stream: Option<AssistantStreamFlag>,
    #[serde(default)]
    pub max_messages: Option<f64>,
    #[serde(default)]
    pub turn_window: Option<TurnWindowRequest>,
}

/// `assistantStream: true` (the literal is the only accepted value).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AssistantStreamFlag;
impl<'de> Deserialize<'de> for AssistantStreamFlag {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        if bool::deserialize(d)? {
            Ok(Self)
        } else {
            Err(serde::de::Error::custom("assistantStream must be true when present"))
        }
    }
}

/// Validated page window with an explicit message budget.
#[derive(Debug, Clone, PartialEq)]
pub struct Resolved {
    pub through_seq: Option<i64>,
    pub before_seq: Option<u64>,
    pub max_messages: usize,
    pub turn_window: Option<(usize, usize)>,
}

fn safe_integer(value: f64) -> bool {
    value.is_finite() && value.fract() == 0.0 && value.abs() <= MAX_SAFE
}

fn negative_zero(value: f64) -> bool {
    value == 0.0 && value.is_sign_negative()
}

/// `validateHistoryWindow`.
pub fn validate_window(
    max_messages: Option<f64>,
    turn_window: Option<TurnWindowRequest>,
) -> Result<(usize, Option<(usize, usize)>), HostError> {
    if let Some(max) = max_messages {
        if !safe_integer(max) || max <= 0.0 {
            return Err(HostError::bad_request("maxMessages must be a positive safe integer"));
        }
    }
    let budget = max_messages.unwrap_or(DEFAULT_MAX_MESSAGES as f64);
    let window = match turn_window {
        None => None,
        Some(window) => {
            if !safe_integer(window.min_messages)
                || window.min_messages <= 0.0
                || window.min_messages > budget
            {
                return Err(HostError::bad_request(
                    "turnWindow.minMessages must be a positive safe integer no greater than maxMessages",
                ));
            }
            if !safe_integer(window.min_turns) || window.min_turns <= 0.0 {
                return Err(HostError::bad_request(
                    "turnWindow.minTurns must be a positive safe integer",
                ));
            }
            Some((window.min_messages as usize, saturating(window.min_turns)))
        }
    };
    Ok((saturating(budget), window))
}

fn saturating(value: f64) -> usize {
    if value >= usize::MAX as f64 {
        usize::MAX
    } else {
        value as usize
    }
}

/// `resolveHistoryRequest`.
pub fn resolve(
    through_seq: Option<f64>,
    before_seq: Option<f64>,
    max_messages: Option<f64>,
    turn_window: Option<TurnWindowRequest>,
) -> Result<Resolved, HostError> {
    if let Some(through) = through_seq {
        if !safe_integer(through) || through < -1.0 || negative_zero(through) {
            return Err(HostError::bad_request(
                "throughSeq must be an integer greater than or equal to -1",
            ));
        }
    }
    if let Some(before) = before_seq {
        if !safe_integer(before) || before < 0.0 || negative_zero(before) {
            return Err(HostError::bad_request("beforeSeq must be a non-negative safe integer"));
        }
    }
    let (max_messages, turn_window) = validate_window(max_messages, turn_window)?;
    Ok(Resolved {
        through_seq: through_seq.map(|n| n as i64),
        before_seq: before_seq.map(|n| n as u64),
        max_messages,
        turn_window,
    })
}

/// Decode one JSON request; a shape mismatch is the gateway's input failure.
pub fn decode<T: serde::de::DeserializeOwned>(endpoint: &'static str, request: &str) -> Result<T, HostError> {
    serde_json::from_str(request).map_err(|error| {
        HostError::new("gateway/input-invalid", error.to_string())
            .with("endpoint", Detail::Fixed(endpoint))
            .with("field", Detail::Fixed("request"))
    })
}
