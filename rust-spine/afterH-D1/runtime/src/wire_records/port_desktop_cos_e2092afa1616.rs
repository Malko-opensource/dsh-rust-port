#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DesktopCosCredentials {
    #[serde(rename = "secretId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_secretId: WireText,
    #[serde(rename = "secretKey", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_secretKey: WireText,
});
