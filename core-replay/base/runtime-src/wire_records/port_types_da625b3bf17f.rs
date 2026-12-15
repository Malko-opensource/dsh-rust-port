#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_MessageFeedbackVersion = crate::brands::port_types_da625b3bf17f::T_MessageFeedbackVersion;
crate::wire_choices!(T_MessageFeedbackRating, V0 => "positive", V1 => "negative");
crate::named_wire_record!(T_MessageFeedbackItem {
    #[serde(rename = "messageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_messageId: crate::brands::port_brand_11ab5567af1f::T_MessageId,
    #[serde(rename = "rating", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rating: T_MessageFeedbackRating,
    #[serde(rename = "note", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_note: MaybeMissing<WireText>,
    #[serde(rename = "category", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_category: MaybeMissing<crate::wire_records::port_types_416a1077ad05::T_FeedbackCategory>,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: T_MessageFeedbackVersion,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireNumber,
    #[serde(rename = "updatedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_updatedAt: WireNumber,
});
crate::named_wire_record!(T_MessageFeedbackPut {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "item", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_item: T_MessageFeedbackItem,
});
crate::named_wire_record!(T_MessageFeedbackDelete {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "messageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_messageId: crate::brands::port_brand_11ab5567af1f::T_MessageId,
});
crate::named_wire_record!(T_MessageFeedbackListRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::named_wire_record!(T_MessageFeedbackListValue {
    #[serde(rename = "items", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_items: Vec<T_MessageFeedbackItem>,
});
crate::named_wire_record!(T_MessageFeedbackPutRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "messageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_messageId: crate::brands::port_brand_11ab5567af1f::T_MessageId,
    #[serde(rename = "rating", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rating: T_MessageFeedbackRating,
    #[serde(rename = "note", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_note: MaybeMissing<WireText>,
    #[serde(rename = "category", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_category: MaybeMissing<crate::wire_records::port_types_416a1077ad05::T_FeedbackCategory>,
    #[serde(rename = "ifVersion", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ifVersion: Nullable<T_MessageFeedbackVersion>,
});
crate::named_wire_record!(T_MessageFeedbackDeleteRequest {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "messageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_messageId: crate::brands::port_brand_11ab5567af1f::T_MessageId,
    #[serde(rename = "ifVersion", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ifVersion: T_MessageFeedbackVersion,
});
crate::named_wire_record!(T_MessageFeedbackDeleteValue {
    #[serde(rename = "absent", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_absent: True,
});
crate::wire_choices!(N_32_T_MessageFeedbackSessionNotFound_f_code, V0 => "session-not-found");
crate::named_wire_record!(T_MessageFeedbackSessionNotFound {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_32_T_MessageFeedbackSessionNotFound_f_code,
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::wire_choices!(N_31_T_MessageFeedbackTargetNotFound_f_code, V0 => "target-not-found");
crate::named_wire_record!(T_MessageFeedbackTargetNotFound {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_31_T_MessageFeedbackTargetNotFound_f_code,
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "messageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_messageId: crate::brands::port_brand_11ab5567af1f::T_MessageId,
});
crate::wire_choices!(N_32_T_MessageFeedbackVersionConflict_f_code, V0 => "version-conflict");
crate::named_wire_record!(T_MessageFeedbackVersionConflict {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_32_T_MessageFeedbackVersionConflict_f_code,
    #[serde(rename = "current", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_current: Nullable<T_MessageFeedbackItem>,
});
crate::wire_choices!(N_26_T_MessageFeedbackNoteBlank_f_code, V0 => "note-blank");
crate::named_wire_record!(T_MessageFeedbackNoteBlank {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_26_T_MessageFeedbackNoteBlank_f_code,
});
crate::wire_choices!(N_29_T_MessageFeedbackNoteTooLarge_f_code, V0 => "note-too-large");
crate::named_wire_record!(T_MessageFeedbackNoteTooLarge {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_29_T_MessageFeedbackNoteTooLarge_f_code,
    #[serde(rename = "maxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBytes: WireNumber,
    #[serde(rename = "actualBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_actualBytes: WireNumber,
});
crate::tagged_wire_union!(T_MessageFeedbackFailure, "code",
    V0(T_MessageFeedbackSessionNotFound) => ["session-not-found"],
    V1(T_MessageFeedbackTargetNotFound) => ["target-not-found"],
    V2(T_MessageFeedbackVersionConflict) => ["version-conflict"],
    V3(T_MessageFeedbackNoteBlank) => ["note-blank"],
    V4(T_MessageFeedbackNoteTooLarge) => ["note-too-large"],
);
crate::named_wire_record!(N_27_T_MessageFeedbackListResult_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: T_MessageFeedbackListValue,
});
crate::named_wire_record!(N_27_T_MessageFeedbackListResult_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "error", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_error: T_MessageFeedbackSessionNotFound,
});
crate::tagged_wire_union!(T_MessageFeedbackListResult, "ok", bool;
    V0(N_27_T_MessageFeedbackListResult_V0) => [true],
    V1(N_27_T_MessageFeedbackListResult_V1) => [false],
);
crate::named_wire_record!(N_26_T_MessageFeedbackPutResult_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: T_MessageFeedbackItem,
});
crate::tagged_wire_union!(N_34_N_26_T_MessageFeedbackPutResult_V1_f_error, "code",
    V0(T_MessageFeedbackSessionNotFound) => ["session-not-found"],
    V1(T_MessageFeedbackTargetNotFound) => ["target-not-found"],
    V2(T_MessageFeedbackVersionConflict) => ["version-conflict"],
    V3(T_MessageFeedbackNoteBlank) => ["note-blank"],
    V4(T_MessageFeedbackNoteTooLarge) => ["note-too-large"],
);
crate::named_wire_record!(N_26_T_MessageFeedbackPutResult_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "error", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_error: N_34_N_26_T_MessageFeedbackPutResult_V1_f_error,
});
crate::tagged_wire_union!(T_MessageFeedbackPutResult, "ok", bool;
    V0(N_26_T_MessageFeedbackPutResult_V0) => [true],
    V1(N_26_T_MessageFeedbackPutResult_V1) => [false],
);
crate::named_wire_record!(N_29_T_MessageFeedbackDeleteResult_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: T_MessageFeedbackDeleteValue,
});
crate::tagged_wire_union!(N_37_N_29_T_MessageFeedbackDeleteResult_V1_f_error, "code",
    V0(T_MessageFeedbackSessionNotFound) => ["session-not-found"],
    V1(T_MessageFeedbackVersionConflict) => ["version-conflict"],
);
crate::named_wire_record!(N_29_T_MessageFeedbackDeleteResult_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "error", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_error: N_37_N_29_T_MessageFeedbackDeleteResult_V1_f_error,
});
crate::tagged_wire_union!(T_MessageFeedbackDeleteResult, "ok", bool;
    V0(N_29_T_MessageFeedbackDeleteResult_V0) => [true],
    V1(N_29_T_MessageFeedbackDeleteResult_V1) => [false],
);
pub type T_SessionEvent_965064367a01 = T_MessageFeedbackPut;
pub type T_SessionEvent_03f80a558d51 = T_MessageFeedbackDelete;

pub fn event_SessionEvent_965064367a01(payload: &T_SessionEvent_965064367a01) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![102, 101, 101, 100, 98, 97, 99, 107, 47, 109, 101, 115, 115, 97, 103, 101, 45, 112, 117, 116]), payload)
}

pub fn event_SessionEvent_03f80a558d51(payload: &T_SessionEvent_03f80a558d51) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![102, 101, 101, 100, 98, 97, 99, 107, 47, 109, 101, 115, 115, 97, 103, 101, 45, 100, 101, 108, 101, 116, 101]), payload)
}
