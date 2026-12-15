#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_MarketInstallationStatus, V0 => "not-installed", V1 => "installed", V2 => "update-available", V3 => "different-version", V4 => "provided");
crate::named_wire_record!(T_MarketInstallation {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: T_MarketInstallationStatus,
    #[serde(rename = "installedVersion", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_installedVersion: MaybeMissing<WireText>,
});
crate::named_wire_record!(N_21_T_MarketCompatibility_V0 {
    #[serde(rename = "compatible", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_compatible: True,
});
crate::named_wire_record!(N_21_T_MarketCompatibility_V1 {
    #[serde(rename = "compatible", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_compatible: False,
    #[serde(rename = "runtimeVersion", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_runtimeVersion: WireText,
    #[serde(rename = "requirements", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requirements: crate::wire::WireMap<WireText>,
    #[serde(rename = "exempted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exempted: bool,
});
crate::tagged_wire_union!(T_MarketCompatibility, "compatible", bool;
    V0(N_21_T_MarketCompatibility_V0) => [true],
    V1(N_21_T_MarketCompatibility_V1) => [false],
);
impl T_MarketCompatibility {
    pub fn from_true() -> Self { Self::V0(N_21_T_MarketCompatibility_V0 { f_compatible: crate::wire::LiteralBool::<true> }) }
    pub fn from_false(f_runtimeVersion: WireText, f_requirements: crate::wire::WireMap<WireText>, f_exempted: bool) -> Self { Self::V1(N_21_T_MarketCompatibility_V1 { f_compatible: crate::wire::LiteralBool::<false>, f_runtimeVersion, f_requirements, f_exempted }) }
}
crate::named_wire_record!(T_MarketListingVersion {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
    #[serde(rename = "publishTimestamp", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_publishTimestamp: WireNumber,
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: crate::wire_records::port_types_204fb3930965::T_MarketSource,
    #[serde(rename = "engines", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_engines: crate::wire_records::port_types_204fb3930965::T_MarketEngines,
    #[serde(rename = "install", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_install: crate::wire_records::port_types_204fb3930965::T_MarketInstallTarget,
    #[serde(rename = "compatibility", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_compatibility: T_MarketCompatibility,
    #[serde(rename = "update", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_update: bool,
});
crate::wire_choices!(N_20_N_12_T_MarketSort_V0_f_kind, V0 => "index");
crate::named_wire_record!(N_12_T_MarketSort_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_20_N_12_T_MarketSort_V0_f_kind,
});
crate::wire_choices!(N_20_N_12_T_MarketSort_V1_f_kind, V0 => "relevance");
crate::named_wire_record!(N_12_T_MarketSort_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_20_N_12_T_MarketSort_V1_f_kind,
});
crate::wire_choices!(N_20_N_12_T_MarketSort_V2_f_kind, V0 => "published");
crate::wire_choices!(N_20_N_12_T_MarketSort_V2_f_direction, V0 => "asc", V1 => "desc");
crate::named_wire_record!(N_12_T_MarketSort_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_20_N_12_T_MarketSort_V2_f_kind,
    #[serde(rename = "direction", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_direction: N_20_N_12_T_MarketSort_V2_f_direction,
});
crate::wire_choices!(N_20_N_12_T_MarketSort_V3_f_kind, V0 => "key");
crate::wire_choices!(N_20_N_12_T_MarketSort_V3_f_direction, V0 => "asc", V1 => "desc");
crate::named_wire_record!(N_12_T_MarketSort_V3 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_20_N_12_T_MarketSort_V3_f_kind,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "direction", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_direction: N_20_N_12_T_MarketSort_V3_f_direction,
});
crate::tagged_wire_union!(T_MarketSort, "kind",
    V0(N_12_T_MarketSort_V0) => ["index"],
    V1(N_12_T_MarketSort_V1) => ["relevance"],
    V2(N_12_T_MarketSort_V2) => ["published"],
    V3(N_12_T_MarketSort_V3) => ["key"],
);
impl T_MarketSort {
    pub fn from_index() -> Self { Self::V0(N_12_T_MarketSort_V0 { f_kind: N_20_N_12_T_MarketSort_V0_f_kind::V0 }) }
    pub fn from_relevance() -> Self { Self::V1(N_12_T_MarketSort_V1 { f_kind: N_20_N_12_T_MarketSort_V1_f_kind::V0 }) }
    pub fn from_published(f_direction: N_20_N_12_T_MarketSort_V2_f_direction) -> Self { Self::V2(N_12_T_MarketSort_V2 { f_kind: N_20_N_12_T_MarketSort_V2_f_kind::V0, f_direction }) }
    pub fn from_key(f_id: WireText, f_direction: N_20_N_12_T_MarketSort_V3_f_direction) -> Self { Self::V3(N_12_T_MarketSort_V3 { f_kind: N_20_N_12_T_MarketSort_V3_f_kind::V0, f_id, f_direction }) }
}
crate::named_wire_record!(T_MarketQuery {
    #[serde(rename = "text", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_text: MaybeMissing<WireText>,
    #[serde(rename = "category", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_category: MaybeMissing<WireText>,
    #[serde(rename = "labels", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_labels: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "sort", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sort: T_MarketSort,
    #[serde(rename = "offset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_offset: WireNumber,
    #[serde(rename = "limit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_limit: WireNumber,
    #[serde(rename = "refresh", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_refresh: MaybeMissing<bool>,
    #[serde(rename = "fetchedAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_fetchedAt: MaybeMissing<WireNumber>,
});
pub type T_PluginDetailDocumentId = crate::brands::port_types_c8ea09545682::T_PluginDetailDocumentId;
crate::wire_choices!(T_PluginDetailOrigin, V0 => "locale", V1 => "readme", V2 => "repository");
crate::wire_choices!(N_22_N_14_T_PluginDetail_V0_f_status, V0 => "found");
crate::named_wire_record!(N_14_T_PluginDetail_V0 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_22_N_14_T_PluginDetail_V0_f_status,
    #[serde(rename = "origin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_origin: T_PluginDetailOrigin,
    #[serde(rename = "markdown", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_markdown: WireText,
    #[serde(rename = "document", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_document: T_PluginDetailDocumentId,
});
crate::wire_choices!(N_22_N_14_T_PluginDetail_V1_f_status, V0 => "none");
crate::named_wire_record!(N_14_T_PluginDetail_V1 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_22_N_14_T_PluginDetail_V1_f_status,
});
crate::tagged_wire_union!(T_PluginDetail, "status",
    V0(N_14_T_PluginDetail_V0) => ["found"],
    V1(N_14_T_PluginDetail_V1) => ["none"],
);
impl T_PluginDetail {
    pub fn from_found(f_origin: T_PluginDetailOrigin, f_markdown: WireText, f_document: T_PluginDetailDocumentId) -> Self { Self::V0(N_14_T_PluginDetail_V0 { f_status: N_22_N_14_T_PluginDetail_V0_f_status::V0, f_origin, f_markdown, f_document }) }
    pub fn from_none() -> Self { Self::V1(N_14_T_PluginDetail_V1 { f_status: N_22_N_14_T_PluginDetail_V1_f_status::V0 }) }
}
