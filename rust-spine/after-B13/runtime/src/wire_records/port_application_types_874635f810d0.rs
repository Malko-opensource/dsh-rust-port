#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_CuaApplicationId = crate::brands::port_application_types_874635f810d0::T_CuaApplicationId;
crate::named_wire_record!(T_CuaApplicationGrant {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_CuaApplicationId,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "executablePath", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_executablePath: MaybeMissing<WireText>,
    #[serde(rename = "iconPath", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_iconPath: MaybeMissing<WireText>,
});
