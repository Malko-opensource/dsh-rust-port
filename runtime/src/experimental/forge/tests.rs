//! Cases translated from `packages/experimental/forge/tests/{cadence,watch,parts,registry}.spec.ts`.
//! The simulator stands in for vitest fake timers and the fake providers, whose reads resolve at
//! once: `advance(ms)` fires the timer at each wake time up to the target, as
//! `vi.advanceTimersByTimeAsync` does.

use super::keys::change_request_key;
use super::poller::{Delivery, KnownState, ListenerId, PollConfig, Poller, Reading, StatusLevel};
use super::registry::{ForgeProvider, ForgeRegistry};
use super::schedule::{ChangeRequestState, ChecksRollup, Mergeability, PollStatus};
use super::types::{ChangeRequestRef, ForgeFailure, ForgeRepository, StatusBody};
use std::collections::HashMap;

const START: f64 = 1_000_000.0;

fn config() -> PollConfig {
    PollConfig {
        active_interval_ms: 1_000.0,
        idle_interval_ms: 4_000.0,
        max_backoff_ms: 16_000.0,
        fetch_timeout_ms: 500.0,
    }
}

/// `config` of watch.spec.ts.
fn watch_config() -> PollConfig {
    PollConfig {
        active_interval_ms: 1_000.0,
        idle_interval_ms: 5_000.0,
        max_backoff_ms: 6_000.0,
        fetch_timeout_ms: 500.0,
    }
}

fn demo() -> ForgeRepository {
    ForgeRepository {
        forge: "fake".into(),
        host: "fake.test".into(),
        owner: "Octo".into(),
        name: "Demo".into(),
    }
}

fn r(number: u64) -> ChangeRequestRef {
    ChangeRequestRef {
        repository: demo(),
        number,
    }
}

fn r_in(number: u64, repository: ForgeRepository) -> ChangeRequestRef {
    ChangeRequestRef { repository, number }
}

fn snapshot(state: &str, mergeability: &str, rollup: &str) -> StatusBody {
    StatusBody::from_value(serde_json::json!({
        "state": state, "mergeability": mergeability, "checksRollup": rollup, "headSha": "a".repeat(40)
    }))
    .unwrap()
}

fn open_ok() -> StatusBody {
    snapshot("open", "mergeable", "success")
}

struct FakeProvider {
    forge: String,
    hosts: Vec<String>,
    briefs: bool,
    snapshot_batch: Option<f64>,
    brief_batch: Option<f64>,
}

impl FakeProvider {
    fn new(forge: &str, hosts: &[&str]) -> Self {
        Self {
            forge: forge.into(),
            hosts: hosts.iter().map(|h| h.to_string()).collect(),
            briefs: false,
            snapshot_batch: None,
            brief_batch: None,
        }
    }
    fn serves(&self, host: &str) -> bool {
        self.hosts
            .iter()
            .any(|h| h.to_lowercase() == host.to_lowercase())
    }
}

impl ForgeProvider for FakeProvider {
    fn forge(&self) -> &str {
        &self.forge
    }
    fn hosts(&self) -> &[String] {
        &self.hosts
    }
    fn label(&self) -> &str {
        "Fake"
    }
    fn change_request_noun(&self) -> &str {
        "pull-request"
    }
    fn snapshot_batch_size(&self) -> Option<f64> {
        self.snapshot_batch
    }
    fn brief_batch_size(&self) -> Option<f64> {
        self.brief_batch
    }
    fn reads_briefs(&self) -> bool {
        self.briefs
    }
    fn repository_from_remote(&self, url: &str) -> Option<ForgeRepository> {
        let rest = url.strip_prefix("fake://")?;
        let parts: Vec<&str> = rest.split('/').collect();
        if parts.len() != 3 || parts.iter().any(|p| p.is_empty()) || !self.serves(parts[0]) {
            return None;
        }
        Some(ForgeRepository {
            forge: self.forge.clone(),
            host: parts[0].into(),
            owner: parts[1].into(),
            name: parts[2].into(),
        })
    }
    fn change_request_from_url(&self, url: &str) -> Option<ChangeRequestRef> {
        let rest = url.strip_prefix("https://")?;
        let parts: Vec<&str> = rest.split('/').collect();
        if parts.len() != 5 || parts[3] != "change" || !self.serves(parts[0]) {
            return None;
        }
        if parts[4].is_empty() || !parts[4].bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        Some(ChangeRequestRef {
            repository: ForgeRepository {
                forge: self.forge.clone(),
                host: parts[0].into(),
                owner: parts[1].into(),
                name: parts[2].into(),
            },
            number: parts[4].parse().ok()?,
        })
    }
    fn change_request_url(&self, t: &ChangeRequestRef) -> String {
        format!(
            "https://{}/{}/{}/change/{}",
            t.repository.host, t.repository.owner, t.repository.name, t.number
        )
    }
    fn file_url(&self, t: &ChangeRequestRef, commit: &str, path: &str) -> String {
        format!(
            "https://{}/{}/{}/file/{commit}/{path}",
            t.repository.host, t.repository.owner, t.repository.name
        )
    }
}

