#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_27_T_SessionEvent_6e09837b9993_f_source, V0 => "delegation");
crate::named_wire_record!(T_SessionEvent_6e09837b9993 {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: crate::wire_records::port_index_445cce11aec6::T_SandboxMode,
    #[serde(rename = "source", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_source: MaybeMissing<N_27_T_SessionEvent_6e09837b9993_f_source>,
});

pub fn event_SessionEvent_6e09837b9993(payload: &T_SessionEvent_6e09837b9993) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![115, 97, 110, 100, 98, 111, 120, 47, 109, 111, 100, 101]), payload)
}
