#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_WorkspaceFileStat {
    #[serde(rename = "absolutePath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_absolutePath: WireText,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
    #[serde(rename = "bytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_bytes: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_WorkspaceFileRange {
    #[serde(rename = "offset", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_offset: MaybeMissing<WireNumber>,
    #[serde(rename = "limit", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_limit: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_WorkspaceFileText {
    #[serde(rename = "absolutePath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_absolutePath: WireText,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
    #[serde(rename = "bytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_bytes: MaybeMissing<WireNumber>,
    #[serde(rename = "offset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_offset: WireNumber,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "lines", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lines: WireNumber,
    #[serde(rename = "eof", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_eof: bool,
});
crate::named_wire_record!(T_WorkspaceByteRange {
    #[serde(rename = "offset", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_offset: MaybeMissing<WireNumber>,
    #[serde(rename = "length", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_length: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_WorkspaceByteReadOptions {
    #[serde(rename = "range", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_range: MaybeMissing<T_WorkspaceByteRange>,
    #[serde(rename = "baseFile", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_baseFile: MaybeMissing<WireText>,
});
crate::wire_choices!(N_25_T_WorkspaceDirectoryEntry_f_type, V0 => "file", V1 => "directory", V2 => "other");
crate::named_wire_record!(T_WorkspaceDirectoryEntry {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_25_T_WorkspaceDirectoryEntry_f_type,
    #[serde(rename = "size", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_size: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_WorkspaceDirectoryListing {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "entries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_entries: Vec<T_WorkspaceDirectoryEntry>,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
});
crate::named_wire_record!(T_WorkspaceFileSearchRequest {
    #[serde(rename = "query", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_query: WireText,
    #[serde(rename = "excludedPaths", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_excludedPaths: Vec<WireText>,
    #[serde(rename = "includeHidden", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_includeHidden: bool,
    #[serde(rename = "respectGitignore", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_respectGitignore: bool,
});
crate::wire_choices!(N_26_T_WorkspaceFileSearchMatch_f_type, V0 => "file", V1 => "directory", V2 => "other");
crate::named_wire_record!(T_WorkspaceFileSearchMatch {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_26_T_WorkspaceFileSearchMatch_f_type,
});
crate::named_wire_record!(T_WorkspaceFileSearchResult {
    #[serde(rename = "matches", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_matches: Vec<T_WorkspaceFileSearchMatch>,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
    #[serde(rename = "incomplete", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_incomplete: bool,
});
