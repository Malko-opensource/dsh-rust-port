#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_SettingsNamespace = crate::brands::port_types_7e9350a81aed::T_SettingsNamespace;
crate::named_wire_record!(T_SettingsSecretView {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: Vec<WireText>,
    #[serde(rename = "set", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_set: bool,
});
crate::wire_choices!(N_23_T_SettingsNamespaceView_f_applies, V0 => "live");
crate::named_wire_record!(T_SettingsNamespaceView {
    #[serde(rename = "autoGenerate", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_autoGenerate: bool,
    #[serde(rename = "ns", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ns: WireText,
    #[serde(rename = "schema", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_schema: crate::wire_records::port_index_a7bd09005718::T_JsonValue,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: crate::wire_records::port_index_a7bd09005718::T_JsonValue,
    #[serde(rename = "base", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_base: MaybeMissing<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
    #[serde(rename = "user", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_user: MaybeMissing<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
    #[serde(rename = "applies", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_applies: N_23_T_SettingsNamespaceView_f_applies,
    #[serde(rename = "secrets", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_secrets: Vec<T_SettingsSecretView>,
    #[serde(rename = "revision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_revision: WireNumber,
});
crate::wire_choices!(N_28_N_20_T_SettingsPathOpView_V0_f_op, V0 => "set");
crate::named_wire_record!(N_20_T_SettingsPathOpView_V0 {
    #[serde(rename = "op", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_op: N_28_N_20_T_SettingsPathOpView_V0_f_op,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: Vec<WireText>,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: crate::wire_records::port_index_a7bd09005718::T_JsonValue,
});
crate::wire_choices!(N_28_N_20_T_SettingsPathOpView_V1_f_op, V0 => "unset");
crate::named_wire_record!(N_20_T_SettingsPathOpView_V1 {
    #[serde(rename = "op", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_op: N_28_N_20_T_SettingsPathOpView_V1_f_op,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: Vec<WireText>,
});
crate::tagged_wire_union!(T_SettingsPathOpView, "op",
    V0(N_20_T_SettingsPathOpView_V0) => ["set"],
    V1(N_20_T_SettingsPathOpView_V1) => ["unset"],
);
impl T_SettingsPathOpView {
    pub fn from_set(f_path: Vec<WireText>, f_value: crate::wire_records::port_index_a7bd09005718::T_JsonValue) -> Self { Self::V0(N_20_T_SettingsPathOpView_V0 { f_op: N_28_N_20_T_SettingsPathOpView_V0_f_op::V0, f_path, f_value }) }
    pub fn from_unset(f_path: Vec<WireText>) -> Self { Self::V1(N_20_T_SettingsPathOpView_V1 { f_op: N_28_N_20_T_SettingsPathOpView_V1_f_op::V0, f_path }) }
}
crate::named_wire_record!(T_SettingsDescribeValue {
    #[serde(rename = "writable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_writable: bool,
    #[serde(rename = "hasDocument", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hasDocument: bool,
    #[serde(rename = "namespaces", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_namespaces: Vec<T_SettingsNamespaceView>,
});
