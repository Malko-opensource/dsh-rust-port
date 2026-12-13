#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_Transport, V0 => "streamable-http", V1 => "stdio");
crate::wire_choices!(T_AuthKind, V0 => "none", V1 => "token", V2 => "oauth");
crate::named_wire_record!(T_DraftRow {
    #[serde(rename = "key", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_key: WireText,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: WireText,
    #[serde(rename = "secret", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_secret: bool,
    #[serde(rename = "ref", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_ref: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_ServerDraft {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "transport", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_transport: T_Transport,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "headers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headers: Vec<T_DraftRow>,
    #[serde(rename = "command", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_command: WireText,
    #[serde(rename = "args", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_args: Vec<WireText>,
    #[serde(rename = "env", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_env: Vec<T_DraftRow>,
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "auth", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_auth: T_AuthKind,
    #[serde(rename = "token", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_token: WireText,
    #[serde(rename = "tokenRef", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_tokenRef: MaybeMissing<WireText>,
    #[serde(rename = "clientId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_clientId: WireText,
    #[serde(rename = "scope", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scope: WireText,
});
crate::wire_choices!(T_DraftProblem, V0 => "name-invalid", V1 => "name-taken", V2 => "url-invalid", V3 => "command-missing", V4 => "token-missing", V5 => "row-key-missing", V6 => "row-key-duplicate", V7 => "row-key-reserved", V8 => "row-secret-missing", V9 => "authorization-header", V10 => "name-oauth");
crate::named_wire_record!(N_27_N_12_T_DraftEntry_f_secrets_item {
    #[serde(rename = "ref", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ref: WireText,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: WireText,
});
crate::named_wire_record!(T_DraftEntry {
    #[serde(rename = "entry", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_entry: crate::wire::WireMap<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
    #[serde(rename = "secrets", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_secrets: Vec<N_27_N_12_T_DraftEntry_f_secrets_item>,
});
crate::wire_choices!(N_28_N_20_T_CustomServerStatus_V0_f_state, V0 => "on", V1 => "off");
crate::named_wire_record!(N_20_T_CustomServerStatus_V0 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_28_N_20_T_CustomServerStatus_V0_f_state,
});
crate::wire_choices!(N_28_N_20_T_CustomServerStatus_V1_f_state, V0 => "failed");
crate::named_wire_record!(N_20_T_CustomServerStatus_V1 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_28_N_20_T_CustomServerStatus_V1_f_state,
    #[serde(rename = "error", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_error: WireText,
});
crate::tagged_wire_union!(T_CustomServerStatus, "state",
    V0(N_20_T_CustomServerStatus_V0) => ["on", "off"],
    V1(N_20_T_CustomServerStatus_V1) => ["failed"],
);
impl T_CustomServerStatus {
    pub fn from_failed(f_error: WireText) -> Self { Self::V1(N_20_T_CustomServerStatus_V1 { f_state: N_28_N_20_T_CustomServerStatus_V1_f_state::V0, f_error }) }
}
crate::wire_choices!(N_26_N_18_T_CustomServerView_V0_f_state, V0 => "on", V1 => "off");
crate::named_wire_record!(N_18_T_CustomServerView_V0 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_26_N_18_T_CustomServerView_V0_f_state,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "raw", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_raw: MaybeMissing<crate::wire::WireMap<crate::wire_records::port_index_a7bd09005718::T_JsonValue>>,
    #[serde(rename = "inherited", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_inherited: bool,
});
crate::wire_choices!(N_26_N_18_T_CustomServerView_V1_f_state, V0 => "failed");
crate::named_wire_record!(N_18_T_CustomServerView_V1 {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: N_26_N_18_T_CustomServerView_V1_f_state,
    #[serde(rename = "error", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_error: WireText,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "raw", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_raw: MaybeMissing<crate::wire::WireMap<crate::wire_records::port_index_a7bd09005718::T_JsonValue>>,
    #[serde(rename = "inherited", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_inherited: bool,
});
crate::tagged_wire_union!(T_CustomServerView, "state",
    V0(N_18_T_CustomServerView_V0) => ["on", "off"],
    V1(N_18_T_CustomServerView_V1) => ["failed"],
);
impl T_CustomServerView {
    pub fn from_failed(f_error: WireText, f_id: WireText, f_name: WireText, f_raw: MaybeMissing<crate::wire::WireMap<crate::wire_records::port_index_a7bd09005718::T_JsonValue>>, f_inherited: bool) -> Self { Self::V1(N_18_T_CustomServerView_V1 { f_state: N_26_N_18_T_CustomServerView_V1_f_state::V0, f_error, f_id, f_name, f_raw, f_inherited }) }
}
crate::named_wire_record!(N_19_T_CustomServersList_V0 {
    #[serde(rename = "available", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_available: False,
});
crate::named_wire_record!(N_19_T_CustomServersList_V1 {
    #[serde(rename = "available", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_available: True,
    #[serde(rename = "revision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_revision: WireText,
    #[serde(rename = "servers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_servers: Vec<T_CustomServerView>,
});
crate::tagged_wire_union!(T_CustomServersList, "available", bool;
    V0(N_19_T_CustomServersList_V0) => [false],
    V1(N_19_T_CustomServersList_V1) => [true],
);
impl T_CustomServersList {
    pub fn from_false() -> Self { Self::V0(N_19_T_CustomServersList_V0 { f_available: crate::wire::LiteralBool::<false> }) }
    pub fn from_true(f_revision: WireText, f_servers: Vec<T_CustomServerView>) -> Self { Self::V1(N_19_T_CustomServersList_V1 { f_available: crate::wire::LiteralBool::<true>, f_revision, f_servers }) }
}
