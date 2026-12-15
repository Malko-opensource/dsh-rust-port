#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(N_19_T_RemoteMockOptions_f_host {
    #[serde(rename = "home", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_home: WireText,
});
crate::named_wire_record!(T_RemoteMockOptions {
    #[serde(rename = "host", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_host: MaybeMissing<N_19_T_RemoteMockOptions_f_host>,
});
