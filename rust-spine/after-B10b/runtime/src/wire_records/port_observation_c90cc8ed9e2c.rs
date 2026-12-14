#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_InspectorHeader = (WireText, WireText,);
crate::named_wire_record!(T_FetchIdentity {
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: WireText,
});
crate::named_wire_record!(T_FetchStartPayload {
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: WireText,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "method", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_method: WireText,
    #[serde(rename = "headers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headers: Vec<T_InspectorHeader>,
    #[serde(rename = "hasBody", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hasBody: bool,
    #[serde(rename = "wallTimeMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_wallTimeMs: WireNumber,
});
crate::named_wire_record!(T_FetchBodyChunkPayload {
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: WireText,
    #[serde(rename = "data", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_data: WireText,
});
crate::named_wire_record!(T_FetchRequestBodyEndPayload {
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: WireText,
    #[serde(rename = "capturedBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_capturedBytes: WireNumber,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
    #[serde(rename = "captureError", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_captureError: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_FetchResponsePayload {
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: WireText,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: WireNumber,
    #[serde(rename = "statusText", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_statusText: WireText,
    #[serde(rename = "headers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headers: Vec<T_InspectorHeader>,
    #[serde(rename = "mimeType", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mimeType: WireText,
});
crate::named_wire_record!(T_FetchEndPayload {
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: WireText,
    #[serde(rename = "capturedBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_capturedBytes: WireNumber,
    #[serde(rename = "responseBodyTruncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_responseBodyTruncated: bool,
    #[serde(rename = "responseCaptureError", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_responseCaptureError: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_InspectorEventSourceMessage {
    #[serde(rename = "eventName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_eventName: WireText,
    #[serde(rename = "eventId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_eventId: WireText,
    #[serde(rename = "data", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_data: WireText,
});
crate::named_wire_record!(T_FetchErrorPayload {
    #[serde(rename = "requestId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestId: WireText,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
    #[serde(rename = "canceled", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_canceled: bool,
});
