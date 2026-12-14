#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_ApiKeyRejection, V0 => "empty", V1 => "illegalCharacters");
crate::named_wire_record!(N_13_T_ApiKeyCheck_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: WireText,
});
crate::named_wire_record!(N_13_T_ApiKeyCheck_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: T_ApiKeyRejection,
});
crate::tagged_wire_union!(T_ApiKeyCheck, "ok", bool;
    V0(N_13_T_ApiKeyCheck_V0) => [true],
    V1(N_13_T_ApiKeyCheck_V1) => [false],
);
impl T_ApiKeyCheck {
    pub fn from_true(f_value: WireText) -> Self { Self::V0(N_13_T_ApiKeyCheck_V0 { f_ok: crate::wire::LiteralBool::<true>, f_value }) }
    pub fn from_false(f_reason: T_ApiKeyRejection) -> Self { Self::V1(N_13_T_ApiKeyCheck_V1 { f_ok: crate::wire::LiteralBool::<false>, f_reason }) }
}
