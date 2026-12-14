#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_27_N_19_T_GoalToolAuthority_V0_f_kind, V0 => "direct-human");
crate::named_wire_record!(N_19_T_GoalToolAuthority_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_N_19_T_GoalToolAuthority_V0_f_kind,
});
crate::wire_choices!(N_27_N_19_T_GoalToolAuthority_V1_f_kind, V0 => "goal-round");
crate::named_wire_record!(N_19_T_GoalToolAuthority_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_N_19_T_GoalToolAuthority_V1_f_kind,
    #[serde(rename = "goal", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_goal: crate::wire_records::port_types_74a68c3e5545::T_GoalView,
});
crate::tagged_wire_union!(T_GoalToolAuthority, "kind",
    V0(N_19_T_GoalToolAuthority_V0) => ["direct-human"],
    V1(N_19_T_GoalToolAuthority_V1) => ["goal-round"],
);
