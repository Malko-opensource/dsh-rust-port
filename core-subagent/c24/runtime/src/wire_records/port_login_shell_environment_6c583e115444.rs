#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DesktopLoginShellConfig {
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
});
crate::named_wire_record!(T_DesktopLoginShellFailure {
    #[serde(rename = "shell", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shell: WireText,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: WireText,
});
