#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_CreationSlot, V0 => "sidebar-right", V1 => "page", V2 => "sidebar-left");
crate::named_wire_record!(T_PageDetails {
    #[serde(rename = "slot", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_slot: T_CreationSlot,
    #[serde(rename = "initialContent", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_initialContent: MaybeMissing<WireText>,
});
crate::wire_choices!(T_PagePhase, V0 => "creating", V1 => "installing", V2 => "cancelled", V3 => "installed", V4 => "kept", V5 => "removed", V6 => "failed", V7 => "interrupted", V8 => "unconfirmed");
crate::named_wire_record!(T_PageData {
    #[serde(rename = "slot", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_slot: T_CreationSlot,
    #[serde(rename = "customLocation", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_customLocation: MaybeMissing<WireText>,
    #[serde(rename = "bundleName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_bundleName: MaybeMissing<WireText>,
    #[serde(rename = "application", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_application: MaybeMissing<crate::wire_records::port_types_cf1e3fe8b033::N_14_T_ChangeResult_f_application>,
});
crate::wire_choices!(T_PageVerb, V0 => "create", V1 => "undo", V2 => "cancel", V3 => "restore");
crate::named_wire_record!(T_PageLocation {
    #[serde(rename = "slot", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_slot: T_CreationSlot,
    #[serde(rename = "customLocation", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_customLocation: MaybeMissing<WireText>,
});
