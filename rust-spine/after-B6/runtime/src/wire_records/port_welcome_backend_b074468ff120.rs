#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_14_T_WelcomeState_f_themePreference, V0 => "light", V1 => "dark", V2 => "system");
crate::named_wire_record!(T_WelcomeState {
    #[serde(rename = "loggedIn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_loggedIn: bool,
    #[serde(rename = "hasApiKey", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hasApiKey: bool,
    #[serde(rename = "writable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_writable: bool,
    #[serde(rename = "localePreference", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_localePreference: Nullable<WireText>,
    #[serde(rename = "themePreference", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_themePreference: N_14_T_WelcomeState_f_themePreference,
});
