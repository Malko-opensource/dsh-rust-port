#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_GoalId = crate::brands::port_types_74a68c3e5545::T_GoalId;
crate::named_wire_record!(T_GoalRef {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_GoalId,
    #[serde(rename = "revision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_revision: WireNumber,
});
crate::named_wire_record!(T_CreateGoalRequest {
    #[serde(rename = "objective", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_objective: WireText,
    #[serde(rename = "maxGoalRounds", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxGoalRounds: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_CreateGoalResult {
    #[serde(rename = "ref", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ref: T_GoalRef,
});
crate::named_wire_record!(T_EditGoalRequest {
    #[serde(rename = "objective", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_objective: MaybeMissing<WireText>,
    #[serde(rename = "maxGoalRounds", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxGoalRounds: MaybeMissing<WireNumber>,
});
crate::wire_choices!(T_GoalPhase, V0 => "active", V1 => "paused", V2 => "blocked", V3 => "complete");
crate::named_wire_record!(T_GoalBlockReason {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: WireText,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::named_wire_record!(T_GoalSnapshot {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_GoalId,
    #[serde(rename = "revision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_revision: WireNumber,
    #[serde(rename = "objective", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_objective: WireText,
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: T_GoalPhase,
    #[serde(rename = "blockedReason", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_blockedReason: MaybeMissing<T_GoalBlockReason>,
    #[serde(rename = "maxGoalRounds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxGoalRounds: WireNumber,
});
crate::wire_choices!(T_GoalActivation, V0 => "armed", V1 => "disarmed");
crate::named_wire_record!(N_23_T_GoalActivationChanged_f_goal {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_GoalId,
    #[serde(rename = "revision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_revision: WireNumber,
    #[serde(rename = "activation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_activation: T_GoalActivation,
});
crate::named_wire_record!(T_GoalActivationChanged {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "goal", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_goal: MaybeMissing<N_23_T_GoalActivationChanged_f_goal>,
});
crate::named_wire_record!(T_GoalView {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_GoalId,
    #[serde(rename = "revision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_revision: WireNumber,
    #[serde(rename = "objective", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_objective: WireText,
    #[serde(rename = "phase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_phase: T_GoalPhase,
    #[serde(rename = "blockedReason", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_blockedReason: MaybeMissing<T_GoalBlockReason>,
    #[serde(rename = "maxGoalRounds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxGoalRounds: WireNumber,
    #[serde(rename = "roundsStarted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_roundsStarted: WireNumber,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireNumber,
    #[serde(rename = "updatedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_updatedAt: WireNumber,
    #[serde(rename = "activation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_activation: T_GoalActivation,
});
crate::named_wire_record!(T_GoalProjection {
    #[serde(rename = "goal", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_goal: T_GoalSnapshot,
    #[serde(rename = "roundsStarted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_roundsStarted: WireNumber,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireNumber,
    #[serde(rename = "updatedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_updatedAt: WireNumber,
});
crate::named_wire_record!(T_GoalProjectionState {
    #[serde(rename = "current", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_current: Nullable<T_GoalProjection>,
    #[serde(rename = "seenGoalIds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_seenGoalIds: Vec<T_GoalId>,
    #[serde(rename = "failure", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_failure: Nullable<WireText>,
});
