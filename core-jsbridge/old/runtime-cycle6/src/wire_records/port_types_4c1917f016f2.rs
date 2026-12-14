#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_GitHubJsonObject = crate::wire::WireMap<crate::wire_records::port_index_a7bd09005718::T_JsonValue>;
crate::named_wire_record!(T_GitHubWebhookEvent {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "payload", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_payload: T_GitHubJsonObject,
});
