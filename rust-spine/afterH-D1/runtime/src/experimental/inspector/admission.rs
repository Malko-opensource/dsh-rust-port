//! Application admission for the DevTools routes (`/inspector/devtools*` and the
//! `/inspector/devtools/cdp` relay). The original registered both on the Host WebServer with
//! `auth: 'required'` and then refused any peer whose principal is not the owner. The Rust
//! runtime has no WebServer principal model, so the host installs an [`InspectorAdmission`];
//! without one every request is denied with 503, the original carrier's answer for a required
//! route that no authorization listener admitted.

use std::net::SocketAddr;

/// The principal kind the original routes require (`peer.principal.kind === 'owner'`).
pub const OWNER_PRINCIPAL: &str = "owner";

/// `WebAuthRequest['transport']`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transport {
    Http,
    Upgrade,
}

/// `WebAuthRequest`: what the authorizer sees, before any route work happens.
pub struct AdmissionRequest<'a> {
    pub method: &'a str,
    /// Request target as received (path and query).
    pub target: &'a str,
    /// Lower-cased header names.
    pub headers: &'a [(String, String)],
    pub transport: Transport,
    pub remote: Option<SocketAddr>,
}

/// The admitted peer (`Connection` peer reduced to its principal kind).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InspectorPeer {
    pub principal_kind: String,
}

/// `WebAdmission`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Admission {
    Allow(InspectorPeer),
    /// 401 unauthenticated, 403 refused (e.g. untrusted Origin), 503 unavailable.
    Deny(u16),
}

/// Host-supplied authorizer (`webserver/authorize` for a `required` route).
pub trait InspectorAdmission: Send + Sync {
    fn authorize(&self, request: &AdmissionRequest<'_>) -> Admission;
}

/// What a DevTools route does with one request.
#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    Serve,
    /// Carrier refusal: bare status, empty body.
    Deny(u16),
    /// Authenticated peer that is not the owner: 403 with `cache-control: no-store`.
    NotOwner,
}

/// Admission plus the owner check, in the original order.
pub fn decide(admission: Option<&dyn InspectorAdmission>, request: &AdmissionRequest<'_>) -> Decision {
    let Some(admission) = admission else { return Decision::Deny(503) };
    match admission.authorize(request) {
        Admission::Deny(status) => Decision::Deny(status),
        Admission::Allow(peer) if peer.principal_kind == OWNER_PRINCIPAL => Decision::Serve,
        Admission::Allow(_) => Decision::NotOwner,
    }
}

/// Body of the WebServer's HTTP denial for `status`.
pub fn http_denial_body(status: u16) -> &'static str {
    match status {
        401 => "unauthorized",
        503 => "authentication unavailable",
        _ => "forbidden",
    }
}

/// Reason phrase for a refusal status line.
pub fn reason(status: u16) -> &'static str {
    match status {
        401 => "Unauthorized",
        403 => "Forbidden",
        503 => "Service Unavailable",
        _ => "Error",
    }
}
