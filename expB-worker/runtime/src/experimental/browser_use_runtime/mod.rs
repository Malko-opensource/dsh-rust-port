//! `packages/experimental/browser-use-runtime`: Session browser resource ownership
//! ([`resources::SessionResources`], `src/index.ts`), its error codes (`src/error.ts`),
//! and the MCP browser providers' launch/attach configuration ([`mcp`], the pure part of
//! `src/mcp.ts`). Mounting a Session-scoped MCP client (`mountSessionMcp`) is host glue.

pub mod mcp;
pub mod resources;

use crate::experimental::cua::native_error::NativeError;

/// `BROWSER_SESSION_ERROR_CODES`.
pub const BROWSER_SESSION_ERROR_CODES: [&str; 5] = [
    "BROWSER_FOREIGN_SESSION",
    "BROWSER_LOCKED",
    "BROWSER_OWNER_NOT_LIVE",
    "BROWSER_CLOSED",
    "BROWSER_CLEANUP_FAILED",
];

/// `new BrowserSessionError(message, code)`: the message is kept as written.
pub fn browser_session_error(code: &str, message: &str) -> NativeError {
    debug_assert!(BROWSER_SESSION_ERROR_CODES.contains(&code));
    NativeError {
        code: code.into(),
        message: message.into(),
    }
}
