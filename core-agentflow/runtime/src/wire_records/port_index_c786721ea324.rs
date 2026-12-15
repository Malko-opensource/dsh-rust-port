#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "root", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_root: MaybeMissing<WireText>,
    #[serde(rename = "cleanupPeriodDays", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cleanupPeriodDays: MaybeMissing<WireNumber>,
});
pub use crate::wire_records::port_cleanup_337be7947d6f::T_SweepRoot as T_SweepRoot;
pub use crate::wire_records::port_store_664e46c10001::T_SavedText as T_SavedText;
pub use crate::wire_records::port_store_664e46c10001::T_SaveTextOptions as T_SaveTextOptions;
