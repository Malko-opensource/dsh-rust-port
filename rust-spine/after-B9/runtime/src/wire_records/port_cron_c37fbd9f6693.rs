#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_CronFields {
    #[serde(rename = "expression", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_expression: WireText,
    #[serde(rename = "minutes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_minutes: Vec<WireNumber>,
    #[serde(rename = "hours", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hours: Vec<WireNumber>,
    #[serde(rename = "daysOfMonth", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_daysOfMonth: Vec<WireNumber>,
    #[serde(rename = "months", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_months: Vec<WireNumber>,
    #[serde(rename = "daysOfWeek", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_daysOfWeek: Vec<WireNumber>,
    #[serde(rename = "dayOfMonthStar", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_dayOfMonthStar: bool,
    #[serde(rename = "dayOfWeekStar", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_dayOfWeekStar: bool,
});
