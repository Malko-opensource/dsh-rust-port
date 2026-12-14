#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SessionEvent_6cfc4534cace {
    #[serde(rename = "allowedModels", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_allowedModels: Vec<crate::wire_records::port_model_selection_34b465487ef7::T_AllowedModelRoute>,
});

pub fn event_SessionEvent_6cfc4534cace(payload: &T_SessionEvent_6cfc4534cace) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![115, 117, 98, 97, 103, 101, 110, 116, 47, 109, 111, 100, 101, 108, 45, 115, 101, 108, 101, 99, 116, 105, 111, 110, 45, 112, 111, 108, 105, 99, 121]), payload)
}
