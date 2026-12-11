#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "read", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_read: MaybeMissing<bool>,
    #[serde(rename = "readImage", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_readImage: MaybeMissing<bool>,
    #[serde(rename = "write", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_write: MaybeMissing<bool>,
    #[serde(rename = "edit", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_edit: MaybeMissing<bool>,
    #[serde(rename = "applyPatch", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_applyPatch: MaybeMissing<bool>,
    #[serde(rename = "readLimit", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_readLimit: MaybeMissing<WireNumber>,
    #[serde(rename = "readMaxLineLength", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_readMaxLineLength: MaybeMissing<WireNumber>,
    #[serde(rename = "readMaxBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_readMaxBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "readStreamMinSize", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_readStreamMinSize: MaybeMissing<WireNumber>,
});
