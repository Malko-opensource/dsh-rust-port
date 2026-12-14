#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_22_N_14_T_HelperLaunch_V0_f_kind, V0 => "node-script");
crate::named_wire_record!(N_14_T_HelperLaunch_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_22_N_14_T_HelperLaunch_V0_f_kind,
    #[serde(rename = "node", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_node: WireText,
    #[serde(rename = "bootstrapPath", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_bootstrapPath: MaybeMissing<WireText>,
    #[serde(rename = "bootstrapHash", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_bootstrapHash: MaybeMissing<WireText>,
});
crate::wire_choices!(N_22_N_14_T_HelperLaunch_V1_f_kind, V0 => "executable");
crate::named_wire_record!(N_14_T_HelperLaunch_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_22_N_14_T_HelperLaunch_V1_f_kind,
});
crate::tagged_wire_union!(T_HelperLaunch, "kind",
    V0(N_14_T_HelperLaunch_V0) => ["node-script"],
    V1(N_14_T_HelperLaunch_V1) => ["executable"],
);
impl T_HelperLaunch {
    pub fn from_executable() -> Self { Self::V1(N_14_T_HelperLaunch_V1 { f_kind: N_22_N_14_T_HelperLaunch_V1_f_kind::V0 }) }
}
crate::named_wire_record!(T_Config {
    #[serde(rename = "host", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_host: WireText,
    #[serde(rename = "launch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_launch: T_HelperLaunch,
    #[serde(rename = "helper", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_helper: WireText,
    #[serde(rename = "helperHash", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_helperHash: WireText,
    #[serde(rename = "workspace", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspace: WireText,
    #[serde(rename = "requestTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_requestTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "maxFrameBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxFrameBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "maxPending", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxPending: MaybeMissing<WireNumber>,
    #[serde(rename = "leaseMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_leaseMs: MaybeMissing<WireNumber>,
});
