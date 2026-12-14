#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_65_N_54_N_38_N_26_T_DeepSeekSearchLlmRequest_f_body_f_messages_item0_f_role, V0 => "user");
crate::wire_choices!(N_91_N_80_N_65_N_54_N_38_N_26_T_DeepSeekSearchLlmRequest_f_body_f_messages_item0_f_content_item0_f_type, V0 => "text");
crate::named_wire_record!(N_80_N_65_N_54_N_38_N_26_T_DeepSeekSearchLlmRequest_f_body_f_messages_item0_f_content_item0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_91_N_80_N_65_N_54_N_38_N_26_T_DeepSeekSearchLlmRequest_f_body_f_messages_item0_f_content_item0_f_type,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::named_wire_record!(N_54_N_38_N_26_T_DeepSeekSearchLlmRequest_f_body_f_messages_item0 {
    #[serde(rename = "role", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_role: N_65_N_54_N_38_N_26_T_DeepSeekSearchLlmRequest_f_body_f_messages_item0_f_role,
    #[serde(rename = "content", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_content: (N_80_N_65_N_54_N_38_N_26_T_DeepSeekSearchLlmRequest_f_body_f_messages_item0_f_content_item0,),
});
crate::wire_choices!(N_62_N_51_N_38_N_26_T_DeepSeekSearchLlmRequest_f_body_f_tools_item0_f_type, V0 => "web_search_20250305");
crate::wire_choices!(N_62_N_51_N_38_N_26_T_DeepSeekSearchLlmRequest_f_body_f_tools_item0_f_name, V0 => "web_search");
crate::named_wire_record!(N_51_N_38_N_26_T_DeepSeekSearchLlmRequest_f_body_f_tools_item0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_62_N_51_N_38_N_26_T_DeepSeekSearchLlmRequest_f_body_f_tools_item0_f_type,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: N_62_N_51_N_38_N_26_T_DeepSeekSearchLlmRequest_f_body_f_tools_item0_f_name,
    #[serde(rename = "max_uses", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_max_uses: WireNumber,
});
crate::wire_choices!(N_54_N_38_N_26_T_DeepSeekSearchLlmRequest_f_body_f_thinking_f_type, V0 => "disabled");
crate::named_wire_record!(N_38_N_26_T_DeepSeekSearchLlmRequest_f_body_f_thinking {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_54_N_38_N_26_T_DeepSeekSearchLlmRequest_f_body_f_thinking_f_type,
});
crate::named_wire_record!(N_26_T_DeepSeekSearchLlmRequest_f_body {
    #[serde(rename = "model", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model: WireText,
    #[serde(rename = "max_tokens", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_max_tokens: WireNumber,
    #[serde(rename = "messages", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_messages: (N_54_N_38_N_26_T_DeepSeekSearchLlmRequest_f_body_f_messages_item0,),
    #[serde(rename = "tools", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tools: (N_51_N_38_N_26_T_DeepSeekSearchLlmRequest_f_body_f_tools_item0,),
    #[serde(rename = "thinking", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_thinking: MaybeMissing<N_38_N_26_T_DeepSeekSearchLlmRequest_f_body_f_thinking>,
});
crate::named_wire_record!(T_DeepSeekSearchLlmRequest {
    #[serde(rename = "endpoint", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_endpoint: WireText,
    #[serde(rename = "apiVersion", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_apiVersion: WireText,
    #[serde(rename = "body", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_body: N_26_T_DeepSeekSearchLlmRequest_f_body,
});
pub type T_SessionEvent_1270a7f786ce = T_DeepSeekSearchLlmRequest;

pub fn event_SessionEvent_1270a7f786ce(payload: &T_SessionEvent_1270a7f786ce) -> Result<crate::sqlite_sessions::SessionEventInput, String> {
    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![119, 101, 98, 47, 100, 101, 101, 112, 115, 101, 101, 107, 45, 115, 101, 97, 114, 99, 104, 45, 108, 108, 109, 45, 114, 101, 113, 117, 101, 115, 116]), payload)
}