/// What a read does instead of answering from `results`.
#[derive(Clone)]
enum Impl {
    Results,
    Throw(String),
    Empty,
}

struct Sim {
    now: f64,
    reg: ForgeRegistry,
    results: HashMap<String, StatusBody>,
    fetch_impl: Impl,
    fetches: Vec<Vec<u64>>,
    brief_fetches: Vec<Vec<u64>>,
    deliveries: Vec<Delivery>,
}

impl Sim {
    fn new(config: PollConfig, provider: Option<FakeProvider>) -> Self {
        let mut reg = ForgeRegistry::new(Poller::new(config).unwrap());
        if let Some(p) = provider {
            reg.register(Box::new(p), START).unwrap();
        }
        Self {
            now: START,
            reg,
            results: HashMap::new(),
            fetch_impl: Impl::Results,
            fetches: Vec::new(),
            brief_fetches: Vec::new(),
            deliveries: Vec::new(),
        }
    }

    fn with(provider: FakeProvider, numbers: &[u64]) -> Self {
        Self::with_config(config(), provider, numbers)
    }

    fn with_config(config: PollConfig, provider: FakeProvider, numbers: &[u64]) -> Self {
        let mut sim = Self::new(config, Some(provider));
        for n in numbers {
            sim.results.insert(r(*n).key(), open_ok());
        }
        sim
    }

    fn set(&mut self, n: u64, body: StatusBody) {
        self.results.insert(r(n).key(), body);
    }

    fn read(&mut self, refs: &[ChangeRequestRef], briefs: bool) -> Result<Reading, ForgeFailure> {
        let numbers = refs.iter().map(|t| t.number).collect();
        if briefs {
            self.brief_fetches.push(numbers);
        } else {
            self.fetches.push(numbers);
        }
        match &self.fetch_impl {
            Impl::Throw(message) if !briefs => {
                Err(ForgeFailure::new("unavailable", message.clone()))
            }
            Impl::Empty if !briefs => Ok(Reading {
                kind: StatusLevel::Snapshot,
                results: HashMap::new(),
            }),
            _ => Ok(Reading {
                kind: if briefs {
                    StatusLevel::Brief
                } else {
                    StatusLevel::Snapshot
                },
                results: refs
                    .iter()
                    .map(|t| {
                        let key = t.key();
                        let result = self
                            .results
                            .get(&key)
                            .cloned()
                            .ok_or_else(|| ForgeFailure::new("not-found", "missing"));
                        (key, result)
                    })
                    .collect(),
            }),
        }
    }

    fn fire(&mut self) {
        let poller = &mut self.reg.poller;
        let jobs = poller.poll(self.now);
        for mut job in jobs {
            while let Some(part) = self.reg.poller.next_part(&mut job, self.now) {
                let result = match part.missing.clone() {
                    Some(missing) => Err(missing),
                    None => {
                        let refs = part.refs.clone();
                        self.read(&refs, part.reads_briefs)
                    }
                };
                let outcome = self.reg.poller.complete_part(&job, part, result, self.now);
                self.deliveries.extend(outcome.deliveries);
                if outcome.stop {
                    break;
                }
            }
            self.reg.poller.finish(job);
        }
    }

