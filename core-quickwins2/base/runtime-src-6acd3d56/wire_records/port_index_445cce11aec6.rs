#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_SandboxMode, V0 => "read-only", V1 => "workspace-write", V2 => "danger-full-access");
crate::named_wire_record!(T_SandboxExecutionPolicy {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: T_SandboxMode,
    #[serde(rename = "workspaceRoot", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspaceRoot: WireText,
    #[serde(rename = "additionalWritableRoots", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_additionalWritableRoots: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "sessionId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sessionId: MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
});
crate::wire_choices!(T_SandboxEnforcement, V0 => "full", V1 => "partial");
crate::named_wire_record!(T_RunnerFailureRule {
    #[serde(rename = "allowedExitCodes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_allowedExitCodes: MaybeMissing<Vec<WireNumber>>,
    #[serde(rename = "fatalSignatures", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fatalSignatures: Vec<WireText>,
    #[serde(rename = "informationalLines", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_informationalLines: MaybeMissing<Vec<WireText>>,
});
crate::named_wire_record!(T_ConfinedArgv {
    #[serde(rename = "argv", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_argv: Vec<WireText>,
    #[serde(rename = "enforcement", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_enforcement: T_SandboxEnforcement,
    #[serde(rename = "denialSignatures", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_denialSignatures: Vec<WireText>,
    #[serde(rename = "runnerFailureRules", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_runnerFailureRules: Vec<T_RunnerFailureRule>,
});
pub type T_SandboxPreparationErrorCode = crate::contracts::port_index_445cce11aec6::T_SandboxPreparationErrorCode;
pub use crate::wire_records::port_escalation_c790d1278552::T_EscalationOutcome as T_EscalationOutcome;
pub use crate::wire_records::port_escalation_c790d1278552::T_EscalationRequest as T_EscalationRequest;
pub use crate::wire_records::port_escalation_c790d1278552::T_SandboxEscalationErrorCode as T_SandboxEscalationErrorCode;
