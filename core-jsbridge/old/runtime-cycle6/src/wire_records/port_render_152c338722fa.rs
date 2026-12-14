#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_TruncatedInstruction {
    #[serde(rename = "displayPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_displayPath: WireText,
    #[serde(rename = "originalBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_originalBytes: WireNumber,
    #[serde(rename = "includedBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_includedBytes: WireNumber,
});
crate::named_wire_record!(T_RenderedAgentInstructions {
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "omitted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_omitted: Vec<crate::wire_records::port_files_4b104e93cafb::T_InstructionFile>,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: Vec<T_TruncatedInstruction>,
});
crate::wire_choices!(N_24_T_AgentInstructionChange_f_action, V0 => "set", V1 => "replace", V2 => "remove");
crate::named_wire_record!(T_AgentInstructionChange {
    #[serde(rename = "action", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_action: N_24_T_AgentInstructionChange_f_action,
    #[serde(rename = "scope", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scope: WireText,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "digest", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_digest: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_ChangeRenderItem {
    #[serde(rename = "change", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_change: T_AgentInstructionChange,
    #[serde(rename = "file", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_file: crate::wire_records::port_files_4b104e93cafb::T_LoadedInstructionFile,
});
