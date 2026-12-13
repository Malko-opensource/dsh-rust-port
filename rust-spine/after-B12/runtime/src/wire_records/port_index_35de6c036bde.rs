#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "commandTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_commandTimeoutMs: WireNumber,
});
pub use crate::wire_records::port_context_47dc990e4c0f::T_CliPathContext as T_CliPathContext;
pub use crate::wire_records::port_executor_36729e90edd2::T_CliCommandResult as T_CliCommandResult;
