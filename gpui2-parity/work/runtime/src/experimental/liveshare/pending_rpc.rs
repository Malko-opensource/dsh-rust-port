//! Port of `src/owner-gateway/pending-rpc.ts`: correlate IPC requests by worker-issued tokens and
//! Relay ids by their exact socket.

use std::collections::HashMap;
use std::hash::Hash;

/// One request and the exact Relay connection that may receive its response.
#[derive(Clone, Debug, PartialEq)]
pub struct PendingRequest<T> {
    pub token: String,
    pub share_id: String,
    pub id: i64,
    pub owner: T,
    /// `Date.now()` when the request was registered.
    pub since: f64,
}

/// Request identities remain distinct when a Relay reconnects and reuses its numeric ids.
#[derive(Debug)]
pub struct PendingRpc<T> {
    tokens: HashMap<String, (T, i64)>,
    /// Per socket, in insertion order (`Map` iteration order), as `clear` returns them.
    owners: Vec<(T, Vec<PendingRequest<T>>)>,
}

impl<T: Clone + Eq + Hash> Default for PendingRpc<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone + Eq + Hash> PendingRpc<T> {
    pub fn new() -> Self {
        Self {
            tokens: HashMap::new(),
            owners: Vec::new(),
        }
    }

    fn requests_mut(&mut self, owner: &T) -> Option<&mut Vec<PendingRequest<T>>> {
        self.owners
            .iter_mut()
            .find(|(o, _)| o == owner)
            .map(|(_, r)| r)
    }

    /// Register a request with a new IPC token (`randomUUID()`). An id already pending on the same
    /// socket is the original's thrown error.
    pub fn add(
        &mut self,
        share_id: &str,
        id: i64,
        owner: T,
        now: f64,
    ) -> Result<PendingRequest<T>, String> {
        let token = uuid::Uuid::new_v4().to_string();
        self.add_with_token(token, share_id, id, owner, now)
    }

    /// [`add`](Self::add) with a chosen token (tests).
    pub fn add_with_token(
        &mut self,
        token: String,
        share_id: &str,
        id: i64,
        owner: T,
        now: f64,
    ) -> Result<PendingRequest<T>, String> {
        let request = PendingRequest {
            token,
            share_id: share_id.to_owned(),
            id,
            owner: owner.clone(),
            since: now,
        };
        if self.requests_mut(&owner).is_none() {
            self.owners.push((owner.clone(), Vec::new()));
        }
        let requests = self.requests_mut(&owner).expect("inserted above");
        if requests.iter().any(|r| r.id == id) {
            return Err("Error: Relay request id is already pending on this socket".into());
        }
        requests.push(request.clone());
        self.tokens.insert(request.token.clone(), (owner, id));
        Ok(request)
    }

    /// Claim an answer only when token, share and Relay id all match.
    pub fn take(&mut self, token: &str, share_id: &str, id: i64) -> Option<PendingRequest<T>> {
        let (owner, pending_id) = self.tokens.get(token)?.clone();
        let matches = self
            .requests_mut(&owner)
            .and_then(|requests| requests.iter().find(|r| r.id == pending_id))
            .is_some_and(|r| r.share_id == share_id && r.id == id);
        if !matches {
            return None;
        }
        self.cancel(&owner, pending_id)
    }

    /// Remove one socket-local request.
    pub fn cancel(&mut self, owner: &T, id: i64) -> Option<PendingRequest<T>> {
        let at = self.owners.iter().position(|(o, _)| o == owner)?;
        let requests = &mut self.owners[at].1;
        let index = requests.iter().position(|r| r.id == id)?;
        let request = requests.remove(index);
        self.tokens.remove(&request.token);
        if requests.is_empty() {
            self.owners.remove(at);
        }
        Some(request)
    }

    /// Remove all requests on a closed socket, in the order they were added.
    pub fn clear(&mut self, owner: &T) -> Vec<PendingRequest<T>> {
        let Some(at) = self.owners.iter().position(|(o, _)| o == owner) else {
            return Vec::new();
        };
        let (_, requests) = self.owners.remove(at);
        for request in &requests {
            self.tokens.remove(&request.token);
        }
        requests
    }
}

#[cfg(test)]
mod tests {
    //! `tests/gateway-pending-rpc.spec.ts`, every case.
    use super::*;

    fn take<T: Clone + Eq + Hash>(
        p: &mut PendingRpc<T>,
        r: &PendingRequest<T>,
    ) -> Option<PendingRequest<T>> {
        p.take(&r.token, &r.share_id, r.id)
    }

    #[test]
    fn distinguishes_equal_relay_ids_across_shares_and_socket_generations() {
        let mut pending = PendingRpc::new();
        let alice = pending.add("share-a", 1, 1u32, 0.0).unwrap();
        let other_share = pending.add("share-b", 1, 2, 0.0).unwrap();
        assert_eq!(pending.clear(&1), vec![alice.clone()]);
        let bob = pending.add("share-a", 1, 3, 0.0).unwrap();
        let tokens: std::collections::HashSet<_> = [&alice.token, &bob.token, &other_share.token]
            .into_iter()
            .collect();
        assert_eq!(tokens.len(), 3);
        assert_eq!(take(&mut pending, &alice), None);
        assert_eq!(take(&mut pending, &bob).map(|r| r.owner), Some(3));
        assert_eq!(take(&mut pending, &other_share), Some(other_share));
    }

    #[test]
    fn keeps_pending_work_when_a_response_mismatches_share_or_relay_id() {
        let mut pending = PendingRpc::new();
        let request = pending.add("share-a", 1, 1u32, 0.0).unwrap();
        assert_eq!(pending.take(&request.token, "share-b", 1), None);
        assert_eq!(pending.take(&request.token, "share-a", 2), None);
        assert_eq!(take(&mut pending, &request), Some(request.clone()));
        assert_eq!(take(&mut pending, &request), None);
    }

    #[test]
    fn cancels_only_the_request_on_the_specified_socket() {
        let mut pending = PendingRpc::new();
        let a = pending.add("share", 1, 1u32, 0.0).unwrap();
        let b = pending.add("share", 1, 2, 0.0).unwrap();
        assert_eq!(pending.cancel(&1, 2), None);
        assert_eq!(pending.cancel(&1, 1), Some(a.clone()));
        assert_eq!(pending.cancel(&1, 1), None);
        assert_eq!(pending.clear(&1), vec![]);
        assert_eq!(take(&mut pending, &a), None);
        assert_eq!(take(&mut pending, &b), Some(b));
    }

    #[test]
    fn removes_all_socket_requests_and_refuses_silent_duplicate_ids() {
        let mut pending = PendingRpc::new();
        let a = pending.add("share", 1, 1u32, 0.0).unwrap();
        let b = pending.add("share", 2, 1, 0.0).unwrap();
        let err = pending.add("share", 1, 1, 0.0).unwrap_err();
        assert!(err.contains("already pending"), "{err}");
        assert_eq!(pending.clear(&1), vec![a.clone(), b.clone()]);
        assert_eq!(take(&mut pending, &a), None);
        assert_eq!(take(&mut pending, &b), None);
        assert_ne!(pending.add("share", 1, 1, 0.0).unwrap().token, a.token);
    }
}
