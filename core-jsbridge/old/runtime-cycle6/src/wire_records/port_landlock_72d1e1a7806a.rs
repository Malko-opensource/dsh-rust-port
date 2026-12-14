#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_28_N_20_T_LandlockInvocation_V0_f_kind, V0 => "probe");
crate::named_wire_record!(N_20_T_LandlockInvocation_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_28_N_20_T_LandlockInvocation_V0_f_kind,
});
crate::wire_choices!(N_28_N_20_T_LandlockInvocation_V1_f_kind, V0 => "run");
crate::named_wire_record!(N_20_T_LandlockInvocation_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_28_N_20_T_LandlockInvocation_V1_f_kind,
    #[serde(rename = "readOnly", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_readOnly: Vec<WireText>,
    #[serde(rename = "readWrite", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_readWrite: Vec<WireText>,
    #[serde(rename = "argv", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_argv: Vec<WireText>,
});
crate::tagged_wire_union!(T_LandlockInvocation, "kind",
    V0(N_20_T_LandlockInvocation_V0) => ["probe"],
    V1(N_20_T_LandlockInvocation_V1) => ["run"],
);
impl T_LandlockInvocation {
    pub fn from_probe() -> Self { Self::V0(N_20_T_LandlockInvocation_V0 { f_kind: N_28_N_20_T_LandlockInvocation_V0_f_kind::V0 }) }
    pub fn from_run(f_readOnly: Vec<WireText>, f_readWrite: Vec<WireText>, f_argv: Vec<WireText>) -> Self { Self::V1(N_20_T_LandlockInvocation_V1 { f_kind: N_28_N_20_T_LandlockInvocation_V1_f_kind::V0, f_readOnly, f_readWrite, f_argv }) }
}
