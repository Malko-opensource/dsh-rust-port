#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_SearchErrorCode, V0 => "SEARCH_INVALID_PATTERN", V1 => "SEARCH_FAILED", V2 => "SEARCH_RAW_OUTPUT_OVERFLOW", V3 => "SEARCH_ABORTED");
crate::named_wire_record!(T_RipgrepRun {
    #[serde(rename = "stdout", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stdout: WireText,
    #[serde(rename = "noMatches", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_noMatches: bool,
    #[serde(rename = "workdir", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workdir: WireText,
});
crate::named_wire_record!(T_GrepMatch {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "lineNumber", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lineNumber: WireNumber,
    #[serde(rename = "line", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_line: WireText,
});
