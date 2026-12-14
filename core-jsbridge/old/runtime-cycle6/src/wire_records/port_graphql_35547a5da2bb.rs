#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PullRequestCommits {
    #[serde(rename = "head", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_head: WireText,
    #[serde(rename = "base", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_base: WireText,
});
