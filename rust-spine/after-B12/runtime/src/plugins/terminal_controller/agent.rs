//! `agent.ts`: typed refusals of agent terminal operations. The agent handle itself arrives with the controller.

/// Why an agent operation on a terminal was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentTerminalErrorCode {
    UserControl,
    NotRunning,
    Unavailable,
}

impl AgentTerminalErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::UserControl => "user-control",
            Self::NotRunning => "not-running",
            Self::Unavailable => "unavailable",
        }
    }
}

/// `AgentTerminalError` (`name` is `AgentTerminalError`); the terminal and its other attachments are unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentTerminalError {
    pub code: AgentTerminalErrorCode,
    pub message: String,
}

impl AgentTerminalError {
    pub const NAME: &'static str = "AgentTerminalError";

    pub fn user_control() -> Self {
        Self {
            code: AgentTerminalErrorCode::UserControl,
            message: "The user has taken over this terminal".into(),
        }
    }
    pub fn not_running() -> Self {
        Self {
            code: AgentTerminalErrorCode::NotRunning,
            message: "The terminal is not running".into(),
        }
    }
    pub fn unavailable() -> Self {
        Self {
            code: AgentTerminalErrorCode::Unavailable,
            message: "The terminal was closed".into(),
        }
    }
}
