#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ContactConfig {
    #[serde(rename = "contactFormUrl", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_contactFormUrl: WireText,
    #[serde(rename = "contactSource", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_contactSource: WireText,
});
