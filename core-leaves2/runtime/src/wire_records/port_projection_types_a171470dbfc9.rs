#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_36_N_28_T_KnownSubagentCatalogFields_V0_f_mode, V0 => "one-shot");
crate::named_wire_record!(N_28_T_KnownSubagentCatalogFields_V0 {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_36_N_28_T_KnownSubagentCatalogFields_V0_f_mode,
    #[serde(rename = "label", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_label: MaybeMissing<WireText>,
});
crate::wire_choices!(N_36_N_28_T_KnownSubagentCatalogFields_V1_f_mode, V0 => "external");
crate::named_wire_record!(N_28_T_KnownSubagentCatalogFields_V1 {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_36_N_28_T_KnownSubagentCatalogFields_V1_f_mode,
    #[serde(rename = "label", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_label: MaybeMissing<WireText>,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
});
crate::wire_choices!(N_36_N_28_T_KnownSubagentCatalogFields_V2_f_mode, V0 => "continuable");
crate::named_wire_record!(N_28_T_KnownSubagentCatalogFields_V2 {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_36_N_28_T_KnownSubagentCatalogFields_V2_f_mode,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
});
crate::tagged_wire_union!(T_KnownSubagentCatalogFields, "mode",
    V0(N_28_T_KnownSubagentCatalogFields_V0) => ["one-shot"],
    V1(N_28_T_KnownSubagentCatalogFields_V1) => ["external"],
    V2(N_28_T_KnownSubagentCatalogFields_V2) => ["continuable"],
);
impl T_KnownSubagentCatalogFields {
    pub fn from_external(f_label: MaybeMissing<WireText>, f_name: MaybeMissing<WireText>) -> Self { Self::V1(N_28_T_KnownSubagentCatalogFields_V1 { f_mode: N_36_N_28_T_KnownSubagentCatalogFields_V1_f_mode::V0, f_label, f_name }) }
    pub fn from_continuable(f_label: WireText, f_name: MaybeMissing<WireText>) -> Self { Self::V2(N_28_T_KnownSubagentCatalogFields_V2 { f_mode: N_36_N_28_T_KnownSubagentCatalogFields_V2_f_mode::V0, f_label, f_name }) }
}
crate::wire_choices!(N_30_N_22_T_SubagentCatalogEntry_V0_f_mode, V0 => "one-shot");
crate::named_wire_record!(N_22_T_SubagentCatalogEntry_V0 {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireNumber,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_30_N_22_T_SubagentCatalogEntry_V0_f_mode,
    #[serde(rename = "label", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_label: MaybeMissing<WireText>,
});
crate::wire_choices!(N_30_N_22_T_SubagentCatalogEntry_V1_f_mode, V0 => "external");
crate::named_wire_record!(N_22_T_SubagentCatalogEntry_V1 {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireNumber,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_30_N_22_T_SubagentCatalogEntry_V1_f_mode,
    #[serde(rename = "label", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_label: MaybeMissing<WireText>,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
});
crate::wire_choices!(N_30_N_22_T_SubagentCatalogEntry_V2_f_mode, V0 => "continuable");
crate::named_wire_record!(N_22_T_SubagentCatalogEntry_V2 {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireNumber,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_30_N_22_T_SubagentCatalogEntry_V2_f_mode,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
});
crate::wire_choices!(N_30_N_22_T_SubagentCatalogEntry_V3_f_mode, V0 => "unknown");
crate::named_wire_record!(N_22_T_SubagentCatalogEntry_V3 {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireNumber,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_30_N_22_T_SubagentCatalogEntry_V3_f_mode,
    #[serde(rename = "label", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_label: MaybeMissing<WireText>,
});
crate::tagged_wire_union!(T_SubagentCatalogEntry, "mode",
    V0(N_22_T_SubagentCatalogEntry_V0) => ["one-shot"],
    V1(N_22_T_SubagentCatalogEntry_V1) => ["external"],
    V2(N_22_T_SubagentCatalogEntry_V2) => ["continuable"],
    V3(N_22_T_SubagentCatalogEntry_V3) => ["unknown"],
);
impl T_SubagentCatalogEntry {
    pub fn from_external(f_id: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_createdAt: WireNumber, f_label: MaybeMissing<WireText>, f_name: MaybeMissing<WireText>) -> Self { Self::V1(N_22_T_SubagentCatalogEntry_V1 { f_id, f_createdAt, f_mode: N_30_N_22_T_SubagentCatalogEntry_V1_f_mode::V0, f_label, f_name }) }
    pub fn from_continuable(f_id: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_createdAt: WireNumber, f_label: WireText, f_name: MaybeMissing<WireText>) -> Self { Self::V2(N_22_T_SubagentCatalogEntry_V2 { f_id, f_createdAt, f_mode: N_30_N_22_T_SubagentCatalogEntry_V2_f_mode::V0, f_label, f_name }) }
    pub fn from_unknown(f_id: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_createdAt: WireNumber, f_label: MaybeMissing<WireText>) -> Self { Self::V3(N_22_T_SubagentCatalogEntry_V3 { f_id, f_createdAt, f_mode: N_30_N_22_T_SubagentCatalogEntry_V3_f_mode::V0, f_label }) }
}
crate::named_wire_record!(N_26_T_SubagentTimingProjection_f_active {
    #[serde(rename = "since", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_since: WireNumber,
    #[serde(rename = "through", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_through: WireNumber,
});
crate::named_wire_record!(T_SubagentTimingProjection {
    #[serde(rename = "settledMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_settledMs: WireNumber,
    #[serde(rename = "active", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_active: MaybeMissing<N_26_T_SubagentTimingProjection_f_active>,
    #[serde(rename = "lastTurnCompleted", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_lastTurnCompleted: MaybeMissing<bool>,
});
crate::wire_choices!(N_36_N_28_T_SubagentIdentityProjection_V0_f_mode, V0 => "one-shot");
crate::named_wire_record!(N_28_T_SubagentIdentityProjection_V0 {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_36_N_28_T_SubagentIdentityProjection_V0_f_mode,
    #[serde(rename = "label", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_label: MaybeMissing<WireText>,
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
});
crate::wire_choices!(N_36_N_28_T_SubagentIdentityProjection_V1_f_mode, V0 => "continuable");
crate::named_wire_record!(N_28_T_SubagentIdentityProjection_V1 {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_36_N_28_T_SubagentIdentityProjection_V1_f_mode,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
});
crate::tagged_wire_union!(T_SubagentIdentityProjection, "mode",
    V0(N_28_T_SubagentIdentityProjection_V0) => ["one-shot"],
    V1(N_28_T_SubagentIdentityProjection_V1) => ["continuable"],
);
impl T_SubagentIdentityProjection {
    pub fn from_continuable(f_label: WireText, f_seq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq) -> Self { Self::V1(N_28_T_SubagentIdentityProjection_V1 { f_mode: N_36_N_28_T_SubagentIdentityProjection_V1_f_mode::V0, f_label, f_seq }) }
}
