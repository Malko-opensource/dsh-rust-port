//! Provider-neutral vocabulary (`packages/experimental/forge/src/types.ts`), the parts the
//! registry and the poller read. Snapshot and brief bodies stay JSON values owned by providers.

use super::keys::change_request_key;
use super::schedule::{ChangeRequestState, ChecksRollup, Mergeability, PollStatus};
use serde_json::Value;

/// One repository on a code host, as its provider addresses it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ForgeRepository {
    pub forge: String,
    pub host: String,
    pub owner: String,
    pub name: String,
}

/// One change request (pull or merge request).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ChangeRequestRef {
    pub repository: ForgeRepository,
    pub number: u64,
}

impl ChangeRequestRef {
    /// The canonical, case-insensitive identity (`changeRequestKey`).
    pub fn key(&self) -> String {
        let r = &self.repository;
        change_request_key(&r.forge, &r.host, &r.owner, &r.name, self.number)
    }
}

/// A failed provider read: `unavailable`, `not-found`, `stale`, `too-large`, `unsupported`, ...
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForgeFailure {
    pub code: String,
    pub message: String,
}

impl ForgeFailure {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

/// A snapshot or brief a provider returned, with the fields that pace polling.
#[derive(Clone, Debug, PartialEq)]
pub struct StatusBody {
    pub value: Value,
    pub status: PollStatus,
}

impl StatusBody {
    /// Read `state`, `mergeability`, and `checksRollup` from a provider's JSON body.
    pub fn from_value(value: Value) -> Result<Self, String> {
        let field = |name: &str| {
            value
                .get(name)
                .and_then(Value::as_str)
                .ok_or_else(|| format!("forge: status body lacks {name}"))
        };
        let state = ChangeRequestState::parse(field("state")?).ok_or("forge: unknown state")?;
        let mergeability =
            Mergeability::parse(field("mergeability")?).ok_or("forge: unknown mergeability")?;
        let checks_rollup =
            ChecksRollup::parse(field("checksRollup")?).ok_or("forge: unknown checksRollup")?;
        Ok(Self {
            status: PollStatus {
                state,
                mergeability,
                checks_rollup,
            },
            value,
        })
    }
}

/// What a forge family is called and what it calls a change request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForgeDescription {
    pub forge: String,
    pub label: String,
    pub change_request_noun: String,
}
