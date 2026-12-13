#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "maxLocations", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxLocations: MaybeMissing<WireNumber>,
    #[serde(rename = "maxResultChars", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxResultChars: MaybeMissing<WireNumber>,
    #[serde(rename = "timeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_timeoutMs: MaybeMissing<WireNumber>,
});
