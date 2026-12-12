//! Port of `packages/experimental/liveshare` (owner host bundle): the pure share, fork and Relay
//! handshake rules. The host plugin itself (cordis services, Typert Remote, the gateway worker
//! process, HTTP routes, Relay sockets) is not ported yet; see the port report for what remains.

pub mod base64_url;
pub mod endpoint_classification;
pub mod fork_errors;
pub mod fork_lineage;
pub mod fork_policy;
pub mod owner_identity;
pub mod read_budgets;
pub mod registration_url;
pub mod relay_url;
pub mod retry_backoff;
pub mod shared_tools;
pub mod viewer_principal;

#[allow(unused_imports)]
use crate::js_text::space_char;

#[cfg(test)]
mod tests;
