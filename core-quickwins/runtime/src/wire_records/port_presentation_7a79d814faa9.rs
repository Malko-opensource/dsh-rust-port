#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_ToolCallKind, V0 => "read", V1 => "edit", V2 => "delete", V3 => "move", V4 => "search", V5 => "execute", V6 => "fetch", V7 => "other");
crate::named_wire_record!(T_FileLocation {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "line", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_line: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_FileDiff {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "oldText", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_oldText: Nullable<WireText>,
    #[serde(rename = "newText", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_newText: WireText,
});
crate::wire_choices!(N_18_T_TerminalCallView_f_card, V0 => "terminal");
crate::named_wire_record!(T_TerminalCallView {
    #[serde(rename = "card", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_card: N_18_T_TerminalCallView_f_card,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "cwd", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cwd: MaybeMissing<WireText>,
});
crate::wire_choices!(N_14_T_DiffCallView_f_card, V0 => "diff");
crate::named_wire_record!(T_DiffCallView {
    #[serde(rename = "card", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_card: N_14_T_DiffCallView_f_card,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "diffs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_diffs: Vec<T_FileDiff>,
    #[serde(rename = "locations", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_locations: MaybeMissing<Vec<T_FileLocation>>,
});
crate::named_wire_record!(T_ReadFileLine {
    #[serde(rename = "number", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_number: WireNumber,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::wire_choices!(N_20_T_TerminalResultView_f_card, V0 => "terminal");
crate::named_wire_record!(T_TerminalResultView {
    #[serde(rename = "card", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_card: N_20_T_TerminalResultView_f_card,
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<WireText>,
    #[serde(rename = "output", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_output: MaybeMissing<WireText>,
    #[serde(rename = "exitCode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_exitCode: MaybeMissing<WireNumber>,
    #[serde(rename = "signal", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_signal: MaybeMissing<WireText>,
});
crate::wire_choices!(N_16_T_DiffResultView_f_card, V0 => "diff");
crate::named_wire_record!(T_DiffResultView {
    #[serde(rename = "card", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_card: N_16_T_DiffResultView_f_card,
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<WireText>,
    #[serde(rename = "diffs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_diffs: Vec<T_FileDiff>,
});
crate::named_wire_record!(T_SearchLineMatch {
    #[serde(rename = "lineNumber", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lineNumber: WireNumber,
    #[serde(rename = "line", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_line: WireText,
});
crate::named_wire_record!(T_SearchFileMatches {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "matches", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_matches: Vec<T_SearchLineMatch>,
});
crate::wire_choices!(N_25_T_SearchMatchesResultView_f_card, V0 => "search");
crate::wire_choices!(N_25_T_SearchMatchesResultView_f_shape, V0 => "matches");
crate::named_wire_record!(T_SearchMatchesResultView {
    #[serde(rename = "card", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_card: N_25_T_SearchMatchesResultView_f_card,
    #[serde(rename = "shape", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shape: N_25_T_SearchMatchesResultView_f_shape,
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<WireText>,
    #[serde(rename = "files", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_files: Vec<T_SearchFileMatches>,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
    #[serde(rename = "total", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_total: WireNumber,
});
crate::wire_choices!(N_23_T_SearchPathsResultView_f_card, V0 => "search");
crate::wire_choices!(N_23_T_SearchPathsResultView_f_shape, V0 => "paths");
crate::named_wire_record!(T_SearchPathsResultView {
    #[serde(rename = "card", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_card: N_23_T_SearchPathsResultView_f_card,
    #[serde(rename = "shape", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shape: N_23_T_SearchPathsResultView_f_shape,
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<WireText>,
    #[serde(rename = "paths", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_paths: Vec<WireText>,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
    #[serde(rename = "total", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_total: WireNumber,
});
crate::tagged_wire_union!(T_SearchResultView, "shape",
    V0(T_SearchMatchesResultView) => ["matches"],
    V1(T_SearchPathsResultView) => ["paths"],
);
crate::named_wire_record!(T_WebSource {
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<WireText>,
    #[serde(rename = "snippet", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_snippet: MaybeMissing<WireText>,
    #[serde(rename = "publishedAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_publishedAt: MaybeMissing<WireText>,
});
crate::wire_choices!(N_21_T_WebSearchResultView_f_card, V0 => "web");
crate::wire_choices!(N_21_T_WebSearchResultView_f_kind, V0 => "search");
crate::named_wire_record!(T_WebSearchResultView {
    #[serde(rename = "card", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_card: N_21_T_WebSearchResultView_f_card,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_21_T_WebSearchResultView_f_kind,
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<WireText>,
    #[serde(rename = "sources", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sources: Vec<T_WebSource>,
    #[serde(rename = "answer", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_answer: MaybeMissing<WireText>,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
});
crate::wire_choices!(N_20_T_WebFetchResultView_f_card, V0 => "web");
crate::wire_choices!(N_20_T_WebFetchResultView_f_kind, V0 => "fetch");
crate::named_wire_record!(T_WebFetchResultView {
    #[serde(rename = "card", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_card: N_20_T_WebFetchResultView_f_card,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_20_T_WebFetchResultView_f_kind,
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<WireText>,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "statusCode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_statusCode: WireNumber,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
});
crate::tagged_wire_union!(T_WebResultView, "kind",
    V0(T_WebSearchResultView) => ["search"],
    V1(T_WebFetchResultView) => ["fetch"],
);