    fn advance(&mut self, ms: f64) {
        let target = self.now + ms;
        for _ in 0..10_000 {
            match self.reg.poller.next_wake() {
                Some(wake) if wake <= target => {
                    self.now = self.now.max(wake);
                    self.fire();
                }
                _ => break,
            }
        }
        self.now = target;
    }

    fn watch(&mut self, n: u64) -> ListenerId {
        self.reg.poller.watch(&r(n), None, self.now)
    }
    fn watch_brief(&mut self, n: u64) -> ListenerId {
        self.reg.poller.watch_brief(&r(n), None, self.now)
    }
    fn updates(&self, listener: ListenerId) -> Vec<&super::poller::ChangeRequestUpdate> {
        self.deliveries
            .iter()
            .filter_map(|d| match d {
                Delivery::Snapshot {
                    listener: l,
                    update,
                }
                | Delivery::Brief {
                    listener: l,
                    update,
                } if *l == listener => Some(update),
                _ => None,
            })
            .collect()
    }
}

fn brief_provider() -> FakeProvider {
    let mut p = FakeProvider::new("fake", &["fake.test"]);
    p.briefs = true;
    p
}

fn plain_provider() -> FakeProvider {
    FakeProvider::new("fake", &["fake.test"])
}

// cadence.spec.ts

#[test]
fn reads_a_change_request_past_its_midpoint_with_one_that_is_due() {
    let mut sim = Sim::with(brief_provider(), &[1, 2]);
    sim.watch_brief(1);
    sim.advance(1_000.0);
    sim.watch_brief(2);
    sim.advance(0.0);
    assert_eq!(sim.brief_fetches, vec![vec![1], vec![2]]);
    sim.advance(2_999.0);
    assert_eq!(sim.brief_fetches.len(), 2);
    sim.advance(1.0);
    assert_eq!(sim.brief_fetches[2..], [vec![1, 2]]);
    sim.advance(8_000.0);
    assert_eq!(sim.brief_fetches[3..], [vec![1, 2], vec![1, 2]]);
}

#[test]
fn reads_change_requests_past_their_midpoints_with_the_first_poll_of_a_new_watch() {
    let mut sim = Sim::with(brief_provider(), &[1, 2]);
    sim.watch_brief(1);
    sim.advance(2_000.0);
    sim.watch_brief(2);
    sim.advance(0.0);
    assert_eq!(sim.brief_fetches, vec![vec![1], vec![1, 2]]);
}

#[test]
fn reads_a_failing_change_request_only_when_its_own_backoff_ends() {
    let mut sim = Sim::with(brief_provider(), &[1]);
    sim.watch_brief(1);
    sim.watch_brief(2);
    sim.advance(14_000.0);
    assert_eq!(
        sim.brief_fetches,
        vec![vec![1, 2], vec![1, 2], vec![1, 2], vec![1], vec![1, 2]]
    );
}

#[test]
fn takes_along_only_change_requests_read_at_the_same_level() {
    let mut sim = Sim::with(brief_provider(), &[1, 2]);
    sim.watch(1);
    sim.watch_brief(2);
    sim.advance(1_000.0);
    sim.reg.poller.refresh(&r(2), None, sim.now);
    sim.advance(3_000.0);
    assert_eq!(sim.fetches, vec![vec![1], vec![1]]);
    assert_eq!(sim.brief_fetches, vec![vec![2], vec![2]]);
    sim.advance(1_000.0);
    assert_eq!(sim.brief_fetches, vec![vec![2], vec![2], vec![2]]);
}

