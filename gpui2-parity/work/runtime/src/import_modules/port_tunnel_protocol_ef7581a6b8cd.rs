//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_tunnel_protocol_ef7581a6b8cd::C_LIVESHARE_PROTOCOL_VERSION as C_LIVESHARE_PROTOCOL_VERSION;
pub use crate::predicate_consumers::port_tunnel_protocol_ef7581a6b8cd::f_rejectedCommandShareId as f_rejectedCommandShareId;
pub fn C_VIEWER_STATE_REACH(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/experimental/liveshare-protocol/src/viewer-states.ts").expect("generated module")["VIEWER_STATE_REACH"].clone()
}
pub use crate::brands::port_tunnel_protocol_ef7581a6b8cd::T_TunnelRequestToken as T_TunnelRequestToken;
pub use crate::brands::port_tunnel_protocol_ef7581a6b8cd::T_TunnelRegistrationToken as T_TunnelRegistrationToken;
pub use crate::contracts::port_tunnel_protocol_ef7581a6b8cd::T_LiveshareCapability as T_LiveshareCapability;
pub use crate::contracts::port_tunnel_protocol_ef7581a6b8cd::T_LiveshareOwnerPlatform as T_LiveshareOwnerPlatform;
pub use crate::wire_records::port_tunnel_protocol_ef7581a6b8cd::T_SharePermissions as T_SharePermissions;
pub use crate::public_types::port_tunnel_protocol_ef7581a6b8cd::T_TunnelWorkerCommand as T_TunnelWorkerCommand;
pub use crate::wire_records::port_tunnel_protocol_ef7581a6b8cd::T_ShareRpcActor as T_ShareRpcActor;
pub use crate::wire_records::port_tunnel_protocol_ef7581a6b8cd::T_ShareConnection as T_ShareConnection;
pub use crate::wire_records::port_tunnel_protocol_ef7581a6b8cd::T_ShareRpcCancelFrame as T_ShareRpcCancelFrame;
pub use crate::contracts::port_viewer_states_b915343e8d2d::T_ViewerState as T_ViewerState;
pub use crate::contracts::port_viewer_states_b915343e8d2d::T_ViewerStateReach as T_ViewerStateReach;
