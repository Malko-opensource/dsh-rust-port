#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SessionEvent_a985e7ebf028 {
    #[serde(rename = "agentPreset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_agentPreset: WireText,
});

pub fn event_SessionEvent_a985e7ebf028(payload: &T_SessionEvent_a985e7ebf028) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![97, 103, 101, 110, 116, 45, 112, 114, 101, 115, 101, 116, 47, 115, 101, 108, 101, 99, 116, 101, 100]), payload)
}