#[test]
fn polls_once_at_the_active_interval_after_a_first_unknown_mergeability() {
    let mut sim = Sim::with(plain_provider(), &[]);
    sim.set(1, snapshot("open", "unknown", "success"));
    sim.watch(1);
    sim.advance(1_000.0);
    assert_eq!(sim.fetches.len(), 2);
    sim.advance(3_999.0);
    assert_eq!(sim.fetches.len(), 2);
    sim.set(1, open_ok());
    sim.advance(1.0);
    assert_eq!(sim.fetches.len(), 3);
    sim.set(1, snapshot("open", "unknown", "success"));
    sim.advance(4_000.0);
    assert_eq!(sim.fetches.len(), 4);
    sim.advance(1_000.0);
    assert_eq!(sim.fetches.len(), 5);
    sim.advance(3_999.0);
    assert_eq!(sim.fetches.len(), 5);
}

#[test]
fn counts_an_unknown_mergeability_the_brief_watcher_already_knew() {
    let mut sim = Sim::with(brief_provider(), &[]);
    sim.set(1, snapshot("open", "unknown", "success"));
    let known = KnownState {
        status: PollStatus {
            state: ChangeRequestState::Open,
            mergeability: Mergeability::Unknown,
            checks_rollup: ChecksRollup::Success,
        },
        fetched_at: START - 1_000.0,
    };
    sim.reg.poller.watch_brief(&r(1), Some(known), sim.now);
    sim.advance(3_999.0);
    assert_eq!(sim.brief_fetches.len(), 1);
    sim.advance(1.0);
    assert_eq!(sim.brief_fetches.len(), 2);
}

#[test]
fn leaves_a_change_request_alone_when_a_refresh_allows_its_age() {
    let mut sim = Sim::with(brief_provider(), &[1]);
    sim.watch_brief(1);
    sim.advance(500.0);
    let now = sim.now;
    sim.reg.poller.refresh(&r(1), Some(500.0), now);
    sim.reg.poller.refresh(&r(9), Some(500.0), now);
    sim.advance(1.0);
    assert_eq!(sim.brief_fetches.len(), 1);
    let now = sim.now;
    sim.reg.poller.refresh(&r(1), Some(500.0), now);
    sim.advance(0.0);
    assert_eq!(sim.brief_fetches.len(), 2);
}

#[test]
fn counts_the_read_its_watcher_knew_as_the_latest_poll() {
    let mut sim = Sim::with(brief_provider(), &[1]);
    let known = KnownState {
        status: PollStatus {
            state: ChangeRequestState::Open,
            mergeability: Mergeability::Mergeable,
            checks_rollup: ChecksRollup::Success,
        },
        fetched_at: START - 100.0,
    };
    sim.reg.poller.watch_brief(&r(1), Some(known), sim.now);
    sim.reg.poller.refresh(&r(1), Some(500.0), sim.now);
    sim.advance(401.0);
    assert!(sim.brief_fetches.is_empty());
    let now = sim.now;
    sim.reg.poller.refresh(&r(1), Some(500.0), now);
    sim.advance(0.0);
    assert_eq!(sim.brief_fetches, vec![vec![1]]);
}

#[test]
fn leaves_a_merged_change_request_alone_for_a_bounded_refresh() {
    let mut sim = Sim::with(plain_provider(), &[]);
    sim.set(1, snapshot("merged", "mergeable", "success"));
    sim.watch(1);
    sim.advance(10_000.0);
    let now = sim.now;
    sim.reg.poller.refresh(&r(1), Some(0.0), now);
    sim.advance(0.0);
    assert_eq!(sim.fetches.len(), 1);
    let now = sim.now;
    sim.reg.poller.refresh(&r(1), None, now);
    sim.advance(0.0);
    assert_eq!(sim.fetches.len(), 2);
}

#[test]
fn polls_an_announced_change_at_the_active_interval_for_one_idle_interval() {
    let mut sim = Sim::with(brief_provider(), &[1]);
    sim.watch_brief(1);
    sim.advance(500.0);
    let now = sim.now;
    sim.reg.poller.expect_change(&r(1), now);
    sim.reg.poller.expect_change(&r(9), now);
    sim.advance(0.0);
    assert_eq!(sim.brief_fetches, vec![vec![1], vec![1]]);
    sim.advance(3_999.0);
    assert_eq!(sim.brief_fetches.len(), 5);
    sim.advance(1.0);
    assert_eq!(sim.brief_fetches.len(), 6);
    sim.advance(3_999.0);
    assert_eq!(sim.brief_fetches.len(), 6);
    sim.advance(1.0);
    assert_eq!(sim.brief_fetches.len(), 7);
}

