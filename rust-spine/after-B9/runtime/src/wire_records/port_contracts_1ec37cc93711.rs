#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_27_N_19_T_ToolExecutionMode_V0_f_kind, V0 => "parallel");
crate::named_wire_record!(N_19_T_ToolExecutionMode_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_N_19_T_ToolExecutionMode_V0_f_kind,
});
crate::wire_choices!(N_27_N_19_T_ToolExecutionMode_V1_f_kind, V0 => "exclusive");
crate::named_wire_record!(N_19_T_ToolExecutionMode_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_N_19_T_ToolExecutionMode_V1_f_kind,
});
crate::tagged_wire_union!(T_ToolExecutionMode, "kind",
    V0(N_19_T_ToolExecutionMode_V0) => ["parallel"],
    V1(N_19_T_ToolExecutionMode_V1) => ["exclusive"],
);
impl T_ToolExecutionMode {
    pub fn from_parallel() -> Self { Self::V0(N_19_T_ToolExecutionMode_V0 { f_kind: N_27_N_19_T_ToolExecutionMode_V0_f_kind::V0 }) }
    pub fn from_exclusive() -> Self { Self::V1(N_19_T_ToolExecutionMode_V1 { f_kind: N_27_N_19_T_ToolExecutionMode_V1_f_kind::V0 }) }
}
crate::named_wire_record!(T_ToolErrorInfo {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: WireText,
    #[serde(rename = "reason", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reason: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_ToolFailure {
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
    #[serde(rename = "info", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_info: MaybeMissing<T_ToolErrorInfo>,
});
crate::named_wire_record!(T_ToolRestriction {
    #[serde(rename = "allow", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_allow: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "deny", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_deny: MaybeMissing<Vec<WireText>>,
});
crate::named_wire_record!(T_ToolGuardDenial {
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: WireText,
    #[serde(rename = "info", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_info: MaybeMissing<T_ToolErrorInfo>,
});
