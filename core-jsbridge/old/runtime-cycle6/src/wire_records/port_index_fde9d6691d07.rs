#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "subagentProvider", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_subagentProvider: MaybeMissing<WireText>,
    #[serde(rename = "maxRounds", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxRounds: MaybeMissing<WireNumber>,
    #[serde(rename = "maxHandoffChars", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxHandoffChars: MaybeMissing<WireNumber>,
    #[serde(rename = "maxResultChars", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxResultChars: MaybeMissing<WireNumber>,
});
pub use crate::wire_records::port_error_041b027bc4bc::T_RalphErrorCode as T_RalphErrorCode;
