#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_SessionTitleProviderId = crate::brands::port_index_2e0651680c30::T_SessionTitleProviderId;
crate::named_wire_record!(T_Config {
    #[serde(rename = "fallbackMaxWords", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fallbackMaxWords: WireNumber,
    #[serde(rename = "fallbackMaxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fallbackMaxBytes: WireNumber,
    #[serde(rename = "maxTitleBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxTitleBytes: WireNumber,
});
crate::wire_choices!(T_SessionTitleAutomaticMode, V0 => "first-prompt", V1 => "all-prompts");
crate::named_wire_record!(T_SessionTitleProviderResult {
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "messageSeqs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_messageSeqs: Vec<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>,
    #[serde(rename = "model", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_model: MaybeMissing<crate::wire_records::port_types_3c6919c1ca5e::T_SessionTitleModelIdentity>,
});
pub type T_SessionEvent_5bcd9e91c867 = crate::wire_records::port_types_3c6919c1ca5e::T_SessionTitleEventData;

pub fn event_SessionEvent_5bcd9e91c867(payload: &T_SessionEvent_5bcd9e91c867) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![115, 101, 115, 115, 105, 111, 110, 47, 116, 105, 116, 108, 101]), payload)
}
pub use crate::wire_records::port_types_3c6919c1ca5e::T_SessionTitleEventData as T_SessionTitleEventData;
pub use crate::wire_records::port_types_3c6919c1ca5e::T_SessionTitleModelIdentity as T_SessionTitleModelIdentity;
pub use crate::wire_records::port_types_3c6919c1ca5e::T_SessionTitleSnapshot as T_SessionTitleSnapshot;
pub use crate::wire_records::port_types_3c6919c1ca5e::T_SessionTitleSource as T_SessionTitleSource;
pub use crate::wire_records::port_types_3c6919c1ca5e::T_SessionTitleUserMessage as T_SessionTitleUserMessage;
pub use crate::wire_records::port_types_3c6919c1ca5e::T_TitleProjection as T_TitleProjection;
