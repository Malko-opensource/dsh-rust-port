#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_ClientSourceContentKind, V0 => "source", V1 => "source-map");
crate::wire_choices!(N_19_T_ClientSourceError_f_code, V0 => "invalid-request", V1 => "script-not-found", V2 => "load-failed", V3 => "result-too-large", V4 => "internal-error");
crate::named_wire_record!(T_ClientSourceError {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_19_T_ClientSourceError_f_code,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
