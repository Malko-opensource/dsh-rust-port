//! `types.ts`: browser terminal identities, metadata and the screen-stream frames. Serialized field order follows the
//! original's object construction, because a follower's byte budget counts `JSON.stringify(frame)`.
use serde::ser::{SerializeMap, Serializer};
use serde::Serialize;

/// An executable shell verified in the subprocess provider's execution environment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TerminalShell {
    pub path: String,
    pub name: String,
    pub args: Vec<String>,
}

/// Current Session directory and terminal limits (`TerminalEnvironment` of the Remote API).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalEnvironment {
    pub cwd: String,
    pub max_input_bytes: u64,
    pub max_buffered_bytes: u64,
    pub max_cols: u64,
    pub max_rows: u64,
    pub scrollback: u64,
}

/// The party that created a terminal or controls its input.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TerminalParty {
    User,
    Agent,
}

/// Sandbox mode of an agent terminal (member-identical to `SandboxMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum TerminalSandboxMode {
    ReadOnly,
    WorkspaceWrite,
    DangerFullAccess,
}

impl TerminalSandboxMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ReadOnly => "read-only",
            Self::WorkspaceWrite => "workspace-write",
            Self::DangerFullAccess => "danger-full-access",
        }
    }
}

/// Process state of a terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TerminalState {
    Running,
    Exited,
    Failed,
}

/// Host-owned terminal state (`WebTerminalInfo`); `error` follows the other fields, as the original's spread adds it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebTerminalInfo {
    pub id: String,
    pub shell: TerminalShell,
    pub title: String,
    pub cwd: String,
    pub cols: u64,
    pub rows: u64,
    pub state: TerminalState,
    pub exit_code: Option<i64>,
    pub origin: TerminalParty,
    pub control: TerminalParty,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sandbox_mode: Option<TerminalSandboxMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// A newest-relative page request.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TerminalScreenRequest {
    pub offset: f64,
    pub count: f64,
    pub max_bytes: f64,
}

/// Rendered screen text (`TerminalScreenPage`).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalScreenPage {
    pub text: String,
    pub total_lines: f64,
    pub line_begin: f64,
    pub line_end: f64,
    pub truncated: bool,
}

/// `TerminalCreateRequest`.
#[derive(Clone, Debug, PartialEq)]
pub struct TerminalCreateRequest {
    pub shell_path: Option<String>,
    pub id: String,
    pub cols: f64,
    pub rows: f64,
}

/// One Client input command (`TerminalInput`).
#[derive(Clone, Debug, PartialEq)]
pub enum TerminalInput {
    Write {
        sequence: f64,
        data: String,
        typed: Option<bool>,
    },
    Resize {
        sequence: f64,
        cols: f64,
        rows: f64,
    },
}

/// Why an input command was refused without failing the attachment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Refusal {
    ReadOnly,
    NotRunning,
}

/// The carrier's encoded-frame inbox limit (`RemoteUplinkWindow`), passed through as given.
pub type UplinkWindow = serde_json::Value;

/// One frame of an attachment (`TerminalFrame`).
#[derive(Clone, Debug, PartialEq)]
pub enum TerminalFrame {
    Snapshot {
        sequence: u64,
        screen: String,
        info: WebTerminalInfo,
        writable: bool,
        input_window: Option<UplinkWindow>,
    },
    Output {
        sequence: u64,
        data: String,
    },
    State {
        info: WebTerminalInfo,
        writable: bool,
    },
    Ack {
        sequence: u64,
        refusal: Option<Refusal>,
    },
}

impl Serialize for TerminalFrame {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        match self {
            TerminalFrame::Snapshot {
                sequence,
                screen,
                info,
                writable,
                input_window,
            } => {
                map.serialize_entry("type", "snapshot")?;
                map.serialize_entry("sequence", sequence)?;
                map.serialize_entry("screen", screen)?;
                map.serialize_entry("info", info)?;
                map.serialize_entry("writable", writable)?;
                if let Some(window) = input_window {
                    map.serialize_entry("inputWindow", window)?;
                }
            }
            TerminalFrame::Output { sequence, data } => {
                map.serialize_entry("type", "output")?;
                map.serialize_entry("sequence", sequence)?;
                map.serialize_entry("data", data)?;
            }
            TerminalFrame::State { info, writable } => {
                map.serialize_entry("type", "state")?;
                map.serialize_entry("info", info)?;
                map.serialize_entry("writable", writable)?;
            }
            TerminalFrame::Ack { sequence, refusal } => {
                map.serialize_entry("type", "ack")?;
                map.serialize_entry("sequence", sequence)?;
                if let Some(refusal) = refusal {
                    map.serialize_entry("refusal", refusal)?;
                }
            }
        }
        map.end()
    }
}

impl TerminalFrame {
    /// `Buffer.byteLength(JSON.stringify(frame), 'utf8')`.
    pub fn encoded_bytes(&self) -> usize {
        serde_json::to_string(self).map_or(0, |text| text.len())
    }
}

/// Typed Remote failures of the terminal namespace (`RemoteErrorDetailsMap` entries).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RemoteFailure {
    /// `terminal/unavailable`.
    Unavailable(String),
    /// `terminal/control-unavailable` with its reason.
    ControlUnavailable(String, Refusal),
    /// `terminal/limit-reached` with the limit.
    LimitReached(String, u64),
}

impl RemoteFailure {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Unavailable(_) => "terminal/unavailable",
            Self::ControlUnavailable(..) => "terminal/control-unavailable",
            Self::LimitReached(..) => "terminal/limit-reached",
        }
    }

    pub fn message(&self) -> &str {
        match self {
            Self::Unavailable(message)
            | Self::ControlUnavailable(message, _)
            | Self::LimitReached(message, _) => message,
        }
    }

    /// The error's `details` object.
    pub fn details(&self) -> serde_json::Value {
        match self {
            Self::Unavailable(_) => serde_json::json!({}),
            Self::ControlUnavailable(_, reason) => serde_json::json!({ "reason": reason }),
            Self::LimitReached(_, limit) => serde_json::json!({ "limit": limit }),
        }
    }
}
