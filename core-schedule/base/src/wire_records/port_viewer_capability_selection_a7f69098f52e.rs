#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_35_N_27_T_ViewerPluginPolicyRefusal_V0_f_code, V0 => "invalid-capabilities");
crate::named_wire_record!(N_27_T_ViewerPluginPolicyRefusal_V0 {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_35_N_27_T_ViewerPluginPolicyRefusal_V0_f_code,
});
crate::wire_choices!(N_35_N_27_T_ViewerPluginPolicyRefusal_V1_f_code, V0 => "unknown-plugin");
crate::named_wire_record!(N_27_T_ViewerPluginPolicyRefusal_V1 {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_35_N_27_T_ViewerPluginPolicyRefusal_V1_f_code,
    #[serde(rename = "plugin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_plugin: WireText,
});
crate::wire_choices!(N_35_N_27_T_ViewerPluginPolicyRefusal_V2_f_code, V0 => "endpoint-not-offered");
crate::named_wire_record!(N_27_T_ViewerPluginPolicyRefusal_V2 {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: N_35_N_27_T_ViewerPluginPolicyRefusal_V2_f_code,
    #[serde(rename = "plugin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_plugin: WireText,
    #[serde(rename = "endpoint", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_endpoint: WireText,
});
crate::tagged_wire_union!(T_ViewerPluginPolicyRefusal, "code",
    V0(N_27_T_ViewerPluginPolicyRefusal_V0) => ["invalid-capabilities"],
    V1(N_27_T_ViewerPluginPolicyRefusal_V1) => ["unknown-plugin"],
    V2(N_27_T_ViewerPluginPolicyRefusal_V2) => ["endpoint-not-offered"],
);
