#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_PlanModeErrorCode, V0 => "PLAN_NOT_ACTIVE", V1 => "PLAN_REVIEW_INTERRUPTED", V2 => "PLAN_REVISION_REQUESTED", V3 => "PLAN_STATE_UNAVAILABLE");
