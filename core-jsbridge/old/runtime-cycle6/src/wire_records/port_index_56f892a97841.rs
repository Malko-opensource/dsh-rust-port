#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "backendType", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_backendType: MaybeMissing<WireText>,
    #[serde(rename = "timeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_timeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "maxOutputChars", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxOutputChars: MaybeMissing<WireNumber>,
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
});
