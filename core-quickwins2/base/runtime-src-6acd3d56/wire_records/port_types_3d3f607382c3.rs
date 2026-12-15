#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PluginDetails {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
crate::wire_choices!(T_PluginPhase, V0 => "enabled", V1 => "already-enabled", V2 => "failed", V3 => "unconfirmed");
crate::wire_choices!(N_12_T_PluginData_f_application, V0 => "restart-required");
crate::named_wire_record!(T_PluginData {
    #[serde(rename = "application", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_application: MaybeMissing<N_12_T_PluginData_f_application>,
    #[serde(rename = "errorCode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_errorCode: MaybeMissing<crate::wire_records::port_types_cf1e3fe8b033::N_17_T_ManagementError_f_code>,
    #[serde(rename = "pendingBuilds", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_pendingBuilds: MaybeMissing<Vec<WireText>>,
});
