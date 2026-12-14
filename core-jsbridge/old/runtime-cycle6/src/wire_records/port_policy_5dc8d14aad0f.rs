#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_13_T_ProxyPolicy_f_source, V0 => "env", V1 => "none");
crate::named_wire_record!(T_ProxyPolicy {
    #[serde(rename = "httpProxy", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_httpProxy: MaybeMissing<WireText>,
    #[serde(rename = "httpsProxy", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_httpsProxy: MaybeMissing<WireText>,
    #[serde(rename = "noProxy", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_noProxy: WireText,
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: N_13_T_ProxyPolicy_f_source,
});
crate::wire_choices!(N_17_T_ProxyDiagnostic_f_kind, V0 => "socks", V1 => "invalid");
crate::named_wire_record!(T_ProxyDiagnostic {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_17_T_ProxyDiagnostic_f_kind,
    #[serde(rename = "origin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_origin: WireText,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::named_wire_record!(T_ProxyResolution {
    #[serde(rename = "policy", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_policy: T_ProxyPolicy,
    #[serde(rename = "diagnostics", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_diagnostics: Vec<T_ProxyDiagnostic>,
});
