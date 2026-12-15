#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_SshEnvironmentErrorCode, V0 => "ENVIRONMENT_SSH_NODE_NOT_FOUND", V1 => "ENVIRONMENT_SSH_DEPENDENCY_MISSING", V2 => "ENVIRONMENT_SSH_NODE_UNSUPPORTED", V3 => "ENVIRONMENT_SSH_DAEMON_INCOMPATIBLE", V4 => "ENVIRONMENT_SSH_BOOTSTRAP_FAILED");
