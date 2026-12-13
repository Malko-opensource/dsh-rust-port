#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_GoalOperation, V0 => "create", V1 => "edit", V2 => "pause", V3 => "resume", V4 => "complete", V5 => "block", V6 => "clear");
crate::wire_choices!(N_21_T_GoalClearChangeMeta_f_kind, V0 => "goal/change");
crate::wire_choices!(N_21_T_GoalClearChangeMeta_f_operation, V0 => "clear");
crate::named_wire_record!(T_GoalClearChangeMeta {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_21_T_GoalClearChangeMeta_f_kind,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: crate::wire::LiteralInteger<1>,
    #[serde(rename = "operation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operation: N_21_T_GoalClearChangeMeta_f_operation,
    #[serde(rename = "cleared", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cleared: crate::wire_records::port_types_74a68c3e5545::T_GoalRef,
    #[serde(rename = "clearedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_clearedAt: WireNumber,
});
crate::wire_choices!(N_19_T_GoalMessageSource_f_kind, V0 => "goal");
crate::named_wire_record!(T_GoalMessageSource {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_19_T_GoalMessageSource_f_kind,
    #[serde(rename = "goalId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_goalId: crate::brands::port_types_74a68c3e5545::T_GoalId,
    #[serde(rename = "revision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_revision: WireNumber,
    #[serde(rename = "round", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_round: WireNumber,
});
crate::named_wire_record!(T_FoldedGoal {
    #[serde(rename = "goal", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_goal: MaybeMissing<crate::wire_records::port_types_74a68c3e5545::T_GoalSnapshot>,
    #[serde(rename = "roundsStarted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_roundsStarted: WireNumber,
    #[serde(rename = "createdAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_createdAt: MaybeMissing<WireNumber>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_updatedAt: MaybeMissing<WireNumber>,
    #[serde(rename = "lastRef", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_lastRef: MaybeMissing<crate::wire_records::port_types_74a68c3e5545::T_GoalRef>,
});
crate::named_wire_record!(T_GoalChanged {
    #[serde(rename = "operation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operation: T_GoalOperation,
    #[serde(rename = "ref", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ref: crate::wire_records::port_types_74a68c3e5545::T_GoalRef,
    #[serde(rename = "goal", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_goal: MaybeMissing<crate::wire_records::port_types_74a68c3e5545::T_GoalView>,
});
crate::wire_choices!(T_GoalErrorCode, V0 => "GOAL_AGENT_NOT_LIVE", V1 => "GOAL_NOT_FOUND", V2 => "GOAL_ALREADY_EXISTS", V3 => "GOAL_STALE_REVISION", V4 => "GOAL_INVALID_OBJECTIVE", V5 => "GOAL_INVALID_MAX_ROUNDS", V6 => "GOAL_INVALID_BLOCK_REASON", V7 => "GOAL_INVALID_EDIT", V8 => "GOAL_INVALID_TRANSITION", V9 => "GOAL_STATE_CORRUPT");
