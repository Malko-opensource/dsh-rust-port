#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_WebTerminalId = crate::brands::port_types_04f60c995fe8::T_WebTerminalId;
crate::wire_choices!(N_24_T_TerminalRetentionFrame_f_type, V0 => "retained");
crate::named_wire_record!(T_TerminalRetentionFrame {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_24_T_TerminalRetentionFrame_f_type,
});
crate::named_wire_record!(T_TerminalShell {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "args", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_args: Vec<WireText>,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
crate::named_wire_record!(T_TerminalEnvironment {
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "maxInputBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxInputBytes: WireNumber,
    #[serde(rename = "maxBufferedBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBufferedBytes: WireNumber,
    #[serde(rename = "maxCols", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxCols: WireNumber,
    #[serde(rename = "maxRows", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRows: WireNumber,
    #[serde(rename = "scrollback", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scrollback: WireNumber,
});
crate::wire_choices!(T_TerminalParty, V0 => "user", V1 => "agent");
crate::wire_choices!(T_TerminalSandboxMode, V0 => "read-only", V1 => "workspace-write", V2 => "danger-full-access");
crate::wire_choices!(N_17_T_WebTerminalInfo_f_state, V0 => "running", V1 => "exited", V2 => "failed");
crate::named_wire_record!(T_WebTerminalInfo {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_WebTerminalId,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "shell", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shell: T_TerminalShell,
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "cols", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cols: WireNumber,
    #[serde(rename = "rows", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rows: WireNumber,
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_17_T_WebTerminalInfo_f_state,
    #[serde(rename = "exitCode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exitCode: Nullable<WireNumber>,
    #[serde(rename = "error", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_error: MaybeMissing<WireText>,
    #[serde(rename = "origin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_origin: T_TerminalParty,
    #[serde(rename = "control", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_control: T_TerminalParty,
    #[serde(rename = "sandboxMode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sandboxMode: MaybeMissing<T_TerminalSandboxMode>,
});
crate::named_wire_record!(T_TerminalScreenRequest {
    #[serde(rename = "offset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_offset: WireNumber,
    #[serde(rename = "count", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_count: WireNumber,
    #[serde(rename = "maxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBytes: WireNumber,
});
crate::named_wire_record!(T_TerminalScreenPage {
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
crate::named_wire_record!(T_TerminalCreateRequest {
    #[serde(rename = "shellPath", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_shellPath: MaybeMissing<WireText>,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_WebTerminalId,
    #[serde(rename = "cols", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cols: WireNumber,
    #[serde(rename = "rows", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rows: WireNumber,
});
crate::wire_choices!(N_23_N_15_T_TerminalInput_V0_f_type, V0 => "write");
crate::named_wire_record!(N_15_T_TerminalInput_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_23_N_15_T_TerminalInput_V0_f_type,
    #[serde(rename = "sequence", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sequence: WireNumber,
    #[serde(rename = "data", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_data: WireText,
    #[serde(rename = "typed", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_typed: MaybeMissing<bool>,
});
crate::wire_choices!(N_23_N_15_T_TerminalInput_V1_f_type, V0 => "resize");
crate::named_wire_record!(N_15_T_TerminalInput_V1 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_23_N_15_T_TerminalInput_V1_f_type,
    #[serde(rename = "sequence", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sequence: WireNumber,
    #[serde(rename = "cols", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cols: WireNumber,
    #[serde(rename = "rows", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rows: WireNumber,
});
crate::tagged_wire_union!(T_TerminalInput, "type",
    V0(N_15_T_TerminalInput_V0) => ["write"],
    V1(N_15_T_TerminalInput_V1) => ["resize"],
);
impl T_TerminalInput {
    pub fn from_write(f_sequence: WireNumber, f_data: WireText, f_typed: MaybeMissing<bool>) -> Self { Self::V0(N_15_T_TerminalInput_V0 { f_type: N_23_N_15_T_TerminalInput_V0_f_type::V0, f_sequence, f_data, f_typed }) }
    pub fn from_resize(f_sequence: WireNumber, f_cols: WireNumber, f_rows: WireNumber) -> Self { Self::V1(N_15_T_TerminalInput_V1 { f_type: N_23_N_15_T_TerminalInput_V1_f_type::V0, f_sequence, f_cols, f_rows }) }
}
crate::wire_choices!(N_23_N_15_T_TerminalFrame_V0_f_type, V0 => "snapshot");
crate::named_wire_record!(N_15_T_TerminalFrame_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_23_N_15_T_TerminalFrame_V0_f_type,
    #[serde(rename = "sequence", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sequence: WireNumber,
    #[serde(rename = "screen", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_screen: WireText,
    #[serde(rename = "info", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_info: T_WebTerminalInfo,
    #[serde(rename = "writable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_writable: bool,
    #[serde(rename = "inputWindow", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_inputWindow: MaybeMissing<crate::wire_records::port_types_985b0253175b::T_RemoteUplinkWindow>,
});
crate::wire_choices!(N_23_N_15_T_TerminalFrame_V1_f_type, V0 => "output");
crate::named_wire_record!(N_15_T_TerminalFrame_V1 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_23_N_15_T_TerminalFrame_V1_f_type,
    #[serde(rename = "sequence", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sequence: WireNumber,
    #[serde(rename = "data", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_data: WireText,
});
crate::wire_choices!(N_23_N_15_T_TerminalFrame_V2_f_type, V0 => "state");
crate::named_wire_record!(N_15_T_TerminalFrame_V2 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_23_N_15_T_TerminalFrame_V2_f_type,
    #[serde(rename = "info", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_info: T_WebTerminalInfo,
    #[serde(rename = "writable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_writable: bool,
});
crate::wire_choices!(N_23_N_15_T_TerminalFrame_V3_f_type, V0 => "ack");
crate::wire_choices!(N_23_N_15_T_TerminalFrame_V3_f_refusal, V0 => "read-only", V1 => "not-running");
crate::named_wire_record!(N_15_T_TerminalFrame_V3 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_23_N_15_T_TerminalFrame_V3_f_type,
    #[serde(rename = "sequence", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sequence: WireNumber,
    #[serde(rename = "refusal", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_refusal: MaybeMissing<N_23_N_15_T_TerminalFrame_V3_f_refusal>,
});
crate::tagged_wire_union!(T_TerminalFrame, "type",
    V0(N_15_T_TerminalFrame_V0) => ["snapshot"],
    V1(N_15_T_TerminalFrame_V1) => ["output"],
    V2(N_15_T_TerminalFrame_V2) => ["state"],
    V3(N_15_T_TerminalFrame_V3) => ["ack"],
);
impl T_TerminalFrame {
    pub fn from_snapshot(f_sequence: WireNumber, f_screen: WireText, f_info: T_WebTerminalInfo, f_writable: bool, f_inputWindow: MaybeMissing<crate::wire_records::port_types_985b0253175b::T_RemoteUplinkWindow>) -> Self { Self::V0(N_15_T_TerminalFrame_V0 { f_type: N_23_N_15_T_TerminalFrame_V0_f_type::V0, f_sequence, f_screen, f_info, f_writable, f_inputWindow }) }
    pub fn from_output(f_sequence: WireNumber, f_data: WireText) -> Self { Self::V1(N_15_T_TerminalFrame_V1 { f_type: N_23_N_15_T_TerminalFrame_V1_f_type::V0, f_sequence, f_data }) }
    pub fn from_state(f_info: T_WebTerminalInfo, f_writable: bool) -> Self { Self::V2(N_15_T_TerminalFrame_V2 { f_type: N_23_N_15_T_TerminalFrame_V2_f_type::V0, f_info, f_writable }) }
    pub fn from_ack(f_sequence: WireNumber, f_refusal: MaybeMissing<N_23_N_15_T_TerminalFrame_V3_f_refusal>) -> Self { Self::V3(N_15_T_TerminalFrame_V3 { f_type: N_23_N_15_T_TerminalFrame_V3_f_type::V0, f_sequence, f_refusal }) }
}
