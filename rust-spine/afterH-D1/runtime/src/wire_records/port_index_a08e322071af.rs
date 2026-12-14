#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "defaultMaxGoalRounds", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_defaultMaxGoalRounds: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_ResolvedConfig {
    #[serde(rename = "defaultMaxGoalRounds", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_defaultMaxGoalRounds: WireNumber,
});
