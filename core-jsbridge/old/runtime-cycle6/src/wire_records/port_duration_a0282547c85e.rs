#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DurationParts {
    #[serde(rename = "days", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_days: WireNumber,
    #[serde(rename = "hours", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hours: WireNumber,
    #[serde(rename = "minutes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_minutes: WireNumber,
    #[serde(rename = "seconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seconds: WireNumber,
    #[serde(rename = "milliseconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_milliseconds: WireNumber,
});
