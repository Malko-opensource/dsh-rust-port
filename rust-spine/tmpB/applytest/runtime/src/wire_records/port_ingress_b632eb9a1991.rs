#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_35_N_27_T_SharedTextureIngressReply_V0_f_kind, V0 => "delivered");
crate::named_wire_record!(N_27_T_SharedTextureIngressReply_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_35_N_27_T_SharedTextureIngressReply_V0_f_kind,
});
crate::wire_choices!(N_35_N_27_T_SharedTextureIngressReply_V1_f_kind, V0 => "failed");
crate::named_wire_record!(N_27_T_SharedTextureIngressReply_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_35_N_27_T_SharedTextureIngressReply_V1_f_kind,
    #[serde(rename = "error", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_error: WireText,
    #[serde(rename = "referenceKept", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_referenceKept: bool,
});
crate::wire_choices!(N_35_N_27_T_SharedTextureIngressReply_V2_f_kind, V0 => "released");
crate::named_wire_record!(N_27_T_SharedTextureIngressReply_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_35_N_27_T_SharedTextureIngressReply_V2_f_kind,
});
crate::wire_choices!(N_35_N_27_T_SharedTextureIngressReply_V3_f_kind, V0 => "invalidated");
crate::named_wire_record!(N_27_T_SharedTextureIngressReply_V3 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_35_N_27_T_SharedTextureIngressReply_V3_f_kind,
});
crate::tagged_wire_union!(T_SharedTextureIngressReply, "kind",
    V0(N_27_T_SharedTextureIngressReply_V0) => ["delivered"],
    V1(N_27_T_SharedTextureIngressReply_V1) => ["failed"],
    V2(N_27_T_SharedTextureIngressReply_V2) => ["released"],
    V3(N_27_T_SharedTextureIngressReply_V3) => ["invalidated"],
);
impl T_SharedTextureIngressReply {
    pub fn from_delivered() -> Self { Self::V0(N_27_T_SharedTextureIngressReply_V0 { f_kind: N_35_N_27_T_SharedTextureIngressReply_V0_f_kind::V0 }) }
    pub fn from_failed(f_error: WireText, f_referenceKept: bool) -> Self { Self::V1(N_27_T_SharedTextureIngressReply_V1 { f_kind: N_35_N_27_T_SharedTextureIngressReply_V1_f_kind::V0, f_error, f_referenceKept }) }
    pub fn from_released() -> Self { Self::V2(N_27_T_SharedTextureIngressReply_V2 { f_kind: N_35_N_27_T_SharedTextureIngressReply_V2_f_kind::V0 }) }
    pub fn from_invalidated() -> Self { Self::V3(N_27_T_SharedTextureIngressReply_V3 { f_kind: N_35_N_27_T_SharedTextureIngressReply_V3_f_kind::V0 }) }
}
