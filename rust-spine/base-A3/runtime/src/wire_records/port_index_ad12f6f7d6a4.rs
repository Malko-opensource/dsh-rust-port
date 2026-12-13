#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_19_T_AclSandboxOptions_f_mode, V0 => "read-only", V1 => "workspace-write");
crate::named_wire_record!(T_AclSandboxOptions {
    #[serde(rename = "writableDirs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_writableDirs: Vec<WireText>,
    #[serde(rename = "tempDir", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_tempDir: MaybeMissing<Nullable<WireText>>,
    #[serde(rename = "writeSid", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_writeSid: MaybeMissing<WireText>,
    #[serde(rename = "tempWriteSid", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_tempWriteSid: MaybeMissing<WireText>,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_19_T_AclSandboxOptions_f_mode,
    #[serde(rename = "manageDacls", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_manageDacls: MaybeMissing<bool>,
});
crate::wire_choices!(N_24_T_AclSandboxSpawnOptions_f_stdio, V0 => "pipe", V1 => "inherit");
crate::named_wire_record!(T_AclSandboxSpawnOptions {
    #[serde(rename = "command", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_command: WireText,
    #[serde(rename = "args", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_args: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "cwd", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cwd: MaybeMissing<WireText>,
    #[serde(rename = "stdio", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_stdio: MaybeMissing<N_24_T_AclSandboxSpawnOptions_f_stdio>,
    #[serde(rename = "controlFileDescriptor", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_controlFileDescriptor: MaybeMissing<crate::wire::LiteralInteger<7>>,
});
