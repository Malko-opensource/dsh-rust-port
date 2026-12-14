#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SettingsDescribeOptions {
    #[serde(rename = "redactSecrets", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_redactSecrets: MaybeMissing<bool>,
});
pub use crate::wire_records::port_redact_5f321a0a05ee::T_RedactedSecret as T_RedactedSecret;
pub use crate::brands::port_types_7e9350a81aed::T_SettingsNamespace as T_SettingsNamespace;
