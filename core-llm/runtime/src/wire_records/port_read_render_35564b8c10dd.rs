#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ReadWindow {
    #[serde(rename = "offset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_offset: WireNumber,
    #[serde(rename = "limit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_limit: WireNumber,
    #[serde(rename = "maxLineLength", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxLineLength: WireNumber,
    #[serde(rename = "maxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBytes: WireNumber,
});
crate::named_wire_record!(T_FileTextLine {
    #[serde(rename = "number", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_number: WireNumber,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::named_wire_record!(T_WindowResult {
    #[serde(rename = "lines", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lines: Vec<T_FileTextLine>,
    #[serde(rename = "totalLines", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_totalLines: WireNumber,
    #[serde(rename = "truncatedByBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncatedByBytes: bool,
});
crate::named_wire_record!(T_FileReadOutcome {
    #[serde(rename = "offset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_offset: WireNumber,
    #[serde(rename = "lines", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lines: Vec<T_FileTextLine>,
    #[serde(rename = "totalLines", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_totalLines: WireNumber,
    #[serde(rename = "truncatedByBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_truncatedByBytes: MaybeMissing<True>,
});
crate::named_wire_record!(T_FsReadMeta {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "offset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_offset: WireNumber,
    #[serde(rename = "lines", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lines: Vec<T_FileTextLine>,
    #[serde(rename = "totalLines", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_totalLines: WireNumber,
    #[serde(rename = "lang", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_lang: MaybeMissing<WireText>,
});
