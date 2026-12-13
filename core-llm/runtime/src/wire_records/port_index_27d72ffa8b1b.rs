#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PresetSpec {
    #[serde(rename = "sandbox", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sandbox: crate::wire_records::port_index_445cce11aec6::T_SandboxMode,
    #[serde(rename = "approval", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_approval: crate::wire_records::port_index_0f5386d38af1::T_ApprovalPolicy,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_KnobState {
    #[serde(rename = "preset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_preset: Nullable<WireText>,
    #[serde(rename = "sandbox", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sandbox: Nullable<crate::wire_records::port_index_445cce11aec6::T_SandboxMode>,
    #[serde(rename = "approval", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_approval: Nullable<crate::wire_records::port_index_0f5386d38af1::T_ApprovalPolicy>,
});
crate::named_wire_record!(T_PermissionSettings {
    #[serde(rename = "defaultPreset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_defaultPreset: WireText,
});
crate::named_wire_record!(T_SessionEvent_e2e3b5210f57 {
    #[serde(rename = "preset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_preset: WireText,
});

pub fn event_SessionEvent_e2e3b5210f57(payload: &T_SessionEvent_e2e3b5210f57) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![112, 101, 114, 109, 105, 115, 115, 105, 111, 110, 47, 112, 114, 101, 115, 101, 116]), payload)
}
