#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(N_52_N_21_T_ReviewerInteraction_f_mergeRequestInteraction_present {
    #[serde(rename = "reviewState", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reviewState: Nullable<WireText>,
});
crate::named_wire_record!(T_ReviewerInteraction {
    #[serde(rename = "mergeRequestInteraction", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mergeRequestInteraction: Nullable<N_52_N_21_T_ReviewerInteraction_f_mergeRequestInteraction_present>,
});
crate::named_wire_record!(N_22_T_ReviewedMergeRequest_f_reviewers {
    #[serde(rename = "nodes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_nodes: Vec<T_ReviewerInteraction>,
});
crate::named_wire_record!(T_ReviewedMergeRequest {
    #[serde(rename = "approved", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_approved: bool,
    #[serde(rename = "reviewers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reviewers: N_22_T_ReviewedMergeRequest_f_reviewers,
});
