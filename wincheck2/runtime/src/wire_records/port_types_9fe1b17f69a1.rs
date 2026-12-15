#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_19_T_WecomAccountState_f_state, V0 => "unchecked", V1 => "not-installed", V2 => "unauthorized", V3 => "authorized");
crate::named_wire_record!(T_WecomAccountState {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_19_T_WecomAccountState_f_state,
    #[serde(rename = "botId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_botId: MaybeMissing<WireText>,
});
crate::wire_choices!(T_WecomOperationKind, V0 => "check", V1 => "connect");
crate::wire_choices!(T_WecomPhase, V0 => "downloading", V1 => "authorizing");
crate::wire_choices!(T_WecomCommand, V0 => "auth-init", V1 => "auth-status");
