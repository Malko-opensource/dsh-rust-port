#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ActiveAtToken {
    #[serde(rename = "prefix", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_prefix: WireText,
    #[serde(rename = "query", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_query: WireText,
    #[serde(rename = "quoted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_quoted: bool,
});
crate::wire_choices!(N_24_T_FileReferenceCandidate_f_kind, V0 => "file", V1 => "directory");
crate::named_wire_record!(T_FileReferenceCandidate {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_T_FileReferenceCandidate_f_kind,
});
