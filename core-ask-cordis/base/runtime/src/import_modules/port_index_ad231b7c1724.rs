//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub use crate::scalar_declarations::port_tunnel_protocol_ef7581a6b8cd::C_LIVESHARE_PROTOCOL_VERSION as C_LIVESHARE_PROTOCOL_VERSION;
pub use crate::predicate_consumers::port_tunnel_protocol_ef7581a6b8cd::f_rejectedCommandShareId as f_rejectedCommandShareId;
pub fn C_VIEWER_STATE_REACH(realm:&mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/experimental/liveshare-protocol/src/viewer-states.ts").expect("generated module")["VIEWER_STATE_REACH"].clone()
}
pub use crate::scalar_declarations::port_keys_469791d58541::C_IDENTITY_TENANT_PLACEHOLDER as C_IDENTITY_TENANT_PLACEHOLDER;
pub use crate::native_value_bodies::port_keys_469791d58541::f_requireIdentityTenant as f_requireIdentityTenant;
pub use crate::scalar_declarations::port_viewer_carrier_55ba50eb73bd::C_LIVESHARE_VIEWER_GLOBAL as C_LIVESHARE_VIEWER_GLOBAL;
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
pub use crate::wire_records::port_types_1d6d0d1f1ae0::T_IdentityTriple as T_IdentityTriple;
pub use crate::wire_records::port_types_1d6d0d1f1ae0::T_IdentityActor as T_IdentityActor;
pub use crate::wire_records::port_types_1d6d0d1f1ae0::T_IdentityAuthorizationRequest as T_IdentityAuthorizationRequest;
pub use crate::wire_records::port_types_1d6d0d1f1ae0::T_IdentityExchangeRequest as T_IdentityExchangeRequest;
pub use crate::wire_records::port_viewer_carrier_55ba50eb73bd::T_ViewerPageTarget as T_ViewerPageTarget;
pub use crate::wire_records::port_viewer_carrier_55ba50eb73bd::T_ViewerCarrierOptions as T_ViewerCarrierOptions;
