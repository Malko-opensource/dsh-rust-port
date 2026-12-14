#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_28_N_20_T_OpenTurnCloseCause_V0_f_kind, V0 => "interrupted");
crate::named_wire_record!(N_20_T_OpenTurnCloseCause_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_28_N_20_T_OpenTurnCloseCause_V0_f_kind,
});
crate::wire_choices!(N_28_N_20_T_OpenTurnCloseCause_V1_f_kind, V0 => "forked");
crate::named_wire_record!(N_20_T_OpenTurnCloseCause_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_28_N_20_T_OpenTurnCloseCause_V1_f_kind,
});
crate::tagged_wire_union!(T_OpenTurnCloseCause, "kind",
    V0(N_20_T_OpenTurnCloseCause_V0) => ["interrupted"],
    V1(N_20_T_OpenTurnCloseCause_V1) => ["forked"],
);
impl T_OpenTurnCloseCause {
    pub fn from_interrupted() -> Self { Self::V0(N_20_T_OpenTurnCloseCause_V0 { f_kind: N_28_N_20_T_OpenTurnCloseCause_V0_f_kind::V0 }) }
    pub fn from_forked() -> Self { Self::V1(N_20_T_OpenTurnCloseCause_V1 { f_kind: N_28_N_20_T_OpenTurnCloseCause_V1_f_kind::V0 }) }
}
