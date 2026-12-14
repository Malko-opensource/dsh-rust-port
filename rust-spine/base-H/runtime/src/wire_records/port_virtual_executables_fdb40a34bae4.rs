#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_23_T_VirtualExecutableExit_f_kind, V0 => "exit");
crate::named_wire_record!(T_VirtualExecutableExit {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_23_T_VirtualExecutableExit_f_kind,
    #[serde(rename = "exitCode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exitCode: WireNumber,
    #[serde(rename = "stdout", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stdout: WireText,
    #[serde(rename = "stderr", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stderr: WireText,
});
crate::wire_choices!(N_37_N_29_T_VirtualExecutableSyncResult_V1_f_kind, V0 => "asynchronous");
crate::named_wire_record!(N_29_T_VirtualExecutableSyncResult_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_37_N_29_T_VirtualExecutableSyncResult_V1_f_kind,
});
crate::tagged_wire_union!(T_VirtualExecutableSyncResult, "kind",
    V0(T_VirtualExecutableExit) => ["exit"],
    V1(N_29_T_VirtualExecutableSyncResult_V1) => ["asynchronous"],
);
impl T_VirtualExecutableSyncResult {
    pub fn from_asynchronous() -> Self { Self::V1(N_29_T_VirtualExecutableSyncResult_V1 { f_kind: N_37_N_29_T_VirtualExecutableSyncResult_V1_f_kind::V0 }) }
}
