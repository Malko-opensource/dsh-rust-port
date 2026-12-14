#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_ThemePreference = crate::contracts::port_theme_settings_113712965671::T_ThemePreference;
pub type T_FontRole = crate::contracts::port_theme_settings_113712965671::T_FontRole;
crate::named_wire_record!(T_FontSizeSpec {
    #[serde(rename = "field", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_field: WireText,
    #[serde(rename = "variable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_variable: WireText,
    #[serde(rename = "min", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_min: WireNumber,
    #[serde(rename = "max", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_max: WireNumber,
    #[serde(rename = "default", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_default: WireNumber,
});
crate::named_wire_record!(T_FontSizes {
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireNumber,
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: WireNumber,
    #[serde(rename = "terminal", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_terminal: WireNumber,
});
crate::named_wire_record!(T_FontFamilies {
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: WireText,
    #[serde(rename = "terminal", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_terminal: WireText,
});
crate::named_wire_record!(T_ThemeSettings {
    #[serde(rename = "preference", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_preference: T_ThemePreference,
    #[serde(rename = "fontSize", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fontSize: WireNumber,
    #[serde(rename = "codeFontSize", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_codeFontSize: WireNumber,
    #[serde(rename = "terminalFontSize", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_terminalFontSize: WireNumber,
    #[serde(rename = "textFontFamily", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_textFontFamily: WireText,
    #[serde(rename = "codeFontFamily", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_codeFontFamily: WireText,
    #[serde(rename = "terminalFontFamily", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_terminalFontFamily: WireText,
});
