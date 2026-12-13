#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "defaultDirectory", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_defaultDirectory: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_SessionEvent_600990e359be {
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
});
crate::named_wire_record!(T_SessionEvent_44c047eae230 {
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
});

pub fn event_SessionEvent_600990e359be(payload: &T_SessionEvent_600990e359be) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![119, 111, 114, 107, 105, 110, 103, 45, 100, 105, 114, 101, 99, 116, 111, 114, 121, 47, 99, 104, 97, 110, 103, 101]), payload)
}

pub fn event_SessionEvent_44c047eae230(payload: &T_SessionEvent_44c047eae230) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![119, 111, 114, 107, 115, 112, 97, 99, 101, 45, 114, 111, 111, 116, 47, 99, 104, 97, 110, 103, 101]), payload)
}
pub use crate::wire_records::port_error_a696697df901::T_WorkingDirectoryErrorCode as T_WorkingDirectoryErrorCode;
