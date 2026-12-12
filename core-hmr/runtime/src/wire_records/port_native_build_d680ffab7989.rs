#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_NativeArchitecture, V0 => "arm64", V1 => "x64");
crate::wire_choices!(N_15_T_SourceSigning_Text, V0 => "ad-hoc");
crate::named_wire_record!(N_15_T_SourceSigning_Object {
    #[serde(rename = "identity", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_identity: WireText,
    #[serde(rename = "keychain", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_keychain: WireText,
});
crate::wire_shape_union!(T_SourceSigning, Text(N_15_T_SourceSigning_Text), Object(N_15_T_SourceSigning_Object));
