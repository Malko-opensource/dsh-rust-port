#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_20_T_AgentMessageSource_f_kind, V0 => "agent-message");
crate::wire_choices!(N_20_T_AgentMessageSource_f_form, V0 => "relay");
crate::named_wire_record!(T_AgentMessageSource {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_20_T_AgentMessageSource_f_kind,
    #[serde(rename = "form", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_form: N_20_T_AgentMessageSource_f_form,
    #[serde(rename = "senderSessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_senderSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
