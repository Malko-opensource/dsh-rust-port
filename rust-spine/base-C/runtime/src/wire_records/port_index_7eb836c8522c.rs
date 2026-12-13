#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PlanModeConfig {
    #[serde(rename = "section", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_section: WireText,
});
crate::named_wire_record!(T_SessionEvent_2eb1f7615a8e {
    #[serde(rename = "active", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_active: bool,
});

pub fn event_SessionEvent_2eb1f7615a8e(payload: &T_SessionEvent_2eb1f7615a8e) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![112, 108, 97, 110, 47, 109, 111, 100, 101]), payload)
}
pub use crate::wire_records::port_error_27680eb3aa7c::T_PlanModeErrorCode as T_PlanModeErrorCode;
