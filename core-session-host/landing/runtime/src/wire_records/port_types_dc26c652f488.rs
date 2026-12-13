#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_ScheduleId = crate::brands::port_types_dc26c652f488::T_ScheduleId;
crate::wire_choices!(N_21_T_AfterScheduleRecord_f_kind, V0 => "after");
crate::named_wire_record!(T_AfterScheduleRecord {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_21_T_AfterScheduleRecord_f_kind,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: WireText,
    #[serde(rename = "afterSeconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_afterSeconds: WireNumber,
    #[serde(rename = "scheduledAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scheduledAt: WireText,
});
crate::wire_choices!(N_18_T_AtScheduleRecord_f_kind, V0 => "at");
crate::named_wire_record!(T_AtScheduleRecord {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_18_T_AtScheduleRecord_f_kind,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: WireText,
    #[serde(rename = "scheduledAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scheduledAt: WireText,
});
crate::wire_choices!(N_21_T_EveryScheduleRecord_f_kind, V0 => "every");
crate::named_wire_record!(T_EveryScheduleRecord {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_21_T_EveryScheduleRecord_f_kind,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: WireText,
    #[serde(rename = "everySeconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_everySeconds: WireNumber,
    #[serde(rename = "scheduledAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scheduledAt: WireText,
});
crate::wire_choices!(N_21_T_DailyScheduleRecord_f_kind, V0 => "daily");
crate::named_wire_record!(T_DailyScheduleRecord {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_21_T_DailyScheduleRecord_f_kind,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: WireText,
    #[serde(rename = "time", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_time: WireText,
    #[serde(rename = "timeZone", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeZone: WireText,
    #[serde(rename = "scheduledAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scheduledAt: WireText,
});
crate::wire_choices!(N_22_T_WeeklyScheduleRecord_f_kind, V0 => "weekly");
crate::named_wire_record!(T_WeeklyScheduleRecord {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_22_T_WeeklyScheduleRecord_f_kind,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: WireText,
    #[serde(rename = "time", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_time: WireText,
    #[serde(rename = "timeZone", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeZone: WireText,
    #[serde(rename = "weekdays", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_weekdays: Vec<WireNumber>,
    #[serde(rename = "scheduledAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scheduledAt: WireText,
});
crate::wire_choices!(N_20_T_CronScheduleRecord_f_kind, V0 => "cron");
crate::named_wire_record!(T_CronScheduleRecord {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_20_T_CronScheduleRecord_f_kind,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: WireText,
    #[serde(rename = "expression", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_expression: WireText,
    #[serde(rename = "timeZone", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeZone: WireText,
    #[serde(rename = "scheduledAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scheduledAt: WireText,
});
crate::named_wire_record!(T_DailyInput {
    #[serde(rename = "time", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_time: WireText,
    #[serde(rename = "time_zone", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_time_zone: WireText,
});
crate::named_wire_record!(T_WeeklyInput {
    #[serde(rename = "time", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_time: WireText,
    #[serde(rename = "time_zone", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_time_zone: WireText,
    #[serde(rename = "weekdays", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_weekdays: Vec<WireNumber>,
});
crate::named_wire_record!(T_CronInput {
    #[serde(rename = "expression", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_expression: WireText,
    #[serde(rename = "time_zone", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_time_zone: WireText,
});
crate::named_wire_record!(T_LocalAtInput {
    #[serde(rename = "date", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_date: WireText,
    #[serde(rename = "time", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_time: WireText,
    #[serde(rename = "time_zone", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_time_zone: WireText,
});
crate::wire_shape_union!(T_AtInput, Text(WireText), Object(T_LocalAtInput));
crate::tagged_wire_union!(T_OneShotScheduleRecord, "kind",
    V0(T_AfterScheduleRecord) => ["after"],
    V1(T_AtScheduleRecord) => ["at"],
);
crate::wire_choices!(N_27_T_LegacyAfterScheduleRecord_f_kind, V0 => "after");
crate::named_wire_record!(T_LegacyAfterScheduleRecord {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_T_LegacyAfterScheduleRecord_f_kind,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: WireText,
    #[serde(rename = "afterSeconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_afterSeconds: WireNumber,
    #[serde(rename = "scheduledAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scheduledAt: WireText,
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<WireText>,
});
crate::wire_choices!(N_24_T_LegacyAtScheduleRecord_f_kind, V0 => "at");
crate::named_wire_record!(T_LegacyAtScheduleRecord {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_T_LegacyAtScheduleRecord_f_kind,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: WireText,
    #[serde(rename = "scheduledAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scheduledAt: WireText,
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<WireText>,
});
crate::wire_choices!(N_27_T_LegacyEveryScheduleRecord_f_kind, V0 => "every");
crate::named_wire_record!(T_LegacyEveryScheduleRecord {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_T_LegacyEveryScheduleRecord_f_kind,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: WireText,
    #[serde(rename = "everySeconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_everySeconds: WireNumber,
    #[serde(rename = "scheduledAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scheduledAt: WireText,
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<WireText>,
});
crate::tagged_wire_union!(T_LegacyScheduleRecord, "kind",
    V0(T_LegacyAfterScheduleRecord) => ["after"],
    V1(T_LegacyAtScheduleRecord) => ["at"],
    V2(T_LegacyEveryScheduleRecord) => ["every"],
);
crate::wire_choices!(N_21_T_RRuleScheduleRecord_f_kind, V0 => "rrule");
crate::named_wire_record!(T_RRuleScheduleRecord {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_21_T_RRuleScheduleRecord_f_kind,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: WireText,
    #[serde(rename = "rrule", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rrule: WireText,
    #[serde(rename = "scheduledAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scheduledAt: WireText,
});
crate::tagged_wire_union!(T_RecurringScheduleRecord, "kind",
    V0(T_EveryScheduleRecord) => ["every"],
    V1(T_DailyScheduleRecord) => ["daily"],
    V2(T_WeeklyScheduleRecord) => ["weekly"],
    V3(T_CronScheduleRecord) => ["cron"],
    V4(T_RRuleScheduleRecord) => ["rrule"],
);
crate::wire_choices!(N_22_T_ScheduleCreateChange_f_operation, V0 => "create");
crate::named_wire_record!(T_ScheduleCreateChange {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: crate::wire::LiteralInteger<1>,
    #[serde(rename = "operation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operation: N_22_T_ScheduleCreateChange_f_operation,
    #[serde(rename = "schedule", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_schedule: T_LegacyScheduleRecord,
});
crate::wire_choices!(N_22_T_ScheduleDeleteChange_f_operation, V0 => "delete");
crate::named_wire_record!(T_ScheduleDeleteChange {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: crate::wire::LiteralInteger<1>,
    #[serde(rename = "operation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operation: N_22_T_ScheduleDeleteChange_f_operation,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
});
crate::wire_choices!(N_31_T_OneShotScheduleDispatchChange_f_operation, V0 => "dispatch");
crate::named_wire_record!(T_OneShotScheduleDispatchChange {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: crate::wire::LiteralInteger<1>,
    #[serde(rename = "operation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operation: N_31_T_OneShotScheduleDispatchChange_f_operation,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
});
crate::wire_choices!(N_29_T_EveryScheduleDispatchChange_f_operation, V0 => "dispatch");
crate::named_wire_record!(T_EveryScheduleDispatchChange {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: crate::wire::LiteralInteger<1>,
    #[serde(rename = "operation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operation: N_29_T_EveryScheduleDispatchChange_f_operation,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "acceptedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_acceptedAt: WireText,
});
crate::wire_choices!(N_20_T_InvalidPromptError_f_code, V0 => "invalid_prompt");
crate::named_wire_record!(T_InvalidPromptError {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_20_T_InvalidPromptError_f_code,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::wire_choices!(N_22_T_InvalidSelectorError_f_code, V0 => "invalid_selector");
crate::named_wire_record!(T_InvalidSelectorError {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_22_T_InvalidSelectorError_f_code,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::wire_choices!(N_18_T_InvalidRuleError_f_code, V0 => "invalid_rule");
crate::named_wire_record!(T_InvalidRuleError {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_18_T_InvalidRuleError_f_code,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::wire_choices!(N_22_T_InvalidTimeZoneError_f_code, V0 => "invalid_time_zone");
crate::named_wire_record!(T_InvalidTimeZoneError {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_22_T_InvalidTimeZoneError_f_code,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::wire_choices!(N_16_T_NotFutureError_f_code, V0 => "not_future");
crate::named_wire_record!(T_NotFutureError {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_16_T_NotFutureError_f_code,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::wire_choices!(N_21_T_TimeOutOfRangeError_f_code, V0 => "time_out_of_range");
crate::named_wire_record!(T_TimeOutOfRangeError {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_21_T_TimeOutOfRangeError_f_code,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::wire_choices!(N_23_T_FrequencyTooHighError_f_code, V0 => "frequency_too_high");
crate::named_wire_record!(T_FrequencyTooHighError {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_23_T_FrequencyTooHighError_f_code,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::wire_choices!(N_22_T_SubagentSessionError_f_code, V0 => "subagent_session");
crate::named_wire_record!(T_SubagentSessionError {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_22_T_SubagentSessionError_f_code,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::wire_choices!(N_23_T_InternalScheduleError_f_code, V0 => "internal_error");
crate::named_wire_record!(T_InternalScheduleError {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_23_T_InternalScheduleError_f_code,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::tagged_wire_union!(T_ScheduleToolError, "code",
    V0(T_InvalidPromptError) => ["invalid_prompt"],
    V1(T_InvalidSelectorError) => ["invalid_selector"],
    V2(T_InvalidRuleError) => ["invalid_rule"],
    V3(T_InvalidTimeZoneError) => ["invalid_time_zone"],
    V4(T_NotFutureError) => ["not_future"],
    V5(T_TimeOutOfRangeError) => ["time_out_of_range"],
    V6(T_FrequencyTooHighError) => ["frequency_too_high"],
    V7(T_SubagentSessionError) => ["subagent_session"],
    V8(T_InternalScheduleError) => ["internal_error"],
);
crate::named_wire_record!(N_22_T_ScheduleDeleteResult_V0 {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "deleted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_deleted: True,
});
crate::wire_choices!(N_30_N_22_T_ScheduleDeleteResult_V1_f_code, V0 => "schedule_not_found");
crate::named_wire_record!(N_22_T_ScheduleDeleteResult_V1 {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "deleted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_deleted: False,
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_30_N_22_T_ScheduleDeleteResult_V1_f_code,
});
crate::tagged_wire_union!(T_ScheduleDeleteResult, "deleted", bool;
    V0(N_22_T_ScheduleDeleteResult_V0) => [true],
    V1(N_22_T_ScheduleDeleteResult_V1) => [false],
);
impl T_ScheduleDeleteResult {
    pub fn from_true(f_id: T_ScheduleId) -> Self { Self::V0(N_22_T_ScheduleDeleteResult_V0 { f_id, f_deleted: crate::wire::LiteralBool::<true> }) }
    pub fn from_false(f_id: T_ScheduleId, f_code: N_30_N_22_T_ScheduleDeleteResult_V1_f_code) -> Self { Self::V1(N_22_T_ScheduleDeleteResult_V1 { f_id, f_deleted: crate::wire::LiteralBool::<false>, f_code }) }
}
crate::named_wire_record!(T_DeliveryRetentionBounds {
    #[serde(rename = "days", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_days: WireNumber,
    #[serde(rename = "records", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_records: WireNumber,
});
crate::tagged_wire_union!(T_ScheduleRecord, "kind",
    V0(T_AfterScheduleRecord) => ["after"],
    V1(T_AtScheduleRecord) => ["at"],
    V2(T_EveryScheduleRecord) => ["every"],
    V3(T_DailyScheduleRecord) => ["daily"],
    V4(T_WeeklyScheduleRecord) => ["weekly"],
    V5(T_CronScheduleRecord) => ["cron"],
    V6(T_RRuleScheduleRecord) => ["rrule"],
);
crate::wire_choices!(N_24_N_16_T_ScheduleTiming_V0_f_kind, V0 => "after");
crate::named_wire_record!(N_16_T_ScheduleTiming_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_N_16_T_ScheduleTiming_V0_f_kind,
    #[serde(rename = "after_seconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_after_seconds: WireNumber,
});
crate::wire_choices!(N_24_N_16_T_ScheduleTiming_V1_f_kind, V0 => "at");
crate::named_wire_record!(N_16_T_ScheduleTiming_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_N_16_T_ScheduleTiming_V1_f_kind,
    #[serde(rename = "at", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_at: T_AtInput,
});
crate::wire_choices!(N_24_N_16_T_ScheduleTiming_V2_f_kind, V0 => "every");
crate::named_wire_record!(N_16_T_ScheduleTiming_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_N_16_T_ScheduleTiming_V2_f_kind,
    #[serde(rename = "every_seconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_every_seconds: WireNumber,
});
crate::wire_choices!(N_24_N_16_T_ScheduleTiming_V3_f_kind, V0 => "daily");
crate::named_wire_record!(N_16_T_ScheduleTiming_V3 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_N_16_T_ScheduleTiming_V3_f_kind,
    #[serde(rename = "daily", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_daily: T_DailyInput,
});
crate::wire_choices!(N_24_N_16_T_ScheduleTiming_V4_f_kind, V0 => "weekly");
crate::named_wire_record!(N_16_T_ScheduleTiming_V4 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_N_16_T_ScheduleTiming_V4_f_kind,
    #[serde(rename = "weekly", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_weekly: T_WeeklyInput,
});
crate::wire_choices!(N_24_N_16_T_ScheduleTiming_V5_f_kind, V0 => "cron");
crate::named_wire_record!(N_16_T_ScheduleTiming_V5 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_N_16_T_ScheduleTiming_V5_f_kind,
    #[serde(rename = "cron", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cron: T_CronInput,
});
crate::wire_choices!(N_24_N_16_T_ScheduleTiming_V6_f_kind, V0 => "rrule");
crate::named_wire_record!(N_16_T_ScheduleTiming_V6 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_N_16_T_ScheduleTiming_V6_f_kind,
    #[serde(rename = "rrule", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rrule: WireText,
});
crate::tagged_wire_union!(T_ScheduleTiming, "kind",
    V0(N_16_T_ScheduleTiming_V0) => ["after"],
    V1(N_16_T_ScheduleTiming_V1) => ["at"],
    V2(N_16_T_ScheduleTiming_V2) => ["every"],
    V3(N_16_T_ScheduleTiming_V3) => ["daily"],
    V4(N_16_T_ScheduleTiming_V4) => ["weekly"],
    V5(N_16_T_ScheduleTiming_V5) => ["cron"],
    V6(N_16_T_ScheduleTiming_V6) => ["rrule"],
);
impl T_ScheduleTiming {
    pub fn from_after(f_after_seconds: WireNumber) -> Self { Self::V0(N_16_T_ScheduleTiming_V0 { f_kind: N_24_N_16_T_ScheduleTiming_V0_f_kind::V0, f_after_seconds }) }
    pub fn from_at(f_at: T_AtInput) -> Self { Self::V1(N_16_T_ScheduleTiming_V1 { f_kind: N_24_N_16_T_ScheduleTiming_V1_f_kind::V0, f_at }) }
    pub fn from_every(f_every_seconds: WireNumber) -> Self { Self::V2(N_16_T_ScheduleTiming_V2 { f_kind: N_24_N_16_T_ScheduleTiming_V2_f_kind::V0, f_every_seconds }) }
    pub fn from_daily(f_daily: T_DailyInput) -> Self { Self::V3(N_16_T_ScheduleTiming_V3 { f_kind: N_24_N_16_T_ScheduleTiming_V3_f_kind::V0, f_daily }) }
    pub fn from_weekly(f_weekly: T_WeeklyInput) -> Self { Self::V4(N_16_T_ScheduleTiming_V4 { f_kind: N_24_N_16_T_ScheduleTiming_V4_f_kind::V0, f_weekly }) }
    pub fn from_cron(f_cron: T_CronInput) -> Self { Self::V5(N_16_T_ScheduleTiming_V5 { f_kind: N_24_N_16_T_ScheduleTiming_V5_f_kind::V0, f_cron }) }
    pub fn from_rrule(f_rrule: WireText) -> Self { Self::V6(N_16_T_ScheduleTiming_V6 { f_kind: N_24_N_16_T_ScheduleTiming_V6_f_kind::V0, f_rrule }) }
}
crate::named_wire_record!(T_ScheduleSessionCreateSpec {
    #[serde(rename = "cwd", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cwd: MaybeMissing<WireText>,
    #[serde(rename = "agentPreset", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_agentPreset: MaybeMissing<WireText>,
});
crate::wire_choices!(N_24_N_16_T_ScheduleTarget_V0_f_kind, V0 => "session");
crate::named_wire_record!(N_16_T_ScheduleTarget_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_N_16_T_ScheduleTarget_V0_f_kind,
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::wire_choices!(N_24_N_16_T_ScheduleTarget_V1_f_kind, V0 => "new_once");
crate::named_wire_record!(N_16_T_ScheduleTarget_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_N_16_T_ScheduleTarget_V1_f_kind,
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "create", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_create: T_ScheduleSessionCreateSpec,
});
crate::wire_choices!(N_24_N_16_T_ScheduleTarget_V2_f_kind, V0 => "new");
crate::named_wire_record!(N_16_T_ScheduleTarget_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_N_16_T_ScheduleTarget_V2_f_kind,
    #[serde(rename = "create", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_create: T_ScheduleSessionCreateSpec,
});
crate::tagged_wire_union!(T_ScheduleTarget, "kind",
    V0(N_16_T_ScheduleTarget_V0) => ["session"],
    V1(N_16_T_ScheduleTarget_V1) => ["new_once"],
    V2(N_16_T_ScheduleTarget_V2) => ["new"],
);
impl T_ScheduleTarget {
    pub fn from_session(f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId) -> Self { Self::V0(N_16_T_ScheduleTarget_V0 { f_kind: N_24_N_16_T_ScheduleTarget_V0_f_kind::V0, f_sessionId }) }
    pub fn from_new_once(f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_create: T_ScheduleSessionCreateSpec) -> Self { Self::V1(N_16_T_ScheduleTarget_V1 { f_kind: N_24_N_16_T_ScheduleTarget_V1_f_kind::V0, f_sessionId, f_create }) }
    pub fn from_new(f_create: T_ScheduleSessionCreateSpec) -> Self { Self::V2(N_16_T_ScheduleTarget_V2 { f_kind: N_24_N_16_T_ScheduleTarget_V2_f_kind::V0, f_create }) }
}
crate::wire_choices!(N_31_N_23_T_ScheduleTargetRequest_V0_f_kind, V0 => "session");
crate::named_wire_record!(N_23_T_ScheduleTargetRequest_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_31_N_23_T_ScheduleTargetRequest_V0_f_kind,
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::wire_choices!(N_31_N_23_T_ScheduleTargetRequest_V1_f_kind, V0 => "new_once");
crate::named_wire_record!(N_23_T_ScheduleTargetRequest_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_31_N_23_T_ScheduleTargetRequest_V1_f_kind,
    #[serde(rename = "create", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_create: MaybeMissing<T_ScheduleSessionCreateSpec>,
});
crate::wire_choices!(N_31_N_23_T_ScheduleTargetRequest_V2_f_kind, V0 => "new");
crate::named_wire_record!(N_23_T_ScheduleTargetRequest_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_31_N_23_T_ScheduleTargetRequest_V2_f_kind,
    #[serde(rename = "create", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_create: MaybeMissing<T_ScheduleSessionCreateSpec>,
});
crate::tagged_wire_union!(T_ScheduleTargetRequest, "kind",
    V0(N_23_T_ScheduleTargetRequest_V0) => ["session"],
    V1(N_23_T_ScheduleTargetRequest_V1) => ["new_once"],
    V2(N_23_T_ScheduleTargetRequest_V2) => ["new"],
);
impl T_ScheduleTargetRequest {
    pub fn from_session(f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId) -> Self { Self::V0(N_23_T_ScheduleTargetRequest_V0 { f_kind: N_31_N_23_T_ScheduleTargetRequest_V0_f_kind::V0, f_sessionId }) }
    pub fn from_new_once(f_create: MaybeMissing<T_ScheduleSessionCreateSpec>) -> Self { Self::V1(N_23_T_ScheduleTargetRequest_V1 { f_kind: N_31_N_23_T_ScheduleTargetRequest_V1_f_kind::V0, f_create }) }
    pub fn from_new(f_create: MaybeMissing<T_ScheduleSessionCreateSpec>) -> Self { Self::V2(N_23_T_ScheduleTargetRequest_V2 { f_kind: N_31_N_23_T_ScheduleTargetRequest_V2_f_kind::V0, f_create }) }
}
crate::named_wire_record!(T_ScheduleDeliveryReceipt {
    #[serde(rename = "scheduledAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scheduledAt: WireText,
    #[serde(rename = "deliveredAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_deliveredAt: WireText,
    #[serde(rename = "messageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_messageId: crate::brands::port_brand_11ab5567af1f::T_MessageId,
    #[serde(rename = "targetSessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_targetSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::named_wire_record!(T_ScheduleDeliveryRecord {
    #[serde(rename = "scheduledAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scheduledAt: WireText,
    #[serde(rename = "deliveredAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_deliveredAt: WireText,
    #[serde(rename = "messageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_messageId: crate::brands::port_brand_11ab5567af1f::T_MessageId,
    #[serde(rename = "targetSessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_targetSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "prompt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_prompt: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_ScheduleDeliveryHistoryRequest {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "limit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_limit: WireNumber,
    #[serde(rename = "before", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_before: MaybeMissing<crate::brands::port_brand_11ab5567af1f::T_MessageId>,
});
crate::named_wire_record!(T_ScheduleDeliveryHistoryPage {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "records", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_records: Vec<T_ScheduleDeliveryRecord>,
    #[serde(rename = "earlierRecordsUnavailable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_earlierRecordsUnavailable: bool,
    #[serde(rename = "earlierRecordsPruned", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_earlierRecordsPruned: bool,
    #[serde(rename = "retention", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_retention: T_DeliveryRetentionBounds,
    #[serde(rename = "nextBefore", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_nextBefore: MaybeMissing<crate::brands::port_brand_11ab5567af1f::T_MessageId>,
});
crate::wire_choices!(N_29_T_ScheduleDeliveryHistoryMiss_f_code, V0 => "schedule_not_found", V1 => "delivery_cursor_not_found");
crate::named_wire_record!(T_ScheduleDeliveryHistoryMiss {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_29_T_ScheduleDeliveryHistoryMiss_f_code,
});
crate::wire_choices!(N_30_N_22_T_ScheduleCatalogEntry_V0_f_kind, V0 => "after");
crate::wire_choices!(N_30_N_22_T_ScheduleCatalogEntry_V0_f_status, V0 => "active", V1 => "paused", V2 => "ended");
crate::named_wire_record!(N_22_T_ScheduleCatalogEntry_V0 {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_30_N_22_T_ScheduleCatalogEntry_V0_f_kind,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: WireText,
    #[serde(rename = "afterSeconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_afterSeconds: WireNumber,
    #[serde(rename = "scheduledAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scheduledAt: WireText,
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: T_ScheduleTarget,
    #[serde(rename = "involvedSessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_involvedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_30_N_22_T_ScheduleCatalogEntry_V0_f_status,
    #[serde(rename = "createdAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_createdAt: MaybeMissing<WireText>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_updatedAt: MaybeMissing<WireText>,
    #[serde(rename = "executionActive", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_executionActive: MaybeMissing<True>,
    #[serde(rename = "deliveryFloorEndsAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_deliveryFloorEndsAt: MaybeMissing<WireText>,
    #[serde(rename = "lastDelivery", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_lastDelivery: MaybeMissing<T_ScheduleDeliveryReceipt>,
});
crate::wire_choices!(N_30_N_22_T_ScheduleCatalogEntry_V1_f_kind, V0 => "at");
crate::wire_choices!(N_30_N_22_T_ScheduleCatalogEntry_V1_f_status, V0 => "active", V1 => "paused", V2 => "ended");
crate::named_wire_record!(N_22_T_ScheduleCatalogEntry_V1 {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_30_N_22_T_ScheduleCatalogEntry_V1_f_kind,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: WireText,
    #[serde(rename = "scheduledAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scheduledAt: WireText,
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: T_ScheduleTarget,
    #[serde(rename = "involvedSessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_involvedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_30_N_22_T_ScheduleCatalogEntry_V1_f_status,
    #[serde(rename = "createdAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_createdAt: MaybeMissing<WireText>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_updatedAt: MaybeMissing<WireText>,
    #[serde(rename = "executionActive", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_executionActive: MaybeMissing<True>,
    #[serde(rename = "deliveryFloorEndsAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_deliveryFloorEndsAt: MaybeMissing<WireText>,
    #[serde(rename = "lastDelivery", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_lastDelivery: MaybeMissing<T_ScheduleDeliveryReceipt>,
});
crate::wire_choices!(N_30_N_22_T_ScheduleCatalogEntry_V2_f_kind, V0 => "every");
crate::wire_choices!(N_30_N_22_T_ScheduleCatalogEntry_V2_f_status, V0 => "active", V1 => "paused", V2 => "ended");
crate::named_wire_record!(N_22_T_ScheduleCatalogEntry_V2 {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_30_N_22_T_ScheduleCatalogEntry_V2_f_kind,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: WireText,
    #[serde(rename = "everySeconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_everySeconds: WireNumber,
    #[serde(rename = "scheduledAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scheduledAt: WireText,
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: T_ScheduleTarget,
    #[serde(rename = "involvedSessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_involvedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_30_N_22_T_ScheduleCatalogEntry_V2_f_status,
    #[serde(rename = "createdAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_createdAt: MaybeMissing<WireText>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_updatedAt: MaybeMissing<WireText>,
    #[serde(rename = "executionActive", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_executionActive: MaybeMissing<True>,
    #[serde(rename = "deliveryFloorEndsAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_deliveryFloorEndsAt: MaybeMissing<WireText>,
    #[serde(rename = "lastDelivery", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_lastDelivery: MaybeMissing<T_ScheduleDeliveryReceipt>,
});
crate::wire_choices!(N_30_N_22_T_ScheduleCatalogEntry_V3_f_kind, V0 => "daily");
crate::wire_choices!(N_30_N_22_T_ScheduleCatalogEntry_V3_f_status, V0 => "active", V1 => "paused", V2 => "ended");
crate::named_wire_record!(N_22_T_ScheduleCatalogEntry_V3 {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_30_N_22_T_ScheduleCatalogEntry_V3_f_kind,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: WireText,
    #[serde(rename = "time", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_time: WireText,
    #[serde(rename = "timeZone", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeZone: WireText,
    #[serde(rename = "scheduledAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scheduledAt: WireText,
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: T_ScheduleTarget,
    #[serde(rename = "involvedSessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_involvedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_30_N_22_T_ScheduleCatalogEntry_V3_f_status,
    #[serde(rename = "createdAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_createdAt: MaybeMissing<WireText>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_updatedAt: MaybeMissing<WireText>,
    #[serde(rename = "executionActive", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_executionActive: MaybeMissing<True>,
    #[serde(rename = "deliveryFloorEndsAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_deliveryFloorEndsAt: MaybeMissing<WireText>,
    #[serde(rename = "lastDelivery", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_lastDelivery: MaybeMissing<T_ScheduleDeliveryReceipt>,
});
crate::wire_choices!(N_30_N_22_T_ScheduleCatalogEntry_V4_f_kind, V0 => "weekly");
crate::wire_choices!(N_30_N_22_T_ScheduleCatalogEntry_V4_f_status, V0 => "active", V1 => "paused", V2 => "ended");
crate::named_wire_record!(N_22_T_ScheduleCatalogEntry_V4 {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_30_N_22_T_ScheduleCatalogEntry_V4_f_kind,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: WireText,
    #[serde(rename = "time", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_time: WireText,
    #[serde(rename = "timeZone", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeZone: WireText,
    #[serde(rename = "weekdays", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_weekdays: Vec<WireNumber>,
    #[serde(rename = "scheduledAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scheduledAt: WireText,
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: T_ScheduleTarget,
    #[serde(rename = "involvedSessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_involvedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_30_N_22_T_ScheduleCatalogEntry_V4_f_status,
    #[serde(rename = "createdAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_createdAt: MaybeMissing<WireText>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_updatedAt: MaybeMissing<WireText>,
    #[serde(rename = "executionActive", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_executionActive: MaybeMissing<True>,
    #[serde(rename = "deliveryFloorEndsAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_deliveryFloorEndsAt: MaybeMissing<WireText>,
    #[serde(rename = "lastDelivery", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_lastDelivery: MaybeMissing<T_ScheduleDeliveryReceipt>,
});
crate::wire_choices!(N_30_N_22_T_ScheduleCatalogEntry_V5_f_kind, V0 => "cron");
crate::wire_choices!(N_30_N_22_T_ScheduleCatalogEntry_V5_f_status, V0 => "active", V1 => "paused", V2 => "ended");
crate::named_wire_record!(N_22_T_ScheduleCatalogEntry_V5 {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_30_N_22_T_ScheduleCatalogEntry_V5_f_kind,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: WireText,
    #[serde(rename = "expression", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_expression: WireText,
    #[serde(rename = "timeZone", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeZone: WireText,
    #[serde(rename = "scheduledAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scheduledAt: WireText,
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: T_ScheduleTarget,
    #[serde(rename = "involvedSessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_involvedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_30_N_22_T_ScheduleCatalogEntry_V5_f_status,
    #[serde(rename = "createdAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_createdAt: MaybeMissing<WireText>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_updatedAt: MaybeMissing<WireText>,
    #[serde(rename = "executionActive", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_executionActive: MaybeMissing<True>,
    #[serde(rename = "deliveryFloorEndsAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_deliveryFloorEndsAt: MaybeMissing<WireText>,
    #[serde(rename = "lastDelivery", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_lastDelivery: MaybeMissing<T_ScheduleDeliveryReceipt>,
});
crate::wire_choices!(N_30_N_22_T_ScheduleCatalogEntry_V6_f_kind, V0 => "rrule");
crate::wire_choices!(N_30_N_22_T_ScheduleCatalogEntry_V6_f_status, V0 => "active", V1 => "paused", V2 => "ended");
crate::named_wire_record!(N_22_T_ScheduleCatalogEntry_V6 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_30_N_22_T_ScheduleCatalogEntry_V6_f_kind,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: WireText,
    #[serde(rename = "rrule", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rrule: WireText,
    #[serde(rename = "scheduledAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scheduledAt: WireText,
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: T_ScheduleTarget,
    #[serde(rename = "involvedSessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_involvedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_30_N_22_T_ScheduleCatalogEntry_V6_f_status,
    #[serde(rename = "createdAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_createdAt: MaybeMissing<WireText>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_updatedAt: MaybeMissing<WireText>,
    #[serde(rename = "executionActive", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_executionActive: MaybeMissing<True>,
    #[serde(rename = "deliveryFloorEndsAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_deliveryFloorEndsAt: MaybeMissing<WireText>,
    #[serde(rename = "lastDelivery", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_lastDelivery: MaybeMissing<T_ScheduleDeliveryReceipt>,
});
crate::tagged_wire_union!(T_ScheduleCatalogEntry, "kind",
    V0(N_22_T_ScheduleCatalogEntry_V0) => ["after"],
    V1(N_22_T_ScheduleCatalogEntry_V1) => ["at"],
    V2(N_22_T_ScheduleCatalogEntry_V2) => ["every"],
    V3(N_22_T_ScheduleCatalogEntry_V3) => ["daily"],
    V4(N_22_T_ScheduleCatalogEntry_V4) => ["weekly"],
    V5(N_22_T_ScheduleCatalogEntry_V5) => ["cron"],
    V6(N_22_T_ScheduleCatalogEntry_V6) => ["rrule"],
);
impl T_ScheduleCatalogEntry {
    pub fn from_after(f_id: T_ScheduleId, f_title: WireText, f_prompt: WireText, f_afterSeconds: WireNumber, f_scheduledAt: WireText, f_target: T_ScheduleTarget, f_involvedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>, f_status: N_30_N_22_T_ScheduleCatalogEntry_V0_f_status, f_createdAt: MaybeMissing<WireText>, f_updatedAt: MaybeMissing<WireText>, f_executionActive: MaybeMissing<True>, f_deliveryFloorEndsAt: MaybeMissing<WireText>, f_lastDelivery: MaybeMissing<T_ScheduleDeliveryReceipt>) -> Self { Self::V0(N_22_T_ScheduleCatalogEntry_V0 { f_id, f_kind: N_30_N_22_T_ScheduleCatalogEntry_V0_f_kind::V0, f_title, f_prompt, f_afterSeconds, f_scheduledAt, f_target, f_involvedSessionIds, f_status, f_createdAt, f_updatedAt, f_executionActive, f_deliveryFloorEndsAt, f_lastDelivery }) }
    pub fn from_at(f_id: T_ScheduleId, f_title: WireText, f_prompt: WireText, f_scheduledAt: WireText, f_target: T_ScheduleTarget, f_involvedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>, f_status: N_30_N_22_T_ScheduleCatalogEntry_V1_f_status, f_createdAt: MaybeMissing<WireText>, f_updatedAt: MaybeMissing<WireText>, f_executionActive: MaybeMissing<True>, f_deliveryFloorEndsAt: MaybeMissing<WireText>, f_lastDelivery: MaybeMissing<T_ScheduleDeliveryReceipt>) -> Self { Self::V1(N_22_T_ScheduleCatalogEntry_V1 { f_id, f_kind: N_30_N_22_T_ScheduleCatalogEntry_V1_f_kind::V0, f_title, f_prompt, f_scheduledAt, f_target, f_involvedSessionIds, f_status, f_createdAt, f_updatedAt, f_executionActive, f_deliveryFloorEndsAt, f_lastDelivery }) }
    pub fn from_every(f_id: T_ScheduleId, f_title: WireText, f_prompt: WireText, f_everySeconds: WireNumber, f_scheduledAt: WireText, f_target: T_ScheduleTarget, f_involvedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>, f_status: N_30_N_22_T_ScheduleCatalogEntry_V2_f_status, f_createdAt: MaybeMissing<WireText>, f_updatedAt: MaybeMissing<WireText>, f_executionActive: MaybeMissing<True>, f_deliveryFloorEndsAt: MaybeMissing<WireText>, f_lastDelivery: MaybeMissing<T_ScheduleDeliveryReceipt>) -> Self { Self::V2(N_22_T_ScheduleCatalogEntry_V2 { f_id, f_kind: N_30_N_22_T_ScheduleCatalogEntry_V2_f_kind::V0, f_title, f_prompt, f_everySeconds, f_scheduledAt, f_target, f_involvedSessionIds, f_status, f_createdAt, f_updatedAt, f_executionActive, f_deliveryFloorEndsAt, f_lastDelivery }) }
    pub fn from_daily(f_id: T_ScheduleId, f_title: WireText, f_prompt: WireText, f_time: WireText, f_timeZone: WireText, f_scheduledAt: WireText, f_target: T_ScheduleTarget, f_involvedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>, f_status: N_30_N_22_T_ScheduleCatalogEntry_V3_f_status, f_createdAt: MaybeMissing<WireText>, f_updatedAt: MaybeMissing<WireText>, f_executionActive: MaybeMissing<True>, f_deliveryFloorEndsAt: MaybeMissing<WireText>, f_lastDelivery: MaybeMissing<T_ScheduleDeliveryReceipt>) -> Self { Self::V3(N_22_T_ScheduleCatalogEntry_V3 { f_id, f_kind: N_30_N_22_T_ScheduleCatalogEntry_V3_f_kind::V0, f_title, f_prompt, f_time, f_timeZone, f_scheduledAt, f_target, f_involvedSessionIds, f_status, f_createdAt, f_updatedAt, f_executionActive, f_deliveryFloorEndsAt, f_lastDelivery }) }
    pub fn from_weekly(f_id: T_ScheduleId, f_title: WireText, f_prompt: WireText, f_time: WireText, f_timeZone: WireText, f_weekdays: Vec<WireNumber>, f_scheduledAt: WireText, f_target: T_ScheduleTarget, f_involvedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>, f_status: N_30_N_22_T_ScheduleCatalogEntry_V4_f_status, f_createdAt: MaybeMissing<WireText>, f_updatedAt: MaybeMissing<WireText>, f_executionActive: MaybeMissing<True>, f_deliveryFloorEndsAt: MaybeMissing<WireText>, f_lastDelivery: MaybeMissing<T_ScheduleDeliveryReceipt>) -> Self { Self::V4(N_22_T_ScheduleCatalogEntry_V4 { f_id, f_kind: N_30_N_22_T_ScheduleCatalogEntry_V4_f_kind::V0, f_title, f_prompt, f_time, f_timeZone, f_weekdays, f_scheduledAt, f_target, f_involvedSessionIds, f_status, f_createdAt, f_updatedAt, f_executionActive, f_deliveryFloorEndsAt, f_lastDelivery }) }
    pub fn from_cron(f_id: T_ScheduleId, f_title: WireText, f_prompt: WireText, f_expression: WireText, f_timeZone: WireText, f_scheduledAt: WireText, f_target: T_ScheduleTarget, f_involvedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>, f_status: N_30_N_22_T_ScheduleCatalogEntry_V5_f_status, f_createdAt: MaybeMissing<WireText>, f_updatedAt: MaybeMissing<WireText>, f_executionActive: MaybeMissing<True>, f_deliveryFloorEndsAt: MaybeMissing<WireText>, f_lastDelivery: MaybeMissing<T_ScheduleDeliveryReceipt>) -> Self { Self::V5(N_22_T_ScheduleCatalogEntry_V5 { f_id, f_kind: N_30_N_22_T_ScheduleCatalogEntry_V5_f_kind::V0, f_title, f_prompt, f_expression, f_timeZone, f_scheduledAt, f_target, f_involvedSessionIds, f_status, f_createdAt, f_updatedAt, f_executionActive, f_deliveryFloorEndsAt, f_lastDelivery }) }
    pub fn from_rrule(f_id: T_ScheduleId, f_title: WireText, f_prompt: WireText, f_rrule: WireText, f_scheduledAt: WireText, f_target: T_ScheduleTarget, f_involvedSessionIds: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionId>, f_status: N_30_N_22_T_ScheduleCatalogEntry_V6_f_status, f_createdAt: MaybeMissing<WireText>, f_updatedAt: MaybeMissing<WireText>, f_executionActive: MaybeMissing<True>, f_deliveryFloorEndsAt: MaybeMissing<WireText>, f_lastDelivery: MaybeMissing<T_ScheduleDeliveryReceipt>) -> Self { Self::V6(N_22_T_ScheduleCatalogEntry_V6 { f_kind: N_30_N_22_T_ScheduleCatalogEntry_V6_f_kind::V0, f_id, f_title, f_prompt, f_rrule, f_scheduledAt, f_target, f_involvedSessionIds, f_status, f_createdAt, f_updatedAt, f_executionActive, f_deliveryFloorEndsAt, f_lastDelivery }) }
}
crate::named_wire_record!(T_ScheduleCreateRequest {
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: WireText,
    #[serde(rename = "timing", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timing: T_ScheduleTiming,
    #[serde(rename = "target", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_target: MaybeMissing<T_ScheduleTargetRequest>,
});
crate::named_wire_record!(T_ScheduleListRequest {
    #[serde(rename = "active", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_active: MaybeMissing<bool>,
    #[serde(rename = "limit", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_limit: MaybeMissing<WireNumber>,
    #[serde(rename = "offset", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_offset: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_ScheduleListResult {
    #[serde(rename = "items", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_items: Vec<T_ScheduleCatalogEntry>,
    #[serde(rename = "shown", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shown: WireNumber,
    #[serde(rename = "total", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_total: WireNumber,
    #[serde(rename = "limit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_limit: WireNumber,
    #[serde(rename = "offset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_offset: WireNumber,
});
crate::named_wire_record!(T_ScheduleViewRequest {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
});
crate::wire_choices!(N_24_T_ScheduleNotFoundResult_f_code, V0 => "schedule_not_found");
crate::named_wire_record!(T_ScheduleNotFoundResult {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_24_T_ScheduleNotFoundResult_f_code,
});
crate::named_wire_record!(T_SchedulePatch {
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<WireText>,
    #[serde(rename = "prompt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_prompt: MaybeMissing<WireText>,
    #[serde(rename = "timing", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_timing: MaybeMissing<T_ScheduleTiming>,
    #[serde(rename = "target", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_target: MaybeMissing<T_ScheduleTargetRequest>,
    #[serde(rename = "active", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_active: MaybeMissing<bool>,
});
crate::wire_choices!(N_29_N_21_T_ScheduleEditRequest_V0_f_action, V0 => "update");
crate::named_wire_record!(N_21_T_ScheduleEditRequest_V0 {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "action", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_action: N_29_N_21_T_ScheduleEditRequest_V0_f_action,
    #[serde(rename = "patch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_patch: T_SchedulePatch,
    #[serde(rename = "expectedUpdatedAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_expectedUpdatedAt: MaybeMissing<Nullable<WireText>>,
});
crate::wire_choices!(N_29_N_21_T_ScheduleEditRequest_V1_f_action, V0 => "delete");
crate::named_wire_record!(N_21_T_ScheduleEditRequest_V1 {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "action", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_action: N_29_N_21_T_ScheduleEditRequest_V1_f_action,
    #[serde(rename = "expectedUpdatedAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_expectedUpdatedAt: MaybeMissing<Nullable<WireText>>,
});
crate::tagged_wire_union!(T_ScheduleEditRequest, "action",
    V0(N_21_T_ScheduleEditRequest_V0) => ["update"],
    V1(N_21_T_ScheduleEditRequest_V1) => ["delete"],
);
impl T_ScheduleEditRequest {
    pub fn from_update(f_id: T_ScheduleId, f_patch: T_SchedulePatch, f_expectedUpdatedAt: MaybeMissing<Nullable<WireText>>) -> Self { Self::V0(N_21_T_ScheduleEditRequest_V0 { f_id, f_action: N_29_N_21_T_ScheduleEditRequest_V0_f_action::V0, f_patch, f_expectedUpdatedAt }) }
    pub fn from_delete(f_id: T_ScheduleId, f_expectedUpdatedAt: MaybeMissing<Nullable<WireText>>) -> Self { Self::V1(N_21_T_ScheduleEditRequest_V1 { f_id, f_action: N_29_N_21_T_ScheduleEditRequest_V1_f_action::V0, f_expectedUpdatedAt }) }
}
crate::wire_choices!(N_24_T_ScheduleConflictResult_f_code, V0 => "schedule_conflict");
crate::named_wire_record!(T_ScheduleConflictResult {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_24_T_ScheduleConflictResult_f_code,
});
crate::named_wire_record!(T_ScheduleRunRequest {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
});
crate::wire_choices!(N_32_T_ScheduleExecutionPendingResult_f_code, V0 => "schedule_execution_pending");
crate::named_wire_record!(T_ScheduleExecutionPendingResult {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_ScheduleId,
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_32_T_ScheduleExecutionPendingResult_f_code,
});
crate::named_wire_record!(T_ScheduleDeleteInactiveResult {
    #[serde(rename = "deleted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_deleted: WireNumber,
});
