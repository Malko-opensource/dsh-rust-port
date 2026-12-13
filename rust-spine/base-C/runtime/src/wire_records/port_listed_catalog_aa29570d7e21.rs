#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_24_N_16_T_CatalogRefusal_V0_f_kind, V0 => "upgrade-required");
crate::named_wire_record!(N_16_T_CatalogRefusal_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_N_16_T_CatalogRefusal_V0_f_kind,
    #[serde(rename = "requiredVersion", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requiredVersion: WireText,
});
crate::wire_choices!(N_24_N_16_T_CatalogRefusal_V1_f_kind, V0 => "unsupported");
crate::named_wire_record!(N_16_T_CatalogRefusal_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_N_16_T_CatalogRefusal_V1_f_kind,
});
crate::tagged_wire_union!(T_CatalogRefusal, "kind",
    V0(N_16_T_CatalogRefusal_V0) => ["upgrade-required"],
    V1(N_16_T_CatalogRefusal_V1) => ["unsupported"],
);
impl T_CatalogRefusal {
    pub fn from_unsupported() -> Self { Self::V1(N_16_T_CatalogRefusal_V1 { f_kind: N_24_N_16_T_CatalogRefusal_V1_f_kind::V0 }) }
}