#[test]
fn ends_an_announced_change_once_checks_run() {
    let mut sim = Sim::with(plain_provider(), &[1]);
    sim.watch(1);
    sim.advance(0.0);
    sim.set(1, snapshot("open", "mergeable", "pending"));
    let now = sim.now;
    sim.reg.poller.expect_change(&r(1), now);
    sim.advance(0.0);
    sim.set(1, open_ok());
    sim.advance(1_000.0);
    assert_eq!(sim.fetches.len(), 3);
    sim.advance(3_999.0);
    assert_eq!(sim.fetches.len(), 3);
    sim.advance(1.0);
    assert_eq!(sim.fetches.len(), 4);
}

#[test]
fn ends_an_announced_change_for_closed_and_merged() {
    for (state, fetches) in [("closed", 3), ("merged", 2)] {
        let mut sim = Sim::with(plain_provider(), &[]);
        sim.set(1, snapshot(state, "mergeable", "success"));
        sim.watch(1);
        sim.advance(0.0);
        let now = sim.now;
        sim.reg.poller.expect_change(&r(1), now);
        sim.advance(3_999.0);
        assert_eq!(sim.fetches.len(), 2, "{state}");
        sim.advance(1.0);
        assert_eq!(sim.fetches.len(), fetches, "{state}");
    }
}

#[test]
fn polls_every_15_seconds_while_checks_run_and_every_60_by_default() {
    let mut sim = Sim::new(PollConfig::default(), Some(plain_provider()));
    sim.set(1, snapshot("open", "mergeable", "pending"));
    sim.watch(1);
    sim.advance(14_999.0);
    assert_eq!(sim.fetches.len(), 1);
    sim.set(1, open_ok());
    sim.advance(1.0);
    assert_eq!(sim.fetches.len(), 2);
    sim.advance(59_999.0);
    assert_eq!(sim.fetches.len(), 2);
    sim.advance(1.0);
    assert_eq!(sim.fetches.len(), 3);
}

// watch.spec.ts

#[test]
fn batches_due_change_requests_of_one_forge_into_one_fetch() {
    let mut sim = Sim::with_config(watch_config(), plain_provider(), &[]);
    sim.watch(1);
    sim.watch(2);
    sim.advance(0.0);
    assert_eq!(sim.fetches, vec![vec![1, 2]]);
}

#[test]
fn polls_pending_active_settled_idle_and_stops_at_terminal() {
    let mut sim = Sim::with_config(watch_config(), plain_provider(), &[]);
    sim.set(1, snapshot("open", "mergeable", "pending"));
    sim.watch(1);
    sim.advance(0.0);
    sim.advance(999.0);
    assert_eq!(sim.fetches.len(), 1);
    sim.set(1, open_ok());
    sim.advance(1.0);
    assert_eq!(sim.fetches.len(), 2);
    sim.advance(4_999.0);
    assert_eq!(sim.fetches.len(), 2);
    sim.set(1, snapshot("merged", "mergeable", "success"));
    sim.advance(1.0);
    assert_eq!(sim.fetches.len(), 3);
    sim.advance(60_000.0);
    assert_eq!(sim.fetches.len(), 3);
    // An action that settles (submitReview) refreshes the watch.
    let now = sim.now;
    sim.reg.poller.refresh(&r(1), None, now);
    sim.advance(0.0);
    assert_eq!(sim.fetches.len(), 4);
}

