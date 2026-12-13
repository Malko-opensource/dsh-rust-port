#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_22_N_14_T_LaunchConfig_V0_f_kind, V0 => "node-script");
crate::named_wire_record!(N_14_T_LaunchConfig_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_22_N_14_T_LaunchConfig_V0_f_kind,
    #[serde(rename = "executable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_executable: WireText,
    #[serde(rename = "bootstrapPath", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_bootstrapPath: MaybeMissing<WireText>,
});
crate::wire_choices!(N_22_N_14_T_LaunchConfig_V1_f_kind, V0 => "embedded");
crate::named_wire_record!(N_14_T_LaunchConfig_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_22_N_14_T_LaunchConfig_V1_f_kind,
    #[serde(rename = "executable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_executable: WireText,
});
crate::tagged_wire_union!(T_LaunchConfig, "kind",
    V0(N_14_T_LaunchConfig_V0) => ["node-script"],
    V1(N_14_T_LaunchConfig_V1) => ["embedded"],
);
impl T_LaunchConfig {
    pub fn from_embedded(f_executable: WireText) -> Self { Self::V1(N_14_T_LaunchConfig_V1 { f_kind: N_22_N_14_T_LaunchConfig_V1_f_kind::V0, f_executable }) }
}
