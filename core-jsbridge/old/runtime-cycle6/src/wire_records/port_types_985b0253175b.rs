#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_InvocationSourceLocation {
    #[serde(rename = "file", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_file: WireText,
    #[serde(rename = "line", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_line: WireNumber,
    #[serde(rename = "column", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_column: WireNumber,
});
pub type T_PeerId = crate::brands::port_types_985b0253175b::T_PeerId;
crate::wire_choices!(N_27_N_14_T_PrincipalMap_f_owner_f_kind, V0 => "owner");
crate::named_wire_record!(N_14_T_PrincipalMap_f_owner {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_N_14_T_PrincipalMap_f_owner_f_kind,
});
crate::named_wire_record!(T_PrincipalMap {
    #[serde(rename = "owner", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_owner: N_14_T_PrincipalMap_f_owner,
});
crate::named_wire_record!(T_RemoteUplinkWindow {
    #[serde(rename = "maxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBytes: WireNumber,
    #[serde(rename = "frameOverheadBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_frameOverheadBytes: WireNumber,
});
crate::named_wire_record!(T_TypertRemoteInputOptions {
    #[serde(rename = "strict", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_strict: MaybeMissing<bool>,
});
crate::named_wire_record!(T_TypertLookupDefinition {
    #[serde(rename = "key", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_key: WireText,
    #[serde(rename = "parameter", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_parameter: WireText,
    #[serde(rename = "wire", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_wire: WireText,
    #[serde(rename = "hostTypeSymbol", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hostTypeSymbol: WireText,
    #[serde(rename = "wireTypeSymbol", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_wireTypeSymbol: WireText,
});
crate::wire_choices!(N_22_T_TypertRegistryChange_f_kind, V0 => "local", V1 => "remote", V2 => "lookup", V3 => "host-context", V4 => "client-context", V5 => "resource");
crate::named_wire_record!(T_TypertRegistryChange {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_22_T_TypertRegistryChange_f_kind,
    #[serde(rename = "key", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_key: WireText,
});