#[test]
fn backs_off_after_consecutive_failures_and_resets_after_success() {
    let mut sim = Sim::with_config(watch_config(), plain_provider(), &[]);
    let listener = sim.watch(1);
    sim.advance(0.0);
    let first = sim.updates(listener)[0].clone();
    assert_eq!(first.key, r(1).key());
    assert_eq!(first.fetched_at, 1_000_000.0);
    assert_eq!(first.result, Err(ForgeFailure::new("not-found", "missing")));
    sim.advance(1_999.0);
    assert_eq!(sim.fetches.len(), 1);
    sim.advance(1.0);
    assert_eq!(sim.fetches.len(), 2);
    sim.advance(3_999.0);
    assert_eq!(sim.fetches.len(), 2);
    sim.advance(1.0);
    assert_eq!(sim.fetches.len(), 3);
    sim.advance(5_999.0);
    assert_eq!(sim.fetches.len(), 3);
    sim.set(1, snapshot("open", "mergeable", "pending"));
    sim.advance(1.0);
    assert_eq!(sim.fetches.len(), 4);
    sim.advance(1_000.0);
    assert_eq!(sim.fetches.len(), 5);
}

#[test]
fn refreshes_a_watched_change_request_including_after_terminal() {
    let mut sim = Sim::with_config(watch_config(), plain_provider(), &[]);
    sim.set(1, snapshot("merged", "mergeable", "success"));
    sim.watch(1);
    sim.advance(60_000.0);
    assert_eq!(sim.fetches.len(), 1);
    let now = sim.now;
    sim.reg.poller.refresh(&r(1), None, now);
    sim.reg.poller.refresh(&r(9), None, now);
    sim.advance(0.0);
    assert_eq!(sim.fetches, vec![vec![1], vec![1]]);
}

#[test]
fn reports_unavailable_when_the_provider_throws_omits_or_is_removed() {
    let mut sim = Sim::with_config(watch_config(), plain_provider(), &[]);
    sim.fetch_impl = Impl::Throw("network down".into());
    let listener = sim.watch(1);
    sim.advance(0.0);
    let last = |sim: &Sim| sim.updates(listener).last().unwrap().result.clone();
    assert_eq!(
        last(&sim),
        Err(ForgeFailure::new("unavailable", "network down"))
    );
    sim.fetch_impl = Impl::Throw("plain failure".into());
    sim.advance(2_000.0);
    assert_eq!(
        last(&sim),
        Err(ForgeFailure::new("unavailable", "plain failure"))
    );
    sim.fetch_impl = Impl::Empty;
    sim.advance(4_000.0);
    assert_eq!(
        last(&sim),
        Err(ForgeFailure::new(
            "unavailable",
            format!("provider returned no result for {}", r(1).key())
        ))
    );
    let now = sim.now;
    let out = sim.reg.unregister("fake", now);
    sim.deliveries.extend(out);
    let gone = Err(ForgeFailure::new(
        "unavailable",
        "no provider is registered for \"fake\"",
    ));
    assert_eq!(last(&sim), gone);
    sim.advance(6_000.0);
    assert_eq!(sim.updates(listener).len(), 5);
    assert_eq!(last(&sim), gone);
}

#[test]
fn notifies_only_the_watches_of_the_forge_whose_provider_left() {
    let mut sim = Sim::with_config(watch_config(), plain_provider(), &[1]);
    let other = ForgeRepository {
        forge: "other".into(),
        host: "other.test".into(),
        owner: "Octo".into(),
        name: "Demo".into(),
    };
    sim.reg
        .register(Box::new(FakeProvider::new("other", &["other.test"])), START)
        .unwrap();
    sim.results.insert(r_in(5, other.clone()).key(), open_ok());
    let affected = sim.watch(1);
    let unaffected = sim.reg.poller.watch(&r_in(5, other), None, sim.now);
    sim.advance(0.0);
    let now = sim.now;
    let out = sim.reg.unregister("fake", now);
    sim.deliveries.extend(out);
    assert_eq!(
        sim.updates(affected)
            .last()
            .unwrap()
            .result
            .as_ref()
            .unwrap_err()
            .code,
        "unavailable"
    );
    assert_eq!(sim.updates(unaffected).len(), 1);
}

