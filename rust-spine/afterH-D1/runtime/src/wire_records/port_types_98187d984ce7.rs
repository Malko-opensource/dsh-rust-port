#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_19_N_11_T_PtcOutput_V0_f_type, V0 => "text");
crate::named_wire_record!(N_11_T_PtcOutput_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_19_N_11_T_PtcOutput_V0_f_type,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::wire_choices!(N_19_N_11_T_PtcOutput_V1_f_type, V0 => "image");
crate::named_wire_record!(N_11_T_PtcOutput_V1 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_19_N_11_T_PtcOutput_V1_f_type,
    #[serde(rename = "attachment", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attachment: crate::wire_records::port_types_ab8501ad3776::T_ImageAttachmentRef,
});
crate::tagged_wire_union!(T_PtcOutput, "type",
    V0(N_11_T_PtcOutput_V0) => ["text"],
    V1(N_11_T_PtcOutput_V1) => ["image"],
);
impl T_PtcOutput {
    pub fn from_text(f_text: WireText) -> Self { Self::V0(N_11_T_PtcOutput_V0 { f_type: N_19_N_11_T_PtcOutput_V0_f_type::V0, f_text }) }
    pub fn from_image(f_attachment: crate::wire_records::port_types_ab8501ad3776::T_ImageAttachmentRef) -> Self { Self::V1(N_11_T_PtcOutput_V1 { f_type: N_19_N_11_T_PtcOutput_V1_f_type::V0, f_attachment }) }
}
crate::wire_choices!(T_PtcProgramFormat, V0 => "function-body", V1 => "repl", V2 => "script", V3 => "scoped-repl");
pub type T_PtcJsonValue = crate::wire_json::WireJson;
crate::named_wire_record!(T_PtcBindingErrorClass {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "memberNameProperty", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_memberNameProperty: WireText,
});
crate::named_wire_record!(T_PtcRunSandbox {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: crate::wire_records::port_index_445cce11aec6::T_SandboxMode,
    #[serde(rename = "denied", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_denied: bool,
    #[serde(rename = "enforcement", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_enforcement: MaybeMissing<crate::wire_records::port_index_445cce11aec6::T_SandboxEnforcement>,
});
crate::wire_choices!(N_15_T_PtcRunFailure_f_kind, V0 => "exception", V1 => "timeout", V2 => "abort", V3 => "worker-exit", V4 => "invalid-output", V5 => "output-limit", V6 => "protocol", V7 => "sandbox-unavailable");
crate::named_wire_record!(T_PtcRunFailure {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_15_T_PtcRunFailure_f_kind,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::named_wire_record!(T_PtcRunResult {
    #[serde(rename = "sandbox", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sandbox: MaybeMissing<T_PtcRunSandbox>,
    #[serde(rename = "value", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_value: MaybeMissing<T_PtcJsonValue>,
    #[serde(rename = "output", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_output: Vec<T_PtcOutput>,
    #[serde(rename = "outputTruncated", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_outputTruncated: MaybeMissing<bool>,
    #[serde(rename = "error", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_error: MaybeMissing<T_PtcRunFailure>,
});
