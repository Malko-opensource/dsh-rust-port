#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_25_N_17_T_SubagentAddress_V0_f_mode, V0 => "one-shot");
crate::named_wire_record!(N_17_T_SubagentAddress_V0 {
    #[serde(rename = "parentSessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_parentSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "childSessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_childSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_25_N_17_T_SubagentAddress_V0_f_mode,
});
crate::wire_choices!(N_25_N_17_T_SubagentAddress_V1_f_mode, V0 => "continuable");
crate::named_wire_record!(N_17_T_SubagentAddress_V1 {
    #[serde(rename = "parentSessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_parentSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "childSessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_childSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_25_N_17_T_SubagentAddress_V1_f_mode,
});
crate::wire_choices!(N_25_N_17_T_SubagentAddress_V2_f_mode, V0 => "unknown");
crate::named_wire_record!(N_17_T_SubagentAddress_V2 {
    #[serde(rename = "parentSessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_parentSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "childSessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_childSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_25_N_17_T_SubagentAddress_V2_f_mode,
});
crate::tagged_wire_union!(T_SubagentAddress, "mode",
    V0(N_17_T_SubagentAddress_V0) => ["one-shot"],
    V1(N_17_T_SubagentAddress_V1) => ["continuable"],
    V2(N_17_T_SubagentAddress_V2) => ["unknown"],
);
impl T_SubagentAddress {
    pub fn from_continuable(f_parentSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_childSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId) -> Self { Self::V1(N_17_T_SubagentAddress_V1 { f_parentSessionId, f_childSessionId, f_mode: N_25_N_17_T_SubagentAddress_V1_f_mode::V0 }) }
    pub fn from_unknown(f_parentSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId, f_childSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId) -> Self { Self::V2(N_17_T_SubagentAddress_V2 { f_parentSessionId, f_childSessionId, f_mode: N_25_N_17_T_SubagentAddress_V2_f_mode::V0 }) }
}
crate::wire_choices!(T_SubagentDelivery, V0 => "queue", V1 => "steer");
crate::named_wire_record!(T_SubagentPromptReceipt {
    #[serde(rename = "messageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_messageId: crate::brands::port_brand_11ab5567af1f::T_MessageId,
});
crate::named_wire_record!(T_SubagentInterruptReceipt {
    #[serde(rename = "accepted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_accepted: True,
});
crate::named_wire_record!(T_SubagentSelectModelRequest {
    #[serde(rename = "childSessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_childSessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "model", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model: WireText,
    #[serde(rename = "reasoningEffort", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reasoningEffort: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_SubagentSelectModelReceipt {
    #[serde(rename = "selected", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_selected: crate::wire_records::port_types_b1838fcc2826::T_ModelSelection,
});
