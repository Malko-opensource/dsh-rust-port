#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_WebhookModelSelection {
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "model", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model: WireText,
    #[serde(rename = "maxTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxTokens: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_WebhookSessionRequest {
    #[serde(rename = "workspacePath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspacePath: WireText,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "prompt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prompt: WireText,
    #[serde(rename = "agentPreset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_agentPreset: WireText,
    #[serde(rename = "permissionPreset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_permissionPreset: WireText,
    #[serde(rename = "model", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_model: MaybeMissing<T_WebhookModelSelection>,
});
pub use crate::brands::port_brand_4e5af2bb1755::T_WebhookDeliveryId as T_WebhookDeliveryId;
pub use crate::brands::port_brand_4e5af2bb1755::T_WebhookRuleId as T_WebhookRuleId;
pub use crate::brands::port_brand_4e5af2bb1755::T_WebhookSourceId as T_WebhookSourceId;
