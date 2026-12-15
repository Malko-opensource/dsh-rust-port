#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_LengthReadOptions {
    #[serde(rename = "step", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_step: MaybeMissing<WireNumber>,
    #[serde(rename = "offset", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_offset: MaybeMissing<WireNumber>,
});
