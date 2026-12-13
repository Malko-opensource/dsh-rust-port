#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_TunnelProcessCommand {
    #[serde(rename = "executable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_executable: WireText,
    #[serde(rename = "args", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_args: Vec<WireText>,
});
crate::named_wire_record!(T_TunnelWorkerOptions {
    #[serde(rename = "command", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_command: T_TunnelProcessCommand,
});
