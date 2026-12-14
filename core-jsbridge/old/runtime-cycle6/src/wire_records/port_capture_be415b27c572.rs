#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_16_N_9_T_Capture_V0_f_kind, V0 => "absent");
crate::named_wire_record!(N_9_T_Capture_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_16_N_9_T_Capture_V0_f_kind,
});
crate::wire_choices!(N_16_N_9_T_Capture_V1_f_kind, V0 => "oversized");
crate::named_wire_record!(N_9_T_Capture_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_16_N_9_T_Capture_V1_f_kind,
});
crate::wire_choices!(N_16_N_9_T_Capture_V2_f_kind, V0 => "file");
crate::named_wire_record!(N_9_T_Capture_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_16_N_9_T_Capture_V2_f_kind,
    #[serde(rename = "file", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_file: WireText,
    #[serde(rename = "binary", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_binary: bool,
});
crate::tagged_wire_union!(T_Capture, "kind",
    V0(N_9_T_Capture_V0) => ["absent"],
    V1(N_9_T_Capture_V1) => ["oversized"],
    V2(N_9_T_Capture_V2) => ["file"],
);
impl T_Capture {
    pub fn from_absent() -> Self { Self::V0(N_9_T_Capture_V0 { f_kind: N_16_N_9_T_Capture_V0_f_kind::V0 }) }
    pub fn from_oversized() -> Self { Self::V1(N_9_T_Capture_V1 { f_kind: N_16_N_9_T_Capture_V1_f_kind::V0 }) }
    pub fn from_file(f_file: WireText, f_binary: bool) -> Self { Self::V2(N_9_T_Capture_V2 { f_kind: N_16_N_9_T_Capture_V2_f_kind::V0, f_file, f_binary }) }
}
