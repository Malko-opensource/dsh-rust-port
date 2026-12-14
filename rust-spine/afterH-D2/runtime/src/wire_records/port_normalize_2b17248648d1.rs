#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_NormalizeContext {
    #[serde(rename = "sessionIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionIds: Vec<WireText>,
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "cwdAliases", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cwdAliases: MaybeMissing<Vec<WireText>>,
});
crate::wire_choices!(T_CwdPathMode, V0 => "canonical", V1 => "native");
crate::wire_choices!(N_18_T_NormalizeOptions_f_identityMode, V0 => "legacy", V1 => "preserve");
crate::named_wire_record!(T_NormalizeOptions {
    #[serde(rename = "cwdPathMode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cwdPathMode: MaybeMissing<T_CwdPathMode>,
    #[serde(rename = "identityMode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_identityMode: MaybeMissing<N_18_T_NormalizeOptions_f_identityMode>,
});
crate::named_wire_record!(T_SessionSnapshotComparisonOptions {
    #[serde(rename = "cwdPathMode", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cwdPathMode: MaybeMissing<T_CwdPathMode>,
    #[serde(rename = "nativeWriterOutput", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_nativeWriterOutput: MaybeMissing<True>,
});
