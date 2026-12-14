//! Port of `src/host/owner-authorization.ts`: the host's half of one owner authorization (a
//! transaction the page starts here, a single-use code the Relay issues, and the PKCE verifier only
//! this host holds).

use crate::experimental::liveshare_protocol::js_json::JsJson;
use indexmap::IndexMap;
use sha2::{Digest, Sha256};

use super::base64_url::base64_url;
use super::random::random_bytes;

/// Why one owner-authorization attempt was refused (`OwnerAuthorizationRefusal`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnerAuthorizationRefusal {
    UnknownTransaction,
    Expired,
    RelayChanged,
    InstanceChanged,
}

impl OwnerAuthorizationRefusal {
    pub const fn code(self) -> &'static str {
        match self {
            Self::UnknownTransaction => "unknown-transaction",
            Self::Expired => "expired",
            Self::RelayChanged => "relay-changed",
            Self::InstanceChanged => "instance-changed",
        }
    }
}

/// How one transaction ended (`OwnerLoginSettlement`): the stored identity status, or a stable
/// `owner-login-*` code.
#[derive(Clone, Debug, PartialEq)]
pub enum OwnerLoginSettlement {
    /// Held JSON (a host value enters through [`JsJson::from_plain`]).
    Ok {
        identity: JsJson,
    },
    Err {
        error: String,
    },
}

/// One transaction the host began (`OwnerAuthorizationTransaction`).
#[derive(Clone, Debug, PartialEq)]
pub struct OwnerAuthorizationTransaction {
    /// Single-use identifier, also the transaction's key.
    pub state: String,
    /// PKCE verifier, held only by this host.
    pub verifier: String,
    pub challenge: String,
    pub relay: String,
    pub instance_key: String,
    pub origin: String,
    /// Epoch milliseconds after which the transaction is refused.
    pub expires_at: f64,
}

/// What the page that began a transaction can learn about it now (`OwnerLoginView`).
#[derive(Clone, Debug, PartialEq)]
pub enum OwnerLoginView {
    AwaitingCode(OwnerAuthorizationTransaction),
    Redeeming,
    Settled(OwnerLoginSettlement),
}

/// What one completed transaction hands the redemption step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletedOwnerAuthorization {
    pub relay: String,
    pub instance_key: String,
    pub verifier: String,
}

#[derive(Clone, Debug)]
enum Record {
    AwaitingCode(OwnerAuthorizationTransaction),
    Redeeming {
        origin: String,
        retain_until: f64,
    },
    Settled {
        origin: String,
        retain_until: f64,
        settlement: OwnerLoginSettlement,
    },
}

/// One authorization's lifetime.
pub const DEFAULT_TTL_MS: f64 = 5.0 * 60.0 * 1000.0;

/// `OwnerAuthorizations`: the transactions this host began, kept in memory.
pub struct OwnerAuthorizations {
    records: IndexMap<String, Record>,
    ttl_ms: f64,
    now: Box<dyn Fn() -> f64 + Send + Sync>,
    random: Box<dyn Fn(usize) -> Vec<u8> + Send + Sync>,
}

impl Default for OwnerAuthorizations {
    fn default() -> Self {
        Self::new(None, None)
    }
}

/// `Date.now()`.
pub fn date_now() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_millis() as f64)
}

impl OwnerAuthorizations {
    /// `new OwnerAuthorizations({ ttlMs, now })`; production uses the defaults.
    pub fn new(ttl_ms: Option<f64>, now: Option<Box<dyn Fn() -> f64 + Send + Sync>>) -> Self {
        Self {
            records: IndexMap::new(),
            ttl_ms: ttl_ms.unwrap_or(DEFAULT_TTL_MS),
            now: now.unwrap_or_else(|| Box::new(date_now)),
            random: Box::new(random_bytes),
        }
    }

    /// Replace the random source (tests).
    pub fn with_random(mut self, random: Box<dyn Fn(usize) -> Vec<u8> + Send + Sync>) -> Self {
        self.random = random;
        self
    }

