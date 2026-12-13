#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_ExampleMode, V0 => "src", V1 => "lib");
crate::named_wire_record!(T_LoaderSmokeResult {
    #[serde(rename = "stdout", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stdout: WireText,
    #[serde(rename = "stderr", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stderr: WireText,
});
pub use crate::wire_records::port_agent_turn_67080cf2b139::T_FixtureTurnResult as T_FixtureTurnResult;