#[test]
fn stops_polling_after_the_last_listener_leaves() {
    let mut sim = Sim::with_config(watch_config(), plain_provider(), &[1]);
    let listener = sim.watch(1);
    sim.advance(0.0);
    sim.reg.poller.unwatch(listener);
    sim.advance(60_000.0);
    assert_eq!(sim.fetches.len(), 1);
    assert!(sim.reg.poller.next_wake().is_none());
}

// parts.spec.ts

#[test]
fn calls_a_provider_once_per_snapshot_batch_size_per_host() {
    let mut provider = FakeProvider::new("fake", &["fake.test", "second.test"]);
    provider.briefs = true;
    provider.snapshot_batch = Some(2.0);
    let mut sim = Sim::new(config(), Some(provider));
    let second = ForgeRepository {
        host: "second.test".into(),
        ..demo()
    };
    let upper = ForgeRepository {
        host: "FAKE.test".into(),
        ..demo()
    };
    let refs = [
        r(1),
        r_in(2, second.clone()),
        r_in(3, upper),
        r(4),
        r_in(5, second.clone()),
        r_in(6, second),
    ];
    for t in &refs {
        sim.reg.poller.watch(t, None, sim.now);
    }
    sim.advance(0.0);
    assert_eq!(sim.fetches, vec![vec![1, 3], vec![4], vec![2, 5], vec![6]]);
}

#[test]
fn reads_briefs_in_calls_of_brief_batch_size() {
    for (snapshot_batch, brief_batch, calls) in [
        (Some(5.0), Some(2.0), vec![vec![1, 2], vec![3]]),
        (Some(2.0), None, vec![vec![1, 2, 3]]),
    ] {
        let mut provider = FakeProvider::new("fake", &["fake.test", "second.test"]);
        provider.briefs = true;
        provider.snapshot_batch = snapshot_batch;
        provider.brief_batch = brief_batch;
        let mut sim = Sim::new(config(), Some(provider));
        for n in [1, 2, 3] {
            sim.set(n, open_ok());
            sim.watch_brief(n);
        }
        sim.advance(0.0);
        assert_eq!(sim.brief_fetches, calls);
        assert!(sim.fetches.is_empty());
    }
}

// registry.spec.ts

#[test]
fn rejects_invalid_intervals_at_load() {
    for (key, value) in [
        ("activeIntervalMs", 0.0),
        ("idleIntervalMs", -1.0),
        ("maxBackoffMs", 1.5),
        ("fetchTimeoutMs", 2_147_483_648.0),
    ] {
        let mut c = PollConfig::default();
        match key {
            "activeIntervalMs" => c.active_interval_ms = value,
            "idleIntervalMs" => c.idle_interval_ms = value,
            "maxBackoffMs" => c.max_backoff_ms = value,
            _ => c.fetch_timeout_ms = value,
        }
        let message = Poller::new(c).err().unwrap();
        assert_eq!(
            message,
            format!("forge: {key} must be a positive integer no greater than 2147483647")
        );
    }
    let short = PollConfig {
        active_interval_ms: 30_000.0,
        max_backoff_ms: 1_000.0,
        ..PollConfig::default()
    };
    assert!(Poller::new(short)
        .err()
        .unwrap()
        .contains("maxBackoffMs must be greater than or equal to activeIntervalMs"));
    for max in [1_000.0, 2_000.0] {
        let ok = PollConfig {
            active_interval_ms: 1_000.0,
            max_backoff_ms: max,
            ..PollConfig::default()
        };
        assert!(Poller::new(ok).is_ok());
    }
}

#[test]
fn resolves_remotes_and_urls_through_the_provider_that_serves_their_host() {
    let mut reg = ForgeRegistry::new(Poller::new(PollConfig::default()).unwrap());
    reg.register(Box::new(FakeProvider::new("fake", &["fake.test"])), 0.0)
        .unwrap();
    reg.register(Box::new(FakeProvider::new("other", &["other.test"])), 0.0)
        .unwrap();
    assert_eq!(
        reg.repository_from_remote("fake://fake.test/Octo/Demo"),
        Some(demo())
    );
    assert_eq!(
        reg.change_request_from_url("https://fake.test/Octo/Demo/change/7"),
        Some(r(7))
    );
    assert_eq!(reg.repository_from_remote("https://unknown.test/a/b"), None);
    assert_eq!(
        reg.change_request_from_url("https://unknown.test/a/b/pull/1"),
        None
    );
    assert_eq!(
        reg.change_request_from_url("https://other.test/a/b/change/2"),
        Some(ChangeRequestRef {
            repository: ForgeRepository {
                forge: "other".into(),
                host: "other.test".into(),
                owner: "a".into(),
                name: "b".into()
            },
            number: 2
        })
    );
}

