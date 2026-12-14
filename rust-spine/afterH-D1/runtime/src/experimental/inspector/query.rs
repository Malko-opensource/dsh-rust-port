//! `worker/inspection/query-router.ts` and `cordis-query.ts`: the non-CDP queries a source sends
//! the Worker (`query/request` -> `query/response`), one isolated peer per carrier. A peer
//! answers only for the generation the registry accepted on its own carrier; a stale or foreign
//! generation gets `stale-source`, a malformed request with recoverable ids gets
//! `invalid-request`, and one without them closes the carrier with 1008. Queries execute
//! synchronously against the committed Cordis tree, so a reply never outlives its generation.

use super::frames::{
    is_query_request_envelope, parse_query_frame_identity, parse_query_request_frame, query_failure_frame,
    query_success_frame, utf16_prefix, QueryIdentity,
};
use super::json::json_byte_length;
use super::network_store::SourceDescriptor;
use super::source::ConnectionId;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;

/// `InspectorQueryPeerTransport`.
pub trait QueryTransport: Send + Sync {
    fn send(&self, frame: Value);
    fn close(&self, code: u16, reason: &str);
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Accepted {
    source_id: String,
    generation: String,
}

struct QueryPeer {
    transport: Arc<dyn QueryTransport>,
    accepted: Option<Accepted>,
    in_flight: HashMap<String, Accepted>,
    closed: bool,
}

/// `InspectorQueryRouter`.
pub struct QueryRouter {
    max_frame_bytes: usize,
    peers: HashMap<ConnectionId, QueryPeer>,
    /// `activeBySource`: source id -> (generation, owning peer).
    active: HashMap<String, (String, ConnectionId)>,
}

impl QueryRouter {
    pub fn new(max_frame_bytes: usize) -> Self {
        Self { max_frame_bytes, peers: HashMap::new(), active: HashMap::new() }
    }

    /// Create query state for one carrier.
    pub fn open(&mut self, peer: ConnectionId, transport: Arc<dyn QueryTransport>) {
        self.peers.insert(peer, QueryPeer { transport, accepted: None, in_flight: HashMap::new(), closed: false });
    }

    /// `peer.accept`: admit the generation the registry accepted on this carrier.
    pub fn accept(&mut self, peer: ConnectionId, source_id: &str, generation: &str) {
        let Some(state) = self.peers.get_mut(&peer) else { return };
        if state.closed {
            return;
        }
        state.accepted = Some(Accepted { source_id: source_id.into(), generation: generation.into() });
        state.in_flight.clear();
        self.active.retain(|_, (_, owner)| *owner != peer);
        self.active.insert(source_id.into(), (generation.into(), peer));
    }

    /// Revoke query access when the registry closes one generation.
    pub fn disconnect(&mut self, source: &SourceDescriptor) {
        let Some((generation, peer)) = self.active.get(&source.source_id).cloned() else { return };
        if generation != source.generation {
            return;
        }
        self.active.remove(&source.source_id);
        if let Some(state) = self.peers.get_mut(&peer) {
            let revoked = Accepted { source_id: source.source_id.clone(), generation };
            if state.accepted.as_ref() == Some(&revoked) {
                state.accepted = None;
                state.in_flight.clear();
            }
        }
    }

    /// `peer.close`: stop this peer and unregister its generation.
    pub fn close_peer(&mut self, peer: ConnectionId) {
        if let Some(mut state) = self.peers.remove(&peer) {
            state.closed = true;
        }
        self.active.retain(|_, (_, owner)| *owner != peer);
    }

    /// Revoke every peer during shutdown.
    pub fn close(&mut self) {
        self.peers.clear();
        self.active.clear();
    }

    /// Consume a decoded carrier value when it is a query request; `tree` reads the committed
    /// Cordis tree. Returns whether the value belonged to the query protocol.
    pub fn receive(&mut self, peer: ConnectionId, value: &Value, tree: impl FnOnce() -> Value) -> bool {
        if !is_query_request_envelope(value) {
            return false;
        }
        let parsed = parse_query_request_frame(value).and_then(|frame| {
            if json_byte_length(value) > self.max_frame_bytes {
                return Err(format!("inspector protocol: query request exceeds {} bytes", self.max_frame_bytes));
            }
            Ok(frame)
        });
        let (identity, op) = match parsed {
            Ok(frame) => frame,
            Err(message) => {
                match parse_query_frame_identity(value) {
                    Ok(identity) => self.send_failure(peer, &identity, "invalid-request", &message),
                    Err(_) => self.reject_transport(peer, 1008, &message),
                }
                return true;
            }
        };
        let accepted = self.peers.get(&peer).and_then(|p| p.accepted.clone());
        let registered = accepted.as_ref().is_some_and(|a| {
            self.active.get(&a.source_id) == Some(&(a.generation.clone(), peer))
        });
        let matches = accepted
            .as_ref()
            .is_some_and(|a| a.source_id == identity.source_id && a.generation == identity.generation);
        let Some(accepted) = accepted.filter(|_| registered && matches) else {
            self.send_failure(peer, &identity, "stale-source", "Inspector query does not belong to the accepted source generation");
            return true;
        };
        let Some(state) = self.peers.get_mut(&peer) else { return true };
        if state.in_flight.contains_key(&identity.request_id) {
            self.send_failure(peer, &identity, "invalid-request", "Inspector query requestId is already in flight");
            return true;
        }
        state.in_flight.insert(identity.request_id.clone(), accepted);
        // `executeInspectorQuery`: `{ op, tree: reader.getTree() }`.
        let response = query_success_frame(&identity, json!({ "op": op, "tree": tree() }));
        if json_byte_length(&response) > self.max_frame_bytes {
            let message = format!("Inspector query result exceeds {} bytes", self.max_frame_bytes);
            self.send_failure(peer, &identity, "result-too-large", &message);
        } else if let Some(state) = self.peers.get(&peer) {
            state.transport.send(response);
        }
        if let Some(state) = self.peers.get_mut(&peer) {
            state.in_flight.remove(&identity.request_id);
        }
        true
    }

    fn send_failure(&mut self, peer: ConnectionId, identity: &QueryIdentity, code: &str, message: &str) {
        let Some(state) = self.peers.get(&peer) else { return };
        if state.closed {
            return;
        }
        let response = query_failure_frame(identity, code, message);
        if json_byte_length(&response) > self.max_frame_bytes {
            self.reject_transport(peer, 1009, "Inspector query error exceeds the frame limit");
            return;
        }
        state.transport.send(response);
    }

    fn reject_transport(&mut self, peer: ConnectionId, code: u16, reason: &str) {
        let transport = self.peers.get(&peer).map(|p| p.transport.clone());
        self.close_peer(peer);
        if let Some(transport) = transport {
            transport.close(code, &utf16_prefix(reason, 123));
        }
    }
}
