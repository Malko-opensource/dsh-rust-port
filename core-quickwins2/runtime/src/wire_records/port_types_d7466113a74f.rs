#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_WebSearchRequest {
    #[serde(rename = "query", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_query: WireText,
    #[serde(rename = "maxResults", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxResults: MaybeMissing<WireNumber>,
    #[serde(rename = "llmProvider", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_llmProvider: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_WebSearchSource {
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<WireText>,
    #[serde(rename = "snippet", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_snippet: MaybeMissing<WireText>,
    #[serde(rename = "summary", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_summary: MaybeMissing<WireText>,
    #[serde(rename = "publishedAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_publishedAt: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_WebSearchResult {
    #[serde(rename = "content", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_content: MaybeMissing<WireText>,
    #[serde(rename = "sources", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sources: Vec<T_WebSearchSource>,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
});
crate::named_wire_record!(T_WebFetchRequest {
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
});
crate::wire_choices!(N_22_N_14_T_WebFetchBody_V0_f_kind, V0 => "html");
crate::named_wire_record!(N_14_T_WebFetchBody_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_22_N_14_T_WebFetchBody_V0_f_kind,
    #[serde(rename = "content", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_content: WireText,
});
crate::wire_choices!(N_22_N_14_T_WebFetchBody_V1_f_kind, V0 => "text");
crate::named_wire_record!(N_14_T_WebFetchBody_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_22_N_14_T_WebFetchBody_V1_f_kind,
    #[serde(rename = "content", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_content: WireText,
});
crate::tagged_wire_union!(T_WebFetchBody, "kind",
    V0(N_14_T_WebFetchBody_V0) => ["html"],
    V1(N_14_T_WebFetchBody_V1) => ["text"],
);
impl T_WebFetchBody {
    pub fn from_html(f_content: WireText) -> Self { Self::V0(N_14_T_WebFetchBody_V0 { f_kind: N_22_N_14_T_WebFetchBody_V0_f_kind::V0, f_content }) }
    pub fn from_text(f_content: WireText) -> Self { Self::V1(N_14_T_WebFetchBody_V1 { f_kind: N_22_N_14_T_WebFetchBody_V1_f_kind::V0, f_content }) }
}
crate::named_wire_record!(T_WebFetchResult {
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "statusCode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_statusCode: WireNumber,
    #[serde(rename = "body", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_body: T_WebFetchBody,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
});
