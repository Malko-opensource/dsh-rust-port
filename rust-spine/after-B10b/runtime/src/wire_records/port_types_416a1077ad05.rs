#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_FeedbackCategory, V0 => "task-result", V1 => "instruction-following", V2 => "product-interaction", V3 => "service-stability", V4 => "resource-cost", V5 => "security-privacy-permission", V6 => "other");
crate::named_wire_record!(T_FeedbackRecord {
    #[serde(rename = "text", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_text: MaybeMissing<WireText>,
    #[serde(rename = "category", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_category: MaybeMissing<T_FeedbackCategory>,
});
crate::named_wire_record!(T_SessionFeedbackRecordRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "text", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_text: MaybeMissing<WireText>,
    #[serde(rename = "category", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_category: MaybeMissing<T_FeedbackCategory>,
});
crate::named_wire_record!(T_SessionFeedbackRecordValue {
    #[serde(rename = "recorded", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_recorded: True,
});
crate::wire_choices!(N_32_T_SessionFeedbackSessionNotFound_f_code, V0 => "session-not-found");
crate::named_wire_record!(T_SessionFeedbackSessionNotFound {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_32_T_SessionFeedbackSessionNotFound_f_code,
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::named_wire_record!(N_29_T_SessionFeedbackRecordResult_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: T_SessionFeedbackRecordValue,
});
crate::named_wire_record!(N_29_T_SessionFeedbackRecordResult_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "error", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_error: T_SessionFeedbackSessionNotFound,
});
crate::tagged_wire_union!(T_SessionFeedbackRecordResult, "ok", bool;
    V0(N_29_T_SessionFeedbackRecordResult_V0) => [true],
    V1(N_29_T_SessionFeedbackRecordResult_V1) => [false],
);
impl T_SessionFeedbackRecordResult {
    pub fn from_true(f_value: T_SessionFeedbackRecordValue) -> Self { Self::V0(N_29_T_SessionFeedbackRecordResult_V0 { f_ok: crate::wire::LiteralBool::<true>, f_value }) }
    pub fn from_false(f_error: T_SessionFeedbackSessionNotFound) -> Self { Self::V1(N_29_T_SessionFeedbackRecordResult_V1 { f_ok: crate::wire::LiteralBool::<false>, f_error }) }
}
pub type T_SessionEvent_cacb24e9e681 = T_FeedbackRecord;

pub fn event_SessionEvent_cacb24e9e681(payload: &T_SessionEvent_cacb24e9e681) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![102, 101, 101, 100, 98, 97, 99, 107, 47, 114, 101, 99, 111, 114, 100]), payload)
}
