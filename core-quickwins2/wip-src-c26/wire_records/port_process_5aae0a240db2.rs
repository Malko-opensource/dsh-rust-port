#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ProcessShimOptions {
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "env", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_env: crate::wire::WireMap<WireText>,
    #[serde(rename = "argv", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_argv: MaybeMissing<Vec<WireText>>,
});