    /// `begin(input)`: mint a transaction; only the S256 challenge of its verifier is published.
    pub fn begin(
        &mut self,
        relay: &str,
        instance_key: &str,
        origin: &str,
    ) -> OwnerAuthorizationTransaction {
        self.sweep();
        let verifier = base64_url(&(self.random)(32));
        let transaction = OwnerAuthorizationTransaction {
            state: base64_url(&(self.random)(16)),
            challenge: base64_url(&Sha256::digest(verifier.as_bytes())),
            verifier,
            relay: relay.into(),
            instance_key: instance_key.into(),
            origin: origin.into(),
            expires_at: (self.now)() + self.ttl_ms,
        };
        self.records.insert(
            transaction.state.clone(),
            Record::AwaitingCode(transaction.clone()),
        );
        transaction
    }

    /// `complete(input)`: the verifier with its bindings, or the refusal.
    pub fn complete(
        &mut self,
        state: &str,
        relay: &str,
        instance_key: &str,
    ) -> Result<CompletedOwnerAuthorization, OwnerAuthorizationRefusal> {
        let Some(Record::AwaitingCode(transaction)) = self.records.get(state) else {
            return Err(OwnerAuthorizationRefusal::UnknownTransaction);
        };
        let transaction = transaction.clone();
        if (self.now)() >= transaction.expires_at {
            self.records.shift_remove(&transaction.state);
            return Err(OwnerAuthorizationRefusal::Expired);
        }
        if relay != transaction.relay {
            return Err(OwnerAuthorizationRefusal::RelayChanged);
        }
        if instance_key != transaction.instance_key {
            return Err(OwnerAuthorizationRefusal::InstanceChanged);
        }
        let retain_until = (self.now)() + self.ttl_ms;
        self.records.insert(
            transaction.state.clone(),
            Record::Redeeming {
                origin: transaction.origin.clone(),
                retain_until,
            },
        );
        Ok(CompletedOwnerAuthorization {
            relay: transaction.relay,
            instance_key: transaction.instance_key,
            verifier: transaction.verifier,
        })
    }

    /// `settle(state, settlement)`: an awaiting transaction settles only as a refusal; a redeeming
    /// one with its outcome; anything else records nothing.
    pub fn settle(&mut self, state: &str, settlement: OwnerLoginSettlement) {
        let origin = match self.records.get(state) {
            Some(Record::AwaitingCode(t))
                if matches!(settlement, OwnerLoginSettlement::Err { .. }) =>
            {
                t.origin.clone()
            }
            Some(Record::Redeeming { origin, .. }) => origin.clone(),
            _ => return,
        };
        let retain_until = (self.now)() + self.ttl_ms;
        self.records.insert(
            state.into(),
            Record::Settled {
                origin,
                retain_until,
                settlement,
            },
        );
    }

    /// `read(state, origin)`: the transaction's progress for the page bound to it.
    pub fn read(&mut self, state: &str, origin: &str) -> Option<OwnerLoginView> {
        self.sweep();
        match self.records.get(state)? {
            Record::AwaitingCode(t) => {
                (t.origin == origin).then(|| OwnerLoginView::AwaitingCode(t.clone()))
            }
            Record::Redeeming { origin: bound, .. } => {
                (bound == origin).then_some(OwnerLoginView::Redeeming)
            }
            Record::Settled {
                origin: bound,
                settlement,
                ..
            } => (bound == origin).then(|| OwnerLoginView::Settled(settlement.clone())),
        }
    }

    /// `cancel(state)`: whether this host still held the transaction.
    pub fn cancel(&mut self, state: &str) -> bool {
        self.records.shift_remove(state).is_some()
    }

    fn sweep(&mut self) {
        let now = (self.now)();
        self.records.retain(|_, record| {
            let until = match record {
                Record::AwaitingCode(t) => t.expires_at,
                Record::Redeeming { retain_until, .. } | Record::Settled { retain_until, .. } => {
                    *retain_until
                }
            };
            now < until
        });
    }
}

