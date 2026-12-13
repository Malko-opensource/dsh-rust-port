#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_23_T_PluginReferenceSource_f_kind, V0 => "plugin-reference");
crate::wire_choices!(N_23_T_PluginReferenceSource_f_form, V0 => "recall");
crate::named_wire_record!(N_39_N_23_T_PluginReferenceSource_f_packages_item {
    #[serde(rename = "packageName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packageName: WireText,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
});
crate::named_wire_record!(T_PluginReferenceSource {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_23_T_PluginReferenceSource_f_kind,
    #[serde(rename = "form", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_form: N_23_T_PluginReferenceSource_f_form,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: crate::wire::LiteralInteger<1>,
    #[serde(rename = "packages", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_packages: Vec<N_39_N_23_T_PluginReferenceSource_f_packages_item>,
});
