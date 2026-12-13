#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_RecurringOccurrence {
    #[serde(rename = "occurrenceAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_occurrenceAt: WireText,
    #[serde(rename = "nextScheduledAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_nextScheduledAt: MaybeMissing<WireText>,
});
