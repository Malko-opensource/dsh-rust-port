#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "maxInlineTokens", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxInlineTokens: MaybeMissing<WireNumber>,
});
pub use crate::wire_records::port_types_ee9174cbcdfc::T_SpillPolicyExec as T_SpillPolicyExec;
