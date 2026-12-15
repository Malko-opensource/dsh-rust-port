#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_BindingResult {
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: crate::wire_records::port_json_wire_c6d0a5240226::T_PtcJsonWire,
    #[serde(rename = "inspection", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_inspection: MaybeMissing<WireText>,
});
crate::named_wire_record!(N_45_N_35_N_17_T_ProgramBootData_f_namespaces_item_f_errorClass {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "memberNameProperty", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_memberNameProperty: WireText,
});
crate::named_wire_record!(N_35_N_17_T_ProgramBootData_f_namespaces_item {
    #[serde(rename = "global", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_global: WireText,
    #[serde(rename = "names", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_names: Vec<WireText>,
    #[serde(rename = "errorClass", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_errorClass: MaybeMissing<N_45_N_35_N_17_T_ProgramBootData_f_namespaces_item_f_errorClass>,
});
crate::named_wire_record!(T_ProgramBootData {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: WireText,
    #[serde(rename = "initialization", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_initialization: MaybeMissing<WireText>,
    #[serde(rename = "programFormat", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_programFormat: MaybeMissing<crate::wire_records::port_types_98187d984ce7::T_PtcProgramFormat>,
    #[serde(rename = "retainsState", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_retainsState: bool,
    #[serde(rename = "discardCompletion", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_discardCompletion: MaybeMissing<bool>,
    #[serde(rename = "namespaces", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_namespaces: Vec<N_35_N_17_T_ProgramBootData_f_namespaces_item>,
    #[serde(rename = "maxOutputBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxOutputBytes: WireNumber,
});
crate::wire_choices!(N_28_N_15_T_ProgramResult_f_error_f_kind, V0 => "exception", V1 => "invalid-output", V2 => "output-limit");
crate::named_wire_record!(N_15_T_ProgramResult_f_error {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_28_N_15_T_ProgramResult_f_error_f_kind,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::named_wire_record!(T_ProgramResult {
    #[serde(rename = "value", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_value: MaybeMissing<crate::wire_records::port_json_wire_c6d0a5240226::T_PtcJsonWire>,
    #[serde(rename = "outputTruncated", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_outputTruncated: MaybeMissing<bool>,
    #[serde(rename = "error", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_error: MaybeMissing<N_15_T_ProgramResult_f_error>,
});
