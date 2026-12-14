#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_26_T_WorkerInternalResolution_f_format, V0 => "builtin", V1 => "commonjs", V2 => "json");
crate::named_wire_record!(T_WorkerInternalResolution {
    #[serde(rename = "format", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_format: N_26_T_WorkerInternalResolution_f_format,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
});
