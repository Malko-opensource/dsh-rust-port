#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_DesktopUpdateJournalAction, V0 => "started", V1 => "workspace-ready", V2 => "workspace-failed", V3 => "check-requested", V4 => "download-requested", V5 => "install-confirmed", V6 => "quit-requested", V7 => "policy-login-opened", V8 => "policy-login-returned", V9 => "policy-login-cancelled", V10 => "policy-login-failed");
