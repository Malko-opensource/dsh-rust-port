#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_WatchFileOptions {
    #[serde(rename = "persistent", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_persistent: MaybeMissing<bool>,
    #[serde(rename = "interval", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_interval: MaybeMissing<WireNumber>,
    #[serde(rename = "bigint", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_bigint: MaybeMissing<bool>,
});
