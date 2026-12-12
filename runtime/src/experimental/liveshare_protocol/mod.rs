//! Port of `packages/experimental/liveshare-protocol`: Liveshare wire frames and the identity
//! contract shared by the owner bundle and the Relay.
//!
//! The browser half (`installViewerCarrier`) stays client code; [`viewer_carrier`] builds the inline
//! script around its source text.

pub mod identity;
pub mod js_date;
pub mod js_json;
pub mod js_string;
pub mod tunnel_protocol;
pub mod viewer_carrier;
pub mod viewer_states;

use crate::scalar_ops::number_text;

pub use identity::{
    identity_from_key, identity_key_of, normalize_identity, require_identity_tenant, IdentityActor,
    IdentityTriple, IDENTITY_TENANT_PLACEHOLDER,
};
pub use js_json::JsJson;
pub use tunnel_protocol::*;
pub use viewer_carrier::{
    pinned_viewer_carrier_script, viewer_carrier_script, ViewerCarrierOptions,
    INSTALL_VIEWER_CARRIER_SOURCE, LIVESHARE_VIEWER_GLOBAL,
};
pub use viewer_states::{viewer_state_reach, ViewerState, ViewerStateReach, VIEWER_STATES};

#[cfg(test)]
mod tests;
