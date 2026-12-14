#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "deliveryHistoryDays", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_deliveryHistoryDays: MaybeMissing<WireNumber>,
    #[serde(rename = "deliveryHistoryRecords", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_deliveryHistoryRecords: MaybeMissing<WireNumber>,
    #[serde(rename = "newSessionIntervalSeconds", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_newSessionIntervalSeconds: MaybeMissing<WireNumber>,
});
pub use crate::wire_records::port_domain_451bc2d21071::T_RecurringOccurrence as T_RecurringOccurrence;
