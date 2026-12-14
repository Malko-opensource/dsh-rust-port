#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_TerminalSessionIdValue = crate::brands::port_types_9acae1219813::T_TerminalSessionIdValue;
crate::wire_choices!(T_TerminalWaitReason, V0 => "stdin_read", V1 => "inferred_idle", V2 => "timeout", V3 => "session_exit");
crate::wire_choices!(T_TerminalSignal, V0 => "SIGINT", V1 => "SIGTERM", V2 => "SIGKILL", V3 => "SIGTSTP", V4 => "SIGHUP");
crate::named_wire_record!(T_TerminalSpawnRequest {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: WireText,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
    #[serde(rename = "cwd", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cwd: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_TerminalSendRead {
    #[serde(rename = "delta", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_delta: WireText,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
});
crate::named_wire_record!(T_TerminalReadRequest {
    #[serde(rename = "offset", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_offset: MaybeMissing<WireNumber>,
    #[serde(rename = "count", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_count: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_TerminalReadResult {
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "totalLines", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_totalLines: WireNumber,
    #[serde(rename = "lineBegin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lineBegin: WireNumber,
    #[serde(rename = "lineEnd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lineEnd: WireNumber,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
});
crate::named_wire_record!(T_TerminalSignalResult {
    #[serde(rename = "delivered", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_delivered: True,
    #[serde(rename = "targetPgid", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_targetPgid: WireNumber,
});
