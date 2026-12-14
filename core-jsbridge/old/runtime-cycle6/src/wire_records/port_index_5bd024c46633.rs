#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_LauncherAgentIdentity {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "resume", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_resume: bool,
});
