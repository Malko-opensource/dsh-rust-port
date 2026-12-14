#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(N_45_N_30_N_17_T_SpillPolicyExec_f_agent_f_session_f_header {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: crate::brands::port_types_22a48cfd3f08::T_SessionId,
});
crate::named_wire_record!(N_30_N_17_T_SpillPolicyExec_f_agent_f_session {
    #[serde(rename = "header", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_header: N_45_N_30_N_17_T_SpillPolicyExec_f_agent_f_session_f_header,
});
crate::named_wire_record!(N_17_T_SpillPolicyExec_f_agent {
    #[serde(rename = "session", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_session: N_30_N_17_T_SpillPolicyExec_f_agent_f_session,
});
crate::named_wire_record!(T_SpillPolicyExec {
    #[serde(rename = "agent", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_agent: MaybeMissing<N_17_T_SpillPolicyExec_f_agent>,
});
