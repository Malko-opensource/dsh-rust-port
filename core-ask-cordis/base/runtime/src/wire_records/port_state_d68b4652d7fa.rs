#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_24_T_AgentInstructionSource_f_kind, V0 => "agent-instructions");
crate::wire_choices!(N_24_T_AgentInstructionSource_f_form, V0 => "instructions");
crate::named_wire_record!(T_AgentInstructionSource {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_T_AgentInstructionSource_f_kind,
    #[serde(rename = "form", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_form: N_24_T_AgentInstructionSource_f_form,
    #[serde(rename = "baseline", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_baseline: MaybeMissing<True>,
    #[serde(rename = "baselineIdentity", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_baselineIdentity: MaybeMissing<WireText>,
    #[serde(rename = "changes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_changes: Vec<crate::wire_records::port_render_152c338722fa::T_AgentInstructionChange>,
});
crate::named_wire_record!(T_InstructionVersionState {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: crate::brands::port_types_abcc7d84842f::T_FsVersion,
    #[serde(rename = "digest", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_digest: WireText,
    #[serde(rename = "trimmedDigest", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_trimmedDigest: WireText,
});
crate::named_wire_record!(T_InstructionVersionUpdate {
    #[serde(rename = "change", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_change: crate::wire_records::port_render_152c338722fa::T_AgentInstructionChange,
    #[serde(rename = "state", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_state: MaybeMissing<T_InstructionVersionState>,
});
