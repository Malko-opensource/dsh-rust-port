#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "sampleOverCapGlobResults", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sampleOverCapGlobResults: bool,
    #[serde(rename = "globMaxResults", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_globMaxResults: MaybeMissing<WireNumber>,
    #[serde(rename = "grepMaxMatches", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_grepMaxMatches: MaybeMissing<WireNumber>,
    #[serde(rename = "grepMaxLineBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_grepMaxLineBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "searchMetaMaxBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_searchMetaMaxBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "rawOutputMaxBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_rawOutputMaxBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "graceMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_graceMs: MaybeMissing<WireNumber>,
    #[serde(rename = "stderrMaxBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_stderrMaxBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "timeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_timeoutMs: MaybeMissing<WireNumber>,
});
pub use crate::wire_records::port_glob_c50b70bfec29::T_GlobInput as T_GlobInput;
pub use crate::wire_records::port_glob_c50b70bfec29::T_GlobSample as T_GlobSample;
pub use crate::wire_records::port_glob_c50b70bfec29::T_GlobToolCaps as T_GlobToolCaps;
pub use crate::wire_records::port_grep_d706182bf5a2::T_GrepInput as T_GrepInput;
pub use crate::wire_records::port_grep_d706182bf5a2::T_GrepToolCaps as T_GrepToolCaps;
pub use crate::wire_records::port_search_core_75ab92d2b9ec::T_GrepMatch as T_GrepMatch;
pub use crate::wire_records::port_search_core_75ab92d2b9ec::T_RipgrepRun as T_RipgrepRun;
pub use crate::wire_records::port_search_core_75ab92d2b9ec::T_SearchErrorCode as T_SearchErrorCode;
