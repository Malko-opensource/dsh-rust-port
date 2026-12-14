#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "timeZone", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_timeZone: MaybeMissing<WireText>,
    #[serde(rename = "refreshIntervalMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_refreshIntervalMs: MaybeMissing<WireNumber>,
});
