#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_RuntimeCallFrameEvaluationRequest {
    #[serde(rename = "callFrameId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_callFrameId: WireText,
    #[serde(rename = "expression", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_expression: WireText,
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
    #[serde(rename = "throwOnSideEffect", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_throwOnSideEffect: MaybeMissing<bool>,
    #[serde(rename = "timeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_timeoutMs: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_RuntimeDebuggerEnableRequest {
    #[serde(rename = "maxScriptsCacheSize", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxScriptsCacheSize: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_RuntimeDebuggerResumeRequest {
    #[serde(rename = "terminateOnResume", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_terminateOnResume: MaybeMissing<bool>,
});
