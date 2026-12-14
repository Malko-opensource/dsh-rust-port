#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DesktopObjectDigest {
    #[serde(rename = "size", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_size: WireNumber,
    #[serde(rename = "sha512", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sha512: WireText,
});
crate::named_wire_record!(T_DesktopRemoteObject {
    #[serde(rename = "size", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_size: WireNumber,
    #[serde(rename = "sha512", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sha512: WireText,
    #[serde(rename = "contents", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_contents: MaybeMissing<WireText>,
    #[serde(rename = "contentDisposition", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_contentDisposition: MaybeMissing<WireText>,
});
crate::wire_choices!(N_21_T_DesktopPublishEvent_f_type, V0 => "object-present", V1 => "put-intent", V2 => "put-verified", V3 => "feeds-complete", V4 => "tag-pending", V5 => "complete", V6 => "failed");
crate::named_wire_record!(N_21_T_DesktopPublishEvent_f_failure {
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: WireText,
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: WireText,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::named_wire_record!(T_DesktopPublishEvent {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_21_T_DesktopPublishEvent_f_type,
    #[serde(rename = "failure", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_failure: MaybeMissing<N_21_T_DesktopPublishEvent_f_failure>,
    #[serde(rename = "key", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_key: MaybeMissing<WireText>,
    #[serde(rename = "before", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_before: MaybeMissing<Nullable<WireText>>,
    #[serde(rename = "after", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_after: MaybeMissing<WireText>,
});
