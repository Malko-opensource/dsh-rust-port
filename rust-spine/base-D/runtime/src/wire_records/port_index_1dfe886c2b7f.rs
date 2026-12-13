#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "path", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_path: MaybeMissing<WireText>,
    #[serde(rename = "dshHome", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_dshHome: MaybeMissing<WireText>,
    #[serde(rename = "watch", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_watch: MaybeMissing<bool>,
    #[serde(rename = "debounceMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_debounceMs: MaybeMissing<WireNumber>,
});
