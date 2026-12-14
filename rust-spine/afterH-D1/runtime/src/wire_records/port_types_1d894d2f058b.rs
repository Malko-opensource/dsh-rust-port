#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_AnonymousTranslationProvider, V0 => "google", V1 => "bing");
crate::wire_choices!(T_PaidTranslationProvider, V0 => "deepseek-account", V1 => "deepseek-official");
crate::wire_choices!(T_TranslationProvider, V0 => "google", V1 => "bing", V2 => "deepseek-account", V3 => "deepseek-official");
crate::named_wire_record!(T_TranslationRequest {
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "targetLanguage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_targetLanguage: WireText,
    #[serde(rename = "sourceLanguage", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sourceLanguage: MaybeMissing<WireText>,
    #[serde(rename = "provider", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_provider: MaybeMissing<T_TranslationProvider>,
    #[serde(rename = "sessionId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sessionId: MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
});
crate::named_wire_record!(T_AnonymousTranslationSpec {
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "targetLanguage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_targetLanguage: WireText,
    #[serde(rename = "sourceLanguage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sourceLanguage: WireText,
    #[serde(rename = "sessionId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sessionId: MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: T_AnonymousTranslationProvider,
});
crate::named_wire_record!(T_TranslationIdentity {
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "sourceLanguage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sourceLanguage: WireText,
    #[serde(rename = "targetLanguage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_targetLanguage: WireText,
    #[serde(rename = "recipe", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_recipe: WireText,
});
crate::named_wire_record!(T_TranslationResultRecord {
    #[serde(rename = "requestSeq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestSeq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::wire_choices!(T_TranslationErrorCode, V0 => "TRANSLATION_TEXT_LIMIT", V1 => "TRANSLATION_HTTP_ERROR", V2 => "TRANSLATION_INVALID_RESPONSE", V3 => "TRANSLATION_RESPONSE_LIMIT", V4 => "TRANSLATION_REQUEST_FAILED", V5 => "TRANSLATION_TIMEOUT", V6 => "TRANSLATION_SESSION_REQUIRED", V7 => "TRANSLATION_SESSION_INACTIVE", V8 => "TRANSLATION_STORAGE_ERROR", V9 => "TRANSLATION_UNAVAILABLE");
