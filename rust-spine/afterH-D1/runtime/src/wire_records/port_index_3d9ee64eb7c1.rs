#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(N_8_T_Config_f_shell {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "args", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_args: Vec<WireText>,
});
crate::named_wire_record!(T_Config {
    #[serde(rename = "shell", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_shell: MaybeMissing<N_8_T_Config_f_shell>,
    #[serde(rename = "shellCandidates", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shellCandidates: Vec<WireText>,
    #[serde(rename = "maxTerminals", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxTerminals: WireNumber,
    #[serde(rename = "maxAgentTerminals", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxAgentTerminals: WireNumber,
    #[serde(rename = "maxCols", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxCols: WireNumber,
    #[serde(rename = "maxRows", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRows: WireNumber,
    #[serde(rename = "scrollback", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scrollback: WireNumber,
    #[serde(rename = "maxBufferedBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBufferedBytes: WireNumber,
    #[serde(rename = "maxInputBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxInputBytes: WireNumber,
    #[serde(rename = "disposeGraceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_disposeGraceMs: WireNumber,
    #[serde(rename = "unattendedTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_unattendedTimeoutMs: WireNumber,
    #[serde(rename = "activityPollIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_activityPollIntervalMs: WireNumber,
    #[serde(rename = "cleanupRetryMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cleanupRetryMs: WireNumber,
});
pub use crate::wire_records::port_agent_7d9cadee3970::T_AgentTerminalErrorCode as T_AgentTerminalErrorCode;
pub use crate::wire_records::port_agent_7d9cadee3970::T_AgentTerminalRequest as T_AgentTerminalRequest;
