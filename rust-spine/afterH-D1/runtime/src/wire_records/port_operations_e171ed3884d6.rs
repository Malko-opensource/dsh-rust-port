#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_33_N_25_T_RuntimeExecutionContext_V0_f_kind, V0 => "numeric");
crate::named_wire_record!(N_25_T_RuntimeExecutionContext_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_33_N_25_T_RuntimeExecutionContext_V0_f_kind,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireNumber,
});
crate::wire_choices!(N_33_N_25_T_RuntimeExecutionContext_V1_f_kind, V0 => "unique");
crate::named_wire_record!(N_25_T_RuntimeExecutionContext_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_33_N_25_T_RuntimeExecutionContext_V1_f_kind,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
});
crate::tagged_wire_union!(T_RuntimeExecutionContext, "kind",
    V0(N_25_T_RuntimeExecutionContext_V0) => ["numeric"],
    V1(N_25_T_RuntimeExecutionContext_V1) => ["unique"],
);
impl T_RuntimeExecutionContext {
    pub fn from_numeric(f_id: WireNumber) -> Self { Self::V0(N_25_T_RuntimeExecutionContext_V0 { f_kind: N_33_N_25_T_RuntimeExecutionContext_V0_f_kind::V0, f_id }) }
    pub fn from_unique(f_id: WireText) -> Self { Self::V1(N_25_T_RuntimeExecutionContext_V1 { f_kind: N_33_N_25_T_RuntimeExecutionContext_V1_f_kind::V0, f_id }) }
}
crate::named_wire_record!(T_RuntimeEvaluateRequest {
    #[serde(rename = "expression", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_expression: WireText,
    #[serde(rename = "context", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_context: MaybeMissing<T_RuntimeExecutionContext>,
    #[serde(rename = "objectGroup", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_objectGroup: MaybeMissing<WireText>,
    #[serde(rename = "includeCommandLineAPI", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_includeCommandLineAPI: MaybeMissing<bool>,
    #[serde(rename = "silent", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_silent: MaybeMissing<bool>,
    #[serde(rename = "returnByValue", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_returnByValue: MaybeMissing<bool>,
    #[serde(rename = "generatePreview", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_generatePreview: MaybeMissing<bool>,
    #[serde(rename = "userGesture", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_userGesture: MaybeMissing<bool>,
    #[serde(rename = "awaitPromise", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_awaitPromise: MaybeMissing<bool>,
    #[serde(rename = "disableBreaks", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_disableBreaks: MaybeMissing<bool>,
    #[serde(rename = "replMode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_replMode: MaybeMissing<bool>,
    #[serde(rename = "allowUnsafeEvalBlockedByCSP", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_allowUnsafeEvalBlockedByCSP: MaybeMissing<bool>,
    #[serde(rename = "throwOnSideEffect", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_throwOnSideEffect: MaybeMissing<bool>,
    #[serde(rename = "serializationOptions", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_serializationOptions: MaybeMissing<crate::wire_records::port_json_09a4a81a199a::T_InspectorJsonObject>,
    #[serde(rename = "timeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_timeoutMs: MaybeMissing<WireNumber>,
});
