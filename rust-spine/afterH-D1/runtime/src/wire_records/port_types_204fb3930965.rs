#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_MarketPluginMetadata {
    #[serde(rename = "category", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_category: MaybeMissing<WireText>,
    #[serde(rename = "keywords", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_keywords: Vec<WireText>,
    #[serde(rename = "labels", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_labels: Vec<WireText>,
    #[serde(rename = "sortKeys", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sortKeys: crate::wire::WireMap<WireNumber>,
});
crate::named_wire_record!(T_MarketRepository {
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "directory", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_directory: MaybeMissing<WireText>,
});
crate::wire_choices!(N_22_N_14_T_MarketSource_V0_f_type, V0 => "npm");
crate::named_wire_record!(N_14_T_MarketSource_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_22_N_14_T_MarketSource_V0_f_type,
    #[serde(rename = "registry", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_registry: MaybeMissing<WireText>,
});
crate::wire_choices!(N_22_N_14_T_MarketSource_V1_f_type, V0 => "git");
crate::named_wire_record!(N_14_T_MarketSource_V1 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_22_N_14_T_MarketSource_V1_f_type,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "commit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_commit: WireText,
    #[serde(rename = "path", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_path: MaybeMissing<WireText>,
});
crate::tagged_wire_union!(T_MarketSource, "type",
    V0(N_14_T_MarketSource_V0) => ["npm"],
    V1(N_14_T_MarketSource_V1) => ["git"],
);
impl T_MarketSource {
    pub fn from_npm(f_registry: MaybeMissing<WireText>) -> Self { Self::V0(N_14_T_MarketSource_V0 { f_type: N_22_N_14_T_MarketSource_V0_f_type::V0, f_registry }) }
    pub fn from_git(f_url: WireText, f_commit: WireText, f_path: MaybeMissing<WireText>) -> Self { Self::V1(N_14_T_MarketSource_V1 { f_type: N_22_N_14_T_MarketSource_V1_f_type::V0, f_url, f_commit, f_path }) }
}
crate::named_wire_record!(T_MarketEngines {
    #[serde(rename = "dsh", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_dsh: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_MarketVersion {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
    #[serde(rename = "publishTimestamp", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_publishTimestamp: WireNumber,
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: T_MarketSource,
    #[serde(rename = "engines", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_engines: T_MarketEngines,
});
crate::named_wire_record!(T_MarketInstallTarget {
    #[serde(rename = "spec", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_spec: WireText,
    #[serde(rename = "registry", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_registry: MaybeMissing<WireText>,
});
