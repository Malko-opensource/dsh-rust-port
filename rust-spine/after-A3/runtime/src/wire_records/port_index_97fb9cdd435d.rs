#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "documentsDirectory", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_documentsDirectory: MaybeMissing<WireText>,
    #[serde(rename = "documentsLookupTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_documentsLookupTimeoutMs: MaybeMissing<WireNumber>,
});
