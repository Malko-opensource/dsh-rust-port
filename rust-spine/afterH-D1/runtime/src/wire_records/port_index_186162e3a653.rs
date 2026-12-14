#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_8_T_Config_f_mode, V0 => "legacy", V1 => "timed");
crate::named_wire_record!(T_Config {
    #[serde(rename = "mode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_mode: MaybeMissing<N_8_T_Config_f_mode>,
    #[serde(rename = "timeout", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_timeout: MaybeMissing<WireNumber>,
});
