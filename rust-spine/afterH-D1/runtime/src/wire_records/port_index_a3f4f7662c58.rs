#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "maxFrameBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxFrameBytes: WireNumber,
    #[serde(rename = "maxMessageBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxMessageBytes: WireNumber,
    #[serde(rename = "maxPending", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxPending: WireNumber,
    #[serde(rename = "cancelGraceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cancelGraceMs: WireNumber,
    #[serde(rename = "killGraceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_killGraceMs: WireNumber,
    #[serde(rename = "connectTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_connectTimeoutMs: WireNumber,
});
pub use crate::wire_records::port_errors_2e825f52ef89::T_EnvironmentErrorCode as T_EnvironmentErrorCode;
pub use crate::brands::port_handle_48f65bc68411::T_EnvironmentHandle as T_EnvironmentHandle;
pub use crate::wire_records::port_types_24fa06bc25ed::T_EnvironmentAuthMechanism as T_EnvironmentAuthMechanism;
pub use crate::wire_records::port_types_24fa06bc25ed::T_EnvironmentChannelSecurity as T_EnvironmentChannelSecurity;
pub use crate::wire_records::port_types_24fa06bc25ed::T_EnvironmentConfirmation as T_EnvironmentConfirmation;
pub use crate::wire_records::port_types_24fa06bc25ed::T_EnvironmentExecResult as T_EnvironmentExecResult;
pub use crate::wire_records::port_types_24fa06bc25ed::T_EnvironmentHostKey as T_EnvironmentHostKey;
pub use crate::wire_records::port_types_24fa06bc25ed::T_EnvironmentInfo as T_EnvironmentInfo;
pub use crate::wire_records::port_types_24fa06bc25ed::T_EnvironmentLimits as T_EnvironmentLimits;
pub use crate::wire_records::port_types_24fa06bc25ed::T_EnvironmentRemoteFailure as T_EnvironmentRemoteFailure;