#[test]
fn refuses_a_provider_listing_a_host_another_serves_without_case() {
    let mut reg = ForgeRegistry::new(Poller::new(PollConfig::default()).unwrap());
    reg.register(
        Box::new(FakeProvider::new("fake", &["fake.test", "shared.test"])),
        0.0,
    )
    .unwrap();
    let err = reg
        .register(
            Box::new(FakeProvider::new("other", &["other.test", "Shared.TEST"])),
            0.0,
        )
        .unwrap_err();
    assert_eq!(
        err,
        "forge: host \"Shared.TEST\" is already served by the \"fake\" provider"
    );
    assert!(reg.describe("other").is_none());
    let again = reg
        .register(Box::new(FakeProvider::new("fake", &["x.test"])), 0.0)
        .unwrap_err();
    assert_eq!(
        again,
        "forge: a provider for \"fake\" is already registered"
    );
    assert_eq!(
        reg.change_request_url(&r_in(
            1,
            ForgeRepository {
                forge: "none".into(),
                ..demo()
            }
        ))
        .unwrap_err(),
        "forge: no provider is registered for \"none\""
    );
}

#[test]
fn rejects_batch_sizes_that_are_not_positive_safe_integers() {
    let mut reg = ForgeRegistry::new(Poller::new(PollConfig::default()).unwrap());
    let mut p = FakeProvider::new("fake", &["fake.test"]);
    p.brief_batch = Some(0.5);
    assert_eq!(
        reg.register(Box::new(p), 0.0).unwrap_err(),
        "forge: briefBatchSize of the \"fake\" provider must be a positive safe integer"
    );
}

#[test]
fn builds_case_insensitive_keys() {
    let upper = change_request_key("fake", "FAKE.test", "OCTO", "DEMO", 9);
    assert_eq!(upper, "fake:fake.test/octo/demo#9");
    assert_eq!(r(9).key(), upper);
}

// index.ts `fetch`: once the registration a fetch started with is replaced, the fetch returns before claiming
// its next part, so the replaced provider's remaining parts are never read.
#[test]
fn stops_claiming_parts_after_the_registration_is_replaced() {
    let mut provider = plain_provider();
    provider.snapshot_batch = Some(1.0);
    let mut sim = Sim::with(provider, &[1, 2]);
    sim.watch(1);
    sim.watch(2);
    let mut jobs = sim.reg.poller.poll(sim.now);
    assert_eq!(jobs.len(), 1);
    let mut job = jobs.remove(0);
    let first = sim
        .reg
        .poller
        .next_part(&mut job, sim.now)
        .expect("first part");
    assert_eq!(first.refs.len(), 1);
    let shape = super::poller::ProviderShape {
        snapshot_batch_size: Some(1),
        brief_batch_size: None,
        reads_briefs: false,
    };
    sim.reg.poller.provider_admitted("fake", shape, sim.now);
    assert!(sim.reg.poller.next_part(&mut job, sim.now).is_none());
    sim.reg.poller.finish(job);
    // Control: without the replacement the second part is claimed.
    let mut provider = plain_provider();
    provider.snapshot_batch = Some(1.0);
    let mut sim = Sim::with(provider, &[1, 2]);
    sim.watch(1);
    sim.watch(2);
    let mut job = sim.reg.poller.poll(sim.now).remove(0);
    assert!(sim.reg.poller.next_part(&mut job, sim.now).is_some());
    assert!(sim.reg.poller.next_part(&mut job, sim.now).is_some());
}
