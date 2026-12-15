#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_19_T_ProfileInvocation_f_mode, V0 => "profile");
crate::named_wire_record!(T_ProfileInvocation {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_19_T_ProfileInvocation_f_mode,
    #[serde(rename = "profile", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_profile: WireText,
    #[serde(rename = "fromDefaultProfile", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_fromDefaultProfile: MaybeMissing<WireText>,
    #[serde(rename = "patches", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_patches: Vec<WireText>,
    #[serde(rename = "args", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_args: Vec<WireText>,
});
crate::wire_choices!(N_22_T_DumpConfigInvocation_f_mode, V0 => "dump-config");
crate::named_wire_record!(T_DumpConfigInvocation {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_22_T_DumpConfigInvocation_f_mode,
    #[serde(rename = "profile", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_profile: WireText,
    #[serde(rename = "fromDefaultProfile", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_fromDefaultProfile: MaybeMissing<WireText>,
    #[serde(rename = "defaultOnly", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_defaultOnly: bool,
    #[serde(rename = "patches", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_patches: Vec<WireText>,
});
crate::wire_choices!(N_28_T_DumpConfigSchemaInvocation_f_mode, V0 => "dump-config-schema");
crate::named_wire_record!(T_DumpConfigSchemaInvocation {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_28_T_DumpConfigSchemaInvocation_f_mode,
    #[serde(rename = "profile", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_profile: WireText,
    #[serde(rename = "fromDefaultProfile", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_fromDefaultProfile: MaybeMissing<WireText>,
    #[serde(rename = "patches", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_patches: Vec<WireText>,
});
crate::wire_choices!(N_18_T_PluginInvocation_f_mode, V0 => "plugin");
crate::named_wire_record!(T_PluginInvocation {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_18_T_PluginInvocation_f_mode,
    #[serde(rename = "profile", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_profile: WireText,
    #[serde(rename = "args", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_args: Vec<WireText>,
});
crate::wire_choices!(N_16_T_ExitInvocation_f_mode, V0 => "exit");
crate::named_wire_record!(T_ExitInvocation {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_16_T_ExitInvocation_f_mode,
    #[serde(rename = "exitCode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exitCode: WireNumber,
});
crate::tagged_wire_union!(T_DshInvocation, "mode",
    V0(T_ProfileInvocation) => ["profile"],
    V1(T_DumpConfigInvocation) => ["dump-config"],
    V2(T_DumpConfigSchemaInvocation) => ["dump-config-schema"],
    V3(T_PluginInvocation) => ["plugin"],
    V4(T_ExitInvocation) => ["exit"],
);
