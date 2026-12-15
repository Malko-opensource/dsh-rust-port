#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SharedTextureHostLink {
    #[serde(rename = "pid", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pid: WireNumber,
});
crate::named_wire_record!(T_SharedTextureResetOptions {
    #[serde(rename = "gpuProcessGone", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_gpuProcessGone: MaybeMissing<bool>,
});
