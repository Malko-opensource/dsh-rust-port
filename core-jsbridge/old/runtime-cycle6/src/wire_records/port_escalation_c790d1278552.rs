#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_SandboxEscalationErrorCode = crate::contracts::port_escalation_c790d1278552::T_SandboxEscalationErrorCode;
crate::wire_choices!(T_EscalationOutcome, V0 => "allowed-once", V1 => "rejected", V2 => "cancelled", V3 => "unavailable");
crate::named_wire_record!(T_EscalationRequest {
    #[serde(rename = "requestedMode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestedMode: WireText,
    #[serde(rename = "justification", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_justification: WireText,
    #[serde(rename = "effectiveMode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_effectiveMode: crate::wire_records::port_index_445cce11aec6::T_SandboxMode,
    #[serde(rename = "subject", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_subject: WireText,
});
