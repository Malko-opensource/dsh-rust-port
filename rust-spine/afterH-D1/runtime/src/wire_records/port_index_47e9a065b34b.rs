#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ActionCardVerb {
    #[serde(rename = "global", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_global: MaybeMissing<True>,
    #[serde(rename = "writes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_writes: MaybeMissing<True>,
});
