#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_LocalCalendarTime {
    #[serde(rename = "year", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_year: WireNumber,
    #[serde(rename = "month", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_month: WireNumber,
    #[serde(rename = "day", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_day: WireNumber,
    #[serde(rename = "hour", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hour: WireNumber,
    #[serde(rename = "minute", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_minute: WireNumber,
    #[serde(rename = "second", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_second: WireNumber,
    #[serde(rename = "millisecond", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_millisecond: WireNumber,
});
crate::wire_choices!(T_InstantRejection, V0 => "not_rfc3339", V1 => "out_of_range", V2 => "not_a_calendar_date", V3 => "invalid_numeric_offset");
crate::wire_choices!(T_LocalCalendarRejection, V0 => "malformed", V1 => "out_of_range", V2 => "not_a_calendar_date");
crate::wire_choices!(T_TimeZoneRejection, V0 => "blank", V1 => "padded", V2 => "not_area_location", V3 => "unsupported", V4 => "not_canonical_shape");
crate::wire_choices!(N_23_N_15_T_InstantResult_V0_f_kind, V0 => "accepted");
crate::named_wire_record!(N_15_T_InstantResult_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_23_N_15_T_InstantResult_V0_f_kind,
    #[serde(rename = "epoch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_epoch: WireNumber,
});
crate::wire_choices!(N_23_N_15_T_InstantResult_V1_f_kind, V0 => "rejected");
crate::named_wire_record!(N_15_T_InstantResult_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_23_N_15_T_InstantResult_V1_f_kind,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: T_InstantRejection,
});
crate::tagged_wire_union!(T_InstantResult, "kind",
    V0(N_15_T_InstantResult_V0) => ["accepted"],
    V1(N_15_T_InstantResult_V1) => ["rejected"],
);
impl T_InstantResult {
    pub fn from_accepted(f_epoch: WireNumber) -> Self { Self::V0(N_15_T_InstantResult_V0 { f_kind: N_23_N_15_T_InstantResult_V0_f_kind::V0, f_epoch }) }
    pub fn from_rejected(f_reason: T_InstantRejection) -> Self { Self::V1(N_15_T_InstantResult_V1 { f_kind: N_23_N_15_T_InstantResult_V1_f_kind::V0, f_reason }) }
}
crate::wire_choices!(N_29_N_21_T_LocalCalendarResult_V0_f_kind, V0 => "accepted");
crate::named_wire_record!(N_21_T_LocalCalendarResult_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_29_N_21_T_LocalCalendarResult_V0_f_kind,
    #[serde(rename = "time", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_time: T_LocalCalendarTime,
});
crate::wire_choices!(N_29_N_21_T_LocalCalendarResult_V1_f_kind, V0 => "rejected");
crate::named_wire_record!(N_21_T_LocalCalendarResult_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_29_N_21_T_LocalCalendarResult_V1_f_kind,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: T_LocalCalendarRejection,
});
crate::tagged_wire_union!(T_LocalCalendarResult, "kind",
    V0(N_21_T_LocalCalendarResult_V0) => ["accepted"],
    V1(N_21_T_LocalCalendarResult_V1) => ["rejected"],
);
impl T_LocalCalendarResult {
    pub fn from_accepted(f_time: T_LocalCalendarTime) -> Self { Self::V0(N_21_T_LocalCalendarResult_V0 { f_kind: N_29_N_21_T_LocalCalendarResult_V0_f_kind::V0, f_time }) }
    pub fn from_rejected(f_reason: T_LocalCalendarRejection) -> Self { Self::V1(N_21_T_LocalCalendarResult_V1 { f_kind: N_29_N_21_T_LocalCalendarResult_V1_f_kind::V0, f_reason }) }
}
