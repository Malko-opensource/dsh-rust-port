#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ReminderConfig {
    #[serde(rename = "enabled", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_enabled: MaybeMissing<bool>,
    #[serde(rename = "intervalSteps", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_intervalSteps: MaybeMissing<WireNumber>,
    #[serde(rename = "maxReminderChars", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxReminderChars: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_Config {
    #[serde(rename = "allowParallelInProgress", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_allowParallelInProgress: bool,
    #[serde(rename = "reminder", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reminder: MaybeMissing<T_ReminderConfig>,
});
