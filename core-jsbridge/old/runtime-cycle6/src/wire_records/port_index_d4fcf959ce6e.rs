#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "hookTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_hookTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "catchTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_catchTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "processTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_processTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "toolAliases", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_toolAliases: MaybeMissing<crate::wire::WireMap<WireText>>,
    #[serde(rename = "bandColumns", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_bandColumns: MaybeMissing<WireNumber>,
    #[serde(rename = "bandRows", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_bandRows: MaybeMissing<WireNumber>,
});
pub use crate::wire_records::port_define_mod_e3a3e71bbdd9::T_ModConfig as T_ModConfig;