/// `ownerAuthorizeUrl(input)`: the Relay page the browser opens to sign in.
pub fn owner_authorize_url(
    relay: &str,
    state: &str,
    challenge: &str,
    instance_key: &str,
    origin: &str,
) -> Result<String, String> {
    let mut url = url::Url::parse(&format!("{relay}/__liveshare/owner-authorize"))
        .map_err(|_| "Invalid URL".to_owned())?;
    // `searchParams.set`: replace the first pair of that name and drop the rest, else append.
    let mut pairs: Vec<(String, String)> = url.query_pairs().into_owned().collect();
    for (key, value) in [
        ("state", state),
        ("code_challenge", challenge),
        ("instance", instance_key),
        ("origin", origin),
        ("mode", "poll"),
    ] {
        match pairs.iter().position(|(k, _)| k == key) {
            Some(first) => {
                pairs[first].1 = value.into();
                let mut index = 0;
                pairs.retain(|(k, _)| {
                    index += 1;
                    k != key || index - 1 == first
                });
            }
            None => pairs.push((key.into(), value.into())),
        }
    }
    url.query_pairs_mut().clear().extend_pairs(pairs);
    Ok(url.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Arc;

    const START: f64 = 1_792_713_600_000.0; // 2026-10-23T00:00:00Z
    const RELAY: &str = "https://relay.example";
    const INSTANCE: &str = "instance-one";
    const ORIGIN: &str = "https://dsh.example.test";

    /// host-owner-authorization.spec.ts `store`: one store over a clock the test controls.
    fn store(ttl: f64) -> (OwnerAuthorizations, Arc<AtomicU64>) {
        let now = Arc::new(AtomicU64::new(START.to_bits()));
        let clock = now.clone();
        let store = OwnerAuthorizations::new(
            Some(ttl),
            Some(Box::new(move || {
                f64::from_bits(clock.load(Ordering::SeqCst))
            })),
        );
        (store, now)
    }

    fn advance(now: &AtomicU64, ms: f64) {
        let next = f64::from_bits(now.load(Ordering::SeqCst)) + ms;
        now.store(next.to_bits(), Ordering::SeqCst);
    }

    fn ok_identity() -> OwnerLoginSettlement {
        OwnerLoginSettlement::Ok {
            identity: JsJson::from_plain(serde_json::json!({"state": "verified", "relay": RELAY})),
        }
    }

    fn refused(error: &str) -> OwnerLoginSettlement {
        OwnerLoginSettlement::Err {
            error: error.into(),
        }
    }

    #[test]
    fn one_completion_gets_the_verifier_and_consumes_the_transaction() {
        let (mut store, _) = store(DEFAULT_TTL_MS);
        let t = store.begin(RELAY, INSTANCE, ORIGIN);
        assert_eq!(
            (t.relay.as_str(), t.instance_key.as_str()),
            (RELAY, INSTANCE)
        );
        assert_ne!(t.verifier, t.challenge);
        assert!(t
            .challenge
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'));
        assert_eq!(
            t.challenge,
            base64_url(&Sha256::digest(t.verifier.as_bytes()))
        );
        assert_eq!((t.verifier.len(), t.state.len()), (43, 22));
        assert_eq!(
            store.complete(&t.state, RELAY, INSTANCE),
            Ok(CompletedOwnerAuthorization {
                relay: RELAY.into(),
                instance_key: INSTANCE.into(),
                verifier: t.verifier.clone(),
            })
        );
        assert_eq!(
            store.complete(&t.state, RELAY, INSTANCE),
            Err(OwnerAuthorizationRefusal::UnknownTransaction)
        );
        assert_eq!(
            store.complete("never-issued", RELAY, INSTANCE),
            Err(OwnerAuthorizationRefusal::UnknownTransaction)
        );
    }

    #[test]
    fn deadlines_bindings_cancel_and_sweep() {
        let (mut store, now) = store(1_000.0);
        let t = store.begin(RELAY, INSTANCE, ORIGIN);
        advance(&now, 1_001.0);
        assert_eq!(
            store.complete(&t.state, RELAY, INSTANCE),
            Err(OwnerAuthorizationRefusal::Expired)
        );
        assert_eq!(
            store.complete(&t.state, RELAY, INSTANCE),
            Err(OwnerAuthorizationRefusal::UnknownTransaction)
        );
        let t = store.begin(RELAY, INSTANCE, ORIGIN);
        assert_eq!(
            store
                .complete(&t.state, "https://other-relay.example", INSTANCE)
                .map_err(|e| e.code()),
            Err("relay-changed")
        );
        assert_eq!(
            store
                .complete(&t.state, RELAY, "instance-two")
                .map_err(|e| e.code()),
            Err("instance-changed")
        );
        assert!(store.complete(&t.state, RELAY, INSTANCE).is_ok());
        let t = store.begin(RELAY, INSTANCE, ORIGIN);
        assert!(store.cancel(&t.state));
        assert!(!store.cancel(&t.state));
        // A new attempt sweeps the expired one and keeps a live one.
        let stale = store.begin(RELAY, INSTANCE, ORIGIN);
        advance(&now, 600.0);
        let live = store.begin(RELAY, INSTANCE, ORIGIN);
        advance(&now, 500.0);
        let fresh = store.begin(RELAY, INSTANCE, ORIGIN);
        assert_eq!(
            store.complete(&stale.state, RELAY, INSTANCE),
            Err(OwnerAuthorizationRefusal::UnknownTransaction)
        );
        assert!(store.complete(&live.state, RELAY, INSTANCE).is_ok());
        assert!(store.complete(&fresh.state, RELAY, INSTANCE).is_ok());
        // The production defaults: five minutes on the wall clock.
        let mut defaults = OwnerAuthorizations::default();
        let before = date_now();
        let expires = defaults.begin(RELAY, INSTANCE, ORIGIN).expires_at;
        assert!(expires >= before + DEFAULT_TTL_MS && expires <= date_now() + DEFAULT_TTL_MS);
    }

    #[test]
    fn settlement_is_read_by_the_bound_page_only() {
        let (mut store, now) = store(1_000.0);
        let t = store.begin(RELAY, INSTANCE, ORIGIN);
        assert_eq!(
            store.read(&t.state, ORIGIN),
            Some(OwnerLoginView::AwaitingCode(t.clone()))
        );
        assert_eq!(store.read(&t.state, "https://other.example.test"), None);
        store.complete(&t.state, RELAY, INSTANCE).unwrap();
        assert_eq!(
            store.read(&t.state, ORIGIN),
            Some(OwnerLoginView::Redeeming)
        );
        assert_eq!(store.read(&t.state, "https://other.example.test"), None);
        store.settle(&t.state, ok_identity());
        assert_eq!(
            store.read(&t.state, ORIGIN),
            Some(OwnerLoginView::Settled(ok_identity()))
        );
        store.settle(&t.state, refused("owner-login-failed"));
        assert_eq!(
            store.read(&t.state, ORIGIN),
            Some(OwnerLoginView::Settled(ok_identity()))
        );
        store.settle("unknown", refused("owner-login-failed"));
        assert_eq!(store.read("unknown", ORIGIN), None);
        // Awaiting a code, only a refusal settles.
        let waiting = store.begin(RELAY, INSTANCE, ORIGIN);
        store.settle(&waiting.state, ok_identity());
        assert!(matches!(
            store.read(&waiting.state, ORIGIN),
            Some(OwnerLoginView::AwaitingCode(_))
        ));
        store.settle(&waiting.state, refused("owner-login-expired"));
        assert_eq!(
            store.read(&waiting.state, ORIGIN),
            Some(OwnerLoginView::Settled(refused("owner-login-expired")))
        );
        assert_eq!(
            store.complete(&waiting.state, RELAY, INSTANCE),
            Err(OwnerAuthorizationRefusal::UnknownTransaction)
        );
        // A settlement lasts one lifetime.
        let lapsed = store.begin(RELAY, INSTANCE, ORIGIN);
        store.complete(&lapsed.state, RELAY, INSTANCE).unwrap();
        store.settle(&lapsed.state, ok_identity());
        advance(&now, 999.0);
        assert!(store.read(&lapsed.state, ORIGIN).is_some());
        advance(&now, 1.0);
        assert_eq!(store.read(&lapsed.state, ORIGIN), None);
    }

    #[test]
    fn the_authorize_url_carries_every_binding() {
        assert_eq!(
            owner_authorize_url(RELAY, "state-one", "challenge-one", INSTANCE, ORIGIN).unwrap(),
            "https://relay.example/__liveshare/owner-authorize?state=state-one&code_challenge=challenge-one&instance=instance-one&origin=https%3A%2F%2Fdsh.example.test&mode=poll"
        );
    }
}
