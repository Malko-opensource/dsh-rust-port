#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_10_T_TodoItem_f_status, V0 => "pending", V1 => "in_progress", V2 => "completed");
crate::named_wire_record!(T_TodoItem {
    #[serde(rename = "content", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_content: WireText,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_10_T_TodoItem_f_status,
});
crate::named_wire_record!(T_SessionEvent_cef72a4ce226 {
    #[serde(rename = "todos", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_todos: Vec<T_TodoItem>,
});

pub fn event_SessionEvent_cef72a4ce226(payload: &T_SessionEvent_cef72a4ce226) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![116, 111, 100, 111, 47, 119, 114, 105, 116, 101]), payload)
}
