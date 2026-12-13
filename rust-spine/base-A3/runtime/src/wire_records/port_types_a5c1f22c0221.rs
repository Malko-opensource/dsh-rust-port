#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_VfsEncoding, V0 => "utf8", V1 => "utf-8");
crate::named_wire_record!(T_VfsStatOptions {
    #[serde(rename = "bigint", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_bigint: MaybeMissing<bool>,
});
crate::named_wire_record!(T_VfsWriteOptions {
    #[serde(rename = "encoding", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_encoding: MaybeMissing<Nullable<T_VfsEncoding>>,
    #[serde(rename = "mode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_mode: MaybeMissing<WireNumber>,
    #[serde(rename = "flag", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_flag: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_VfsSeedOptions {
    #[serde(rename = "mode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_mode: MaybeMissing<WireNumber>,
    #[serde(rename = "mtimeMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_mtimeMs: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_VfsDeferredFile {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "size", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_size: WireNumber,
});
