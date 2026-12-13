#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_SessionCommandsLocale, V0 => "zh", V1 => "en");
crate::wire_choices!(T_BuiltinCommandName, V0 => "stop", V1 => "clear", V2 => "new", V3 => "status", V4 => "help");
crate::named_wire_record!(N_23_T_SessionCommandStrings_f_describe {
    #[serde(rename = "stop", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stop: WireText,
    #[serde(rename = "clear", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_clear: WireText,
    #[serde(rename = "new", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_new: WireText,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: WireText,
    #[serde(rename = "help", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_help: WireText,
});
crate::named_wire_record!(N_23_T_SessionCommandStrings_f_status {
    #[serde(rename = "session", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_session: WireText,
    #[serde(rename = "model", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model: WireText,
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: WireText,
    #[serde(rename = "queued", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_queued: WireText,
    #[serde(rename = "activity", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_activity: WireText,
    #[serde(rename = "running", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_running: WireText,
    #[serde(rename = "idle", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_idle: WireText,
});
crate::named_wire_record!(N_23_T_SessionCommandStrings_f_age {
    #[serde(rename = "seconds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seconds: WireText,
    #[serde(rename = "minutes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_minutes: WireText,
    #[serde(rename = "hours", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hours: WireText,
});
crate::named_wire_record!(T_SessionCommandStrings {
    #[serde(rename = "stopped", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stopped: WireText,
    #[serde(rename = "nothingToStop", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_nothingToStop: WireText,
    #[serde(rename = "reset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reset: WireText,
    #[serde(rename = "nothingToReset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_nothingToReset: WireText,
    #[serde(rename = "noSession", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_noSession: WireText,
    #[serde(rename = "denied", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_denied: WireText,
    #[serde(rename = "done", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_done: WireText,
    #[serde(rename = "interrupted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_interrupted: WireText,
    #[serde(rename = "helpTitle", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_helpTitle: WireText,
    #[serde(rename = "colon", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_colon: WireText,
    #[serde(rename = "describe", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_describe: N_23_T_SessionCommandStrings_f_describe,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_23_T_SessionCommandStrings_f_status,
    #[serde(rename = "age", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_age: N_23_T_SessionCommandStrings_f_age,
});
