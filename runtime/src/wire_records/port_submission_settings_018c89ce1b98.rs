#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_BusyEnterBehavior = crate::contracts::port_submission_settings_018c89ce1b98::T_BusyEnterBehavior;
crate::named_wire_record!(T_ConversationSettings {
    #[serde(rename = "busyEnter", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_busyEnter: T_BusyEnterBehavior,
});
