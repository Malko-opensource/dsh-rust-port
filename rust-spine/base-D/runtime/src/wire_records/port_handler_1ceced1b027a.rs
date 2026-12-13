#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_GitHubWebhookHandlerConfig {
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: WireText,
    #[serde(rename = "secretEnv", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_secretEnv: crate::brands::port_types_5604d20d437f::T_CredentialRef,
    #[serde(rename = "maxBodyBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBodyBytes: WireNumber,
});
