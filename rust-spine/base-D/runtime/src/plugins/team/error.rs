//! `TeamError` (packages/team/agent-team/src/error.ts): the typed failure of
//! the Team domain, a `HarnessError` named `TeamError` with a stable code.
use crate::plugins::subagent::error::Failure;
use std::fmt;

/// `new TeamError(message, code, { cause })`.
#[derive(Clone, Debug, PartialEq)]
pub struct TeamError {
    pub code: &'static str,
    pub message: String,
    /// The `cause`'s message, when one was attached.
    pub cause: Option<String>,
}

impl TeamError {
    pub fn new(message: impl Into<String>, code: &'static str) -> Self {
        Self { code, message: message.into(), cause: None }
    }

    pub fn with_cause(mut self, cause: impl Into<String>) -> Self {
        self.cause = Some(cause.into());
        self
    }
}

impl fmt::Display for TeamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

/// What a Team operation rejects with: its own `TeamError`, or a failure it
/// propagates unchanged from the subagent runtime or the Session
/// (`SubagentError` `UNAUTHORIZED`, the caller's `AbortError`, a flush
/// failure of a mode selection).
#[derive(Clone, Debug, PartialEq)]
pub enum TeamFailure {
    Team(TeamError),
    Other(Failure),
}

impl TeamFailure {
    pub fn message(&self) -> String {
        match self {
            TeamFailure::Team(error) => error.message.clone(),
            TeamFailure::Other(failure) => failure.message(),
        }
    }

    /// The `TeamError` code, when this is one.
    pub fn team_code(&self) -> Option<&'static str> {
        match self {
            TeamFailure::Team(error) => Some(error.code),
            TeamFailure::Other(_) => None,
        }
    }
}

impl fmt::Display for TeamFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message())
    }
}

impl From<TeamError> for TeamFailure {
    fn from(error: TeamError) -> Self {
        TeamFailure::Team(error)
    }
}

impl From<Failure> for TeamFailure {
    fn from(failure: Failure) -> Self {
        TeamFailure::Other(failure)
    }
}
