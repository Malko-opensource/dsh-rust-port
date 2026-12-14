#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_30_T_ClientRuntimeEvaluateCommand_f_op, V0 => "evaluate");
crate::named_wire_record!(T_ClientRuntimeEvaluateCommand {
    #[serde(rename = "expression", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_expression: WireText,
    #[serde(rename = "context", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_context: MaybeMissing<crate::wire_records::port_operations_e171ed3884d6::T_RuntimeExecutionContext>,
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
    #[serde(rename = "op", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_op: N_30_T_ClientRuntimeEvaluateCommand_f_op,
});
crate::wire_choices!(N_40_T_ClientRuntimeReleaseObjectGroupCommand_f_op, V0 => "release-object-group");
crate::named_wire_record!(T_ClientRuntimeReleaseObjectGroupCommand {
    #[serde(rename = "op", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_op: N_40_T_ClientRuntimeReleaseObjectGroupCommand_f_op,
    #[serde(rename = "objectGroup", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_objectGroup: WireText,
});
crate::wire_choices!(N_45_T_ClientRuntimeGlobalLexicalScopeNamesCommand_f_op, V0 => "global-lexical-scope-names");
crate::named_wire_record!(T_ClientRuntimeGlobalLexicalScopeNamesCommand {
    #[serde(rename = "op", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_op: N_45_T_ClientRuntimeGlobalLexicalScopeNamesCommand_f_op,
});
crate::wire_choices!(N_20_T_ClientRuntimeError_f_code, V0 => "invalid-request", V1 => "object-not-found", V2 => "unsupported", V3 => "timeout", V4 => "result-too-large", V5 => "internal-error");
crate::named_wire_record!(T_ClientRuntimeError {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_20_T_ClientRuntimeError_f_code,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
