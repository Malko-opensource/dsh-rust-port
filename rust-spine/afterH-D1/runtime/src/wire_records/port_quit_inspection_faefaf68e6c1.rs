#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DesktopQuitInspection {
    #[serde(rename = "activeTasks", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_activeTasks: bool,
    #[serde(rename = "scheduledTasks", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scheduledTasks: bool,
});
