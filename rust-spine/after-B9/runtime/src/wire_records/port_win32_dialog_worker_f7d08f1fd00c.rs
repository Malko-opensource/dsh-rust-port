#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Win32DialogWorkerData {
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
});
crate::wire_choices!(N_34_N_26_T_Win32DialogWorkerMessage_V0_f_kind, V0 => "showing");
crate::named_wire_record!(N_26_T_Win32DialogWorkerMessage_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_34_N_26_T_Win32DialogWorkerMessage_V0_f_kind,
    #[serde(rename = "threadId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_threadId: WireNumber,
});
crate::wire_choices!(N_34_N_26_T_Win32DialogWorkerMessage_V1_f_kind, V0 => "done");
crate::named_wire_record!(N_26_T_Win32DialogWorkerMessage_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_34_N_26_T_Win32DialogWorkerMessage_V1_f_kind,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: Nullable<WireText>,
});
crate::wire_choices!(N_34_N_26_T_Win32DialogWorkerMessage_V2_f_kind, V0 => "error");
crate::named_wire_record!(N_26_T_Win32DialogWorkerMessage_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_34_N_26_T_Win32DialogWorkerMessage_V2_f_kind,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::tagged_wire_union!(T_Win32DialogWorkerMessage, "kind",
    V0(N_26_T_Win32DialogWorkerMessage_V0) => ["showing"],
    V1(N_26_T_Win32DialogWorkerMessage_V1) => ["done"],
    V2(N_26_T_Win32DialogWorkerMessage_V2) => ["error"],
);
impl T_Win32DialogWorkerMessage {
    pub fn from_showing(f_threadId: WireNumber) -> Self { Self::V0(N_26_T_Win32DialogWorkerMessage_V0 { f_kind: N_34_N_26_T_Win32DialogWorkerMessage_V0_f_kind::V0, f_threadId }) }
    pub fn from_done(f_path: Nullable<WireText>) -> Self { Self::V1(N_26_T_Win32DialogWorkerMessage_V1 { f_kind: N_34_N_26_T_Win32DialogWorkerMessage_V1_f_kind::V0, f_path }) }
    pub fn from_error(f_message: WireText) -> Self { Self::V2(N_26_T_Win32DialogWorkerMessage_V2 { f_kind: N_34_N_26_T_Win32DialogWorkerMessage_V2_f_kind::V0, f_message }) }
}
