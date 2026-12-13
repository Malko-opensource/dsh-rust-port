#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_WebSearchResultItem {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: WireText,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<Nullable<WireText>>,
    #[serde(rename = "page_age", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_page_age: MaybeMissing<Nullable<WireText>>,
    #[serde(rename = "snippet", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_snippet: MaybeMissing<Nullable<WireText>>,
});
crate::wire_choices!(N_26_T_WebSearchToolResultBlock_f_type, V0 => "web_search_tool_result");
crate::named_wire_record!(T_WebSearchToolResultBlock {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_26_T_WebSearchToolResultBlock_f_type,
    #[serde(rename = "content", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_content: MaybeMissing<Vec<T_WebSearchResultItem>>,
});
crate::named_wire_record!(T_CitationLocation {
    #[serde(rename = "type", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_type: MaybeMissing<WireText>,
    #[serde(rename = "url", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_url: MaybeMissing<Nullable<WireText>>,
    #[serde(rename = "cited_text", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cited_text: MaybeMissing<Nullable<WireText>>,
});
crate::wire_choices!(N_11_T_TextBlock_f_type, V0 => "text");
crate::named_wire_record!(T_TextBlock {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_11_T_TextBlock_f_type,
    #[serde(rename = "text", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_text: MaybeMissing<Nullable<WireText>>,
    #[serde(rename = "citations", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_citations: MaybeMissing<Vec<T_CitationLocation>>,
});
crate::named_wire_record!(N_29_N_16_T_AnthropicError_f_error_Object {
    #[serde(rename = "message", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_message: MaybeMissing<WireText>,
});
crate::wire_shape_union!(N_16_T_AnthropicError_f_error, Object(N_29_N_16_T_AnthropicError_f_error_Object), Text(WireText));
crate::named_wire_record!(T_AnthropicError {
    #[serde(rename = "error", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_error: MaybeMissing<N_16_T_AnthropicError_f_error>,
    #[serde(rename = "message", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_message: MaybeMissing<WireText>,
});
