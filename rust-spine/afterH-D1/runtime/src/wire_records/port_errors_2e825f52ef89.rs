#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_EnvironmentErrorCode, V0 => "ENVIRONMENT_UNREACHABLE", V1 => "ENVIRONMENT_OUTCOME_UNKNOWN", V2 => "ENVIRONMENT_REQUEST_REFUSED", V3 => "ENVIRONMENT_RUN_FAILED", V4 => "ENVIRONMENT_INVALID_RESULT", V5 => "ENVIRONMENT_DISPOSED");
