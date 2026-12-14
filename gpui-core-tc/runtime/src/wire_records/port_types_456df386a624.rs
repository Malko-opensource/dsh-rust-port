#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_CotTranslationPreferences {
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: crate::wire_records::port_types_1d894d2f058b::T_TranslationProvider,
    #[serde(rename = "targetLanguage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_targetLanguage: WireText,
});
crate::named_wire_record!(T_CotTranslationSnapshot {
    #[serde(rename = "maxTextChars", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxTextChars: WireNumber,
    #[serde(rename = "preferences", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_preferences: T_CotTranslationPreferences,
    #[serde(rename = "availableProviders", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_availableProviders: Vec<crate::wire_records::port_types_1d894d2f058b::T_TranslationProvider>,
});
