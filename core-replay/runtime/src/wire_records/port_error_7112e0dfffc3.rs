#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_TerminalErrorCode, V0 => "CLEANUP_FAILED", V1 => "DUPLICATE_BACKEND", V2 => "DUPLICATE_NAME", V3 => "FOREIGN_SESSION", V4 => "INIT_REJECTED", V5 => "NO_BACKEND", V6 => "NO_SANDBOX", V7 => "NO_SESSION", V8 => "OWNER_NOT_LIVE", V9 => "SEND_ACTIVE", V10 => "SERVICE_DISPOSING", V11 => "SESSION_CLOSING", V12 => "SESSION_EXITED", V13 => "STARTUP_EXITED", V14 => "STARTUP_TIMEOUT");
