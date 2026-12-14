#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_LandlockEnforcement, V0 => "full", V1 => "partial", V2 => "unusable");
crate::named_wire_record!(T_LauncherGrants {
    #[serde(rename = "readOnly", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_readOnly: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "readWrite", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_readWrite: MaybeMissing<Vec<WireText>>,
});
