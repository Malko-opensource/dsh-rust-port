#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_BindingOrigin, V0 => "created", V1 => "referenced", V2 => "discovered", V3 => "tracked");
crate::named_wire_record!(T_ForgeCommandGroup {
    #[serde(rename = "subcommands", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_subcommands: Vec<Vec<WireText>>,
    #[serde(rename = "valueOptions", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_valueOptions: Vec<WireText>,
    #[serde(rename = "flagOptions", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_flagOptions: Vec<WireText>,
});
crate::wire_choices!(N_23_T_ForgeCommandArguments_f_kind, V0 => "reference", V1 => "api-request");
crate::named_wire_record!(T_ForgeCommandArguments {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_23_T_ForgeCommandArguments_f_kind,
    #[serde(rename = "subcommand", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_subcommand: Vec<WireText>,
    #[serde(rename = "operands", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operands: Vec<WireText>,
    #[serde(rename = "values", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_values: Vec<(WireText, WireText,)>,
});
crate::wire_choices!(N_29_N_17_T_CommandEvidence_f_urls_present, V0 => "created", V1 => "referenced");
crate::named_wire_record!(T_CommandEvidence {
    #[serde(rename = "urls", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_urls: Nullable<N_29_N_17_T_CommandEvidence_f_urls_present>,
    #[serde(rename = "pushes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pushes: bool,
    #[serde(rename = "named", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_named: Vec<WireText>,
    #[serde(rename = "rules", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rules: Vec<WireText>,
});
crate::wire_choices!(N_15_T_BindingRecord_f_action, V0 => "track", V1 => "dismiss", V2 => "discover", V3 => "reference");
crate::named_wire_record!(T_BindingRecord {
    #[serde(rename = "action", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_action: N_15_T_BindingRecord_f_action,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
});
crate::wire_choices!(N_28_N_16_T_PendingCommand_f_urls_present, V0 => "created", V1 => "referenced");
crate::named_wire_record!(T_PendingCommand {
    #[serde(rename = "urls", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_urls: Nullable<N_28_N_16_T_PendingCommand_f_urls_present>,
    #[serde(rename = "pushes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pushes: bool,
    #[serde(rename = "named", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_named: Vec<WireText>,
    #[serde(rename = "rules", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rules: Vec<WireText>,
    #[serde(rename = "callId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_callId: WireText,
});
crate::named_wire_record!(T_BindingState {
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "origin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_origin: T_BindingOrigin,
    #[serde(rename = "dismissed", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_dismissed: bool,
});
crate::named_wire_record!(T_PushedBranch {
    #[serde(rename = "remote", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_remote: WireText,
    #[serde(rename = "branch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_branch: WireText,
    #[serde(rename = "seq", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seq: crate::brands::port_types_22a48cfd3f08::T_SessionSeq,
});
crate::named_wire_record!(T_ForgeChangeRequestsState {
    #[serde(rename = "pending", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pending: Vec<T_PendingCommand>,
    #[serde(rename = "bindings", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bindings: Vec<T_BindingState>,
    #[serde(rename = "pushes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pushes: Vec<T_PushedBranch>,
});
crate::named_wire_record!(T_Config {
    #[serde(rename = "discoveryTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_discoveryTimeoutMs: MaybeMissing<WireNumber>,
});
