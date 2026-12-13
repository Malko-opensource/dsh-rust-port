#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "dshHome", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_dshHome: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_BashEnvVariable {
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
});
pub use crate::wire_records::port_error_ff8e49c652b3::T_ShellEnvErrorCode as T_ShellEnvErrorCode;
