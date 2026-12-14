#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_32_N_24_T_BrowserTimeZoneContext_V0_f_kind, V0 => "resolved");
crate::named_wire_record!(N_24_T_BrowserTimeZoneContext_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_32_N_24_T_BrowserTimeZoneContext_V0_f_kind,
    #[serde(rename = "timeZone", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeZone: WireText,
});
crate::wire_choices!(N_32_N_24_T_BrowserTimeZoneContext_V1_f_kind, V0 => "mixed");
crate::named_wire_record!(N_24_T_BrowserTimeZoneContext_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_32_N_24_T_BrowserTimeZoneContext_V1_f_kind,
    #[serde(rename = "timeZones", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeZones: Vec<WireText>,
});
crate::wire_choices!(N_32_N_24_T_BrowserTimeZoneContext_V2_f_kind, V0 => "missing");
crate::named_wire_record!(N_24_T_BrowserTimeZoneContext_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_32_N_24_T_BrowserTimeZoneContext_V2_f_kind,
});
crate::tagged_wire_union!(T_BrowserTimeZoneContext, "kind",
    V0(N_24_T_BrowserTimeZoneContext_V0) => ["resolved"],
    V1(N_24_T_BrowserTimeZoneContext_V1) => ["mixed"],
    V2(N_24_T_BrowserTimeZoneContext_V2) => ["missing"],
);
impl T_BrowserTimeZoneContext {
    pub fn from_resolved(f_timeZone: WireText) -> Self { Self::V0(N_24_T_BrowserTimeZoneContext_V0 { f_kind: N_32_N_24_T_BrowserTimeZoneContext_V0_f_kind::V0, f_timeZone }) }
    pub fn from_mixed(f_timeZones: Vec<WireText>) -> Self { Self::V1(N_24_T_BrowserTimeZoneContext_V1 { f_kind: N_32_N_24_T_BrowserTimeZoneContext_V1_f_kind::V0, f_timeZones }) }
    pub fn from_missing() -> Self { Self::V2(N_24_T_BrowserTimeZoneContext_V2 { f_kind: N_32_N_24_T_BrowserTimeZoneContext_V2_f_kind::V0 }) }
}
