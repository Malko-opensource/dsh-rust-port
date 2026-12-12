//! Port of `packages/experimental/liveshare` (owner host bundle): the pure share, fork and Relay
//! handshake rules, the owner state files, the gateway worker state machine and the owner sign-in
//! routes. The rest of the host plugin (cordis services, Typert Remote, the share host, viewer
//! flows, tunnel supervision and the Relay socket transport) is not ported yet; see the port report.

pub mod base64_url;
pub mod bundle_titles;
pub mod endpoint_classification;
pub mod fork_errors;
pub mod fork_lineage;
pub mod fork_policy;
pub mod fork_registry;
pub mod fork_tool_guard;
pub mod gateway_driver;
pub mod gateway_worker;
pub mod owner_authorization;
pub mod owner_credential_file;
pub mod owner_host_claim;
pub mod owner_http_routes;
pub mod owner_identity;
pub mod owner_persistence;
pub mod owner_share_operations;
pub mod owner_types;
pub mod pending_rpc;
pub mod random;
pub mod read_budgets;
pub mod registration_url;
pub mod relay_fetch;
pub mod relay_socket;
pub mod relay_url;
pub mod retry_backoff;
pub mod share_remote;
pub mod shareable_catalog;
pub mod shared_tools;
pub mod tunnel_child;
pub mod tunnel_supervision;
pub mod tunnel_worker;
pub mod viewer_capability_selection;
pub mod viewer_channel;
pub mod viewer_principal;
pub mod wire_json;

#[allow(unused_imports)]
use crate::js_text::space_char;

#[cfg(test)]
mod deep_input_tests;
#[cfg(test)]
mod tests;
