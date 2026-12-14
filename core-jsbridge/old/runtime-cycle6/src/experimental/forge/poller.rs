//! Shared status polling of watched change requests (`ForgeService` in
//! `packages/experimental/forge/src/index.ts`), as a state machine without I/O.
//!
//! The original keeps one timer and runs provider fetches as promises. Here the host owns the
//! clock and the provider calls: it sleeps until [`Poller::next_wake`], calls [`Poller::poll`],
//! and drives each returned [`FetchJob`] with [`Poller::next_part`] /
//! [`Poller::complete_part`] / [`Poller::finish`]. Listener callbacks become [`Delivery`]
//! values returned in the order the original calls listeners.

use super::schedule::{
    backoff_delay, next_poll_delay, ChangeRequestState, ChecksRollup, Mergeability, PollIntervals,
    PollStatus,
};
use super::types::{ChangeRequestRef, ForgeFailure, StatusBody};
use indexmap::{IndexMap, IndexSet};
use std::collections::{HashMap, HashSet};

/// `MAX_TIMER_DELAY_MS` of `@deepseek-ai/dsh-timeout`.
pub const MAX_TIMER_DELAY_MS: f64 = 2_147_483_647.0;

/// Identity of one watcher, as the listener function is in the original.
pub type ListenerId = u64;

/// What a poll reads: the brief of a change request, or the snapshot that holds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatusLevel {
    Brief,
    Snapshot,
}

impl StatusLevel {
    fn name(self) -> &'static str {
        match self {
            Self::Brief => "brief",
            Self::Snapshot => "snapshot",
        }
    }
}

/// `ForgeService.Config`, defaults 15 s / 60 s / 600 s / 30 s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PollConfig {
    pub active_interval_ms: f64,
    pub idle_interval_ms: f64,
    pub max_backoff_ms: f64,
    pub fetch_timeout_ms: f64,
}

impl Default for PollConfig {
    fn default() -> Self {
        Self {
            active_interval_ms: 15_000.0,
            idle_interval_ms: 60_000.0,
            max_backoff_ms: 600_000.0,
            fetch_timeout_ms: 30_000.0,
        }
    }
}

fn is_safe_integer(value: f64) -> bool {
    value.is_finite() && value.trunc() == value && value.abs() <= 9_007_199_254_740_991.0
}

impl PollConfig {
    /// The constructor checks of `ForgeService`, with its messages.
    pub fn validate(&self) -> Result<(), String> {
        for (key, value) in [
            ("activeIntervalMs", self.active_interval_ms),
            ("idleIntervalMs", self.idle_interval_ms),
            ("maxBackoffMs", self.max_backoff_ms),
            ("fetchTimeoutMs", self.fetch_timeout_ms),
        ] {
            if !is_safe_integer(value) || value <= 0.0 || value > MAX_TIMER_DELAY_MS {
                return Err(format!(
                    "forge: {key} must be a positive integer no greater than 2147483647"
                ));
            }
        }
        if self.max_backoff_ms < self.active_interval_ms {
            return Err(
                "forge: maxBackoffMs must be greater than or equal to activeIntervalMs".into(),
            );
        }
        Ok(())
    }

    fn intervals(&self) -> PollIntervals {
        PollIntervals {
            active_interval_ms: self.active_interval_ms,
            idle_interval_ms: self.idle_interval_ms,
            max_backoff_ms: self.max_backoff_ms,
        }
    }
}

/// The state a brief watcher last saw (`ChangeRequestKnownState`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KnownState {
    pub status: PollStatus,
    pub fetched_at: f64,
}

/// One snapshot poll result (`ChangeRequestUpdate`).
#[derive(Clone, Debug, PartialEq)]
pub struct ChangeRequestUpdate {
    pub key: String,
    pub fetched_at: f64,
    pub result: Result<StatusBody, ForgeFailure>,
}

/// What reaches a listener.
#[derive(Clone, Debug, PartialEq)]
pub enum Delivery {
    /// A snapshot poll result for a snapshot watcher.
    Snapshot {
        listener: ListenerId,
        update: ChangeRequestUpdate,
    },
    /// A brief (or the snapshot that holds it, unchanged) for a brief watcher.
    Brief {
        listener: ListenerId,
        update: ChangeRequestUpdate,
    },
}

/// The results of one provider read, keyed by change request key.
#[derive(Clone, Debug)]
pub struct Reading {
    /// `Snapshot` when the provider's `fetch` answered, `Brief` for `fetchBriefs`.
    pub kind: StatusLevel,
    pub results: HashMap<String, Result<StatusBody, ForgeFailure>>,
}

/// What a registered provider tells the poller about its reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProviderShape {
    pub snapshot_batch_size: Option<usize>,
    pub brief_batch_size: Option<usize>,
    /// Whether the provider implements `fetchBriefs`.
    pub reads_briefs: bool,
}

#[derive(Clone, Copy, Debug)]
struct Registered {
    shape: ProviderShape,
    generation: u64,
}

enum Outcome {
    Snapshot(StatusBody),
    Brief(StatusBody),
    Failure(ForgeFailure, StatusLevel),
}

struct Watch {
    id: u64,
    key: String,
    reference: ChangeRequestRef,
    listeners: IndexSet<ListenerId>,
    brief_listeners: IndexSet<ListenerId>,
    latest: Option<ChangeRequestUpdate>,
    due_at: Option<f64>,
    join_at: Option<f64>,
    reading: Option<StatusLevel>,
    polled_at: Option<f64>,
    unknown_mergeability: bool,
    expecting_until: Option<f64>,
    failures: f64,
    stale_head: Option<String>,
}

impl Watch {
    fn level(&self) -> StatusLevel {
        if self.listeners.is_empty() {
            StatusLevel::Brief
        } else {
            StatusLevel::Snapshot
        }
    }
}

struct Timing {
    due_at: Option<f64>,
    join_at: Option<f64>,
    polled_at: Option<f64>,
    unknown_mergeability: bool,
}

/// One fetch of one forge at one level, started by [`Poller::poll`].
#[derive(Debug)]
pub struct FetchJob {
    pub forge: String,
    pub level: StatusLevel,
    batch: Vec<(String, u64)>,
    generation: Option<u64>,
    parts: Vec<Vec<(String, u64)>>,
    next: usize,
}

/// One provider call a [`FetchJob`] needs.
#[derive(Debug)]
pub struct PartRead {
    /// The change requests to read, in batch order.
    pub refs: Vec<ChangeRequestRef>,
    /// Call `fetchBriefs` (true) or `fetch` (false).
    pub reads_briefs: bool,
    /// Set when no provider serves the forge: complete the part with this failure.
    pub missing: Option<ForgeFailure>,
    claimed: Vec<(String, u64)>,
}

/// Result of completing one part.
#[derive(Debug, Default)]
pub struct PartOutcome {
    pub deliveries: Vec<Delivery>,
    /// The registration changed or the poller stopped: discard the rest and call `finish`.
    pub stop: bool,
}

/// The polling registry of watched change requests.
pub struct Poller {
    config: PollConfig,
    providers: HashMap<String, Registered>,
    watches: IndexMap<String, Watch>,
    fetching: HashSet<String>,
    owners: HashMap<ListenerId, String>,
    next_id: u64,
    next_generation: u64,
    stopped: bool,
}

fn lane_of(forge: &str, level: StatusLevel) -> String {
    format!("{}:{forge}", level.name())
}

fn wait_of(settled_at: f64, delay: Option<f64>) -> (Option<f64>, Option<f64>) {
    match delay {
        None => (None, None),
        Some(delay) => (Some(settled_at + delay), Some(settled_at + delay / 2.0)),
    }
}

/// `no provider is registered for "<forge>"`, the `unavailable` failure without a provider.
pub fn missing(forge: &str) -> ForgeFailure {
    ForgeFailure::new(
        "unavailable",
        format!("no provider is registered for \"{forge}\""),
    )
}

impl Poller {
    /// Validate `config` as the service constructor does.
    pub fn new(config: PollConfig) -> Result<Self, String> {
        config.validate()?;
        Ok(Self {
            config,
            providers: HashMap::new(),
            watches: IndexMap::new(),
            fetching: HashSet::new(),
            owners: HashMap::new(),
            next_id: 1,
            next_generation: 1,
            stopped: false,
        })
    }

    pub fn config(&self) -> PollConfig {
        self.config
    }

    /// A provider was admitted or replaced for `forge`: its watches poll at once.
    pub fn provider_admitted(&mut self, forge: &str, shape: ProviderShape, now: f64) {
        let generation = self.next_generation;
        self.next_generation += 1;
        self.providers
            .insert(forge.to_string(), Registered { shape, generation });
        for watch in self.watches.values_mut() {
            if watch.reference.repository.forge == forge {
                watch.due_at = Some(now);
            }
        }
    }

    /// The provider of `forge` was withdrawn: its watches settle as `unavailable` at their level.
    pub fn provider_withdrawn(&mut self, forge: &str, now: f64) -> Vec<Delivery> {
        self.providers.remove(forge);
        let keys: Vec<String> = self
            .watches
            .values()
            .filter(|w| w.reference.repository.forge == forge)
            .map(|w| w.key.clone())
            .collect();
        let mut out = Vec::new();
        for key in keys {
            let level = self.watches[&key].level();
            self.settle(
                &key,
                Outcome::Failure(missing(forge), level),
                None,
                now,
                &mut out,
            );
        }
        out
    }

    /// Service disposal: no further polls; in-flight jobs stop at their next part.
    pub fn stop(&mut self) {
        self.stopped = true;
    }

    fn alloc(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn open(&mut self, reference: &ChangeRequestRef, timing: Timing) -> String {
        let key = reference.key();
        if !self.watches.contains_key(&key) {
            let id = self.alloc();
            self.watches.insert(
                key.clone(),
                Watch {
                    id,
                    key: key.clone(),
                    reference: reference.clone(),
                    listeners: IndexSet::new(),
                    brief_listeners: IndexSet::new(),
                    latest: None,
                    due_at: timing.due_at,
                    join_at: timing.join_at,
                    reading: None,
                    polled_at: timing.polled_at,
                    unknown_mergeability: timing.unknown_mergeability,
                    expecting_until: None,
                    failures: 0.0,
                    stale_head: None,
                },
            );
        }
        key
    }

    /// `forge.watch(ref, listener, { maxAgeMs })`.
    pub fn watch(
        &mut self,
        reference: &ChangeRequestRef,
        max_age_ms: Option<f64>,
        now: f64,
    ) -> ListenerId {
        let key = self.open(
            reference,
            Timing {
                due_at: Some(now),
                join_at: None,
                polled_at: None,
                unknown_mergeability: false,
            },
        );
        let listener = self.alloc();
        let watch = self.watches.get_mut(&key).expect("opened");
        let outdated = match &watch.latest {
            None => watch.listeners.is_empty(),
            Some(latest) => max_age_ms.is_some_and(|max| now - latest.fetched_at > max),
        };
        watch.listeners.insert(listener);
        if outdated && watch.reading != Some(StatusLevel::Snapshot) {
            watch.due_at = Some(now);
        }
        self.owners.insert(listener, key);
        listener
    }

    /// `forge.watchBrief(ref, listener, known)`.
    pub fn watch_brief(
        &mut self,
        reference: &ChangeRequestRef,
        known: Option<KnownState>,
        now: f64,
    ) -> ListenerId {
        let timing = match known {
            None => Timing {
                due_at: Some(now),
                join_at: None,
                polled_at: None,
                unknown_mergeability: false,
            },
            Some(known) => {
                let (due_at, join_at) = wait_of(
                    known.fetched_at,
                    next_poll_delay(known.status, self.config.intervals(), false),
                );
                Timing {
                    due_at,
                    join_at,
                    polled_at: Some(known.fetched_at),
                    unknown_mergeability: known.status.mergeability == Mergeability::Unknown,
                }
            }
        };
        let key = self.open(reference, timing);
        let listener = self.alloc();
        self.watches
            .get_mut(&key)
            .expect("opened")
            .brief_listeners
            .insert(listener);
        self.owners.insert(listener, key);
        listener
    }

    /// The disposer of a watch: polling stops when the last watcher of either kind leaves.
    pub fn unwatch(&mut self, listener: ListenerId) {
        let Some(key) = self.owners.remove(&listener) else {
            return;
        };
        if let Some(watch) = self.watches.get_mut(&key) {
            watch.listeners.shift_remove(&listener);
            watch.brief_listeners.shift_remove(&listener);
            if watch.listeners.is_empty() && watch.brief_listeners.is_empty() {
                self.watches.shift_remove(&key);
            }
        }
    }

    /// `forge.refresh(ref, { maxAgeMs })`.
    pub fn refresh(&mut self, reference: &ChangeRequestRef, max_age_ms: Option<f64>, now: f64) {
        let Some(watch) = self.watches.get_mut(&reference.key()) else {
            return;
        };
        if let Some(max) = max_age_ms {
            if watch.due_at.is_none() && watch.reading.is_none() {
                return;
            }
            if watch.polled_at.is_some_and(|at| now - at <= max) {
                return;
            }
        }
        watch.due_at = Some(now);
    }

    /// `forge.expectChange(ref)`.
    pub fn expect_change(&mut self, reference: &ChangeRequestRef, now: f64) {
        let Some(watch) = self.watches.get_mut(&reference.key()) else {
            return;
        };
        watch.expecting_until = Some(now + self.config.idle_interval_ms);
        watch.due_at = Some(now);
    }

    /// Poll at once after the first `stale` read or write at `head_sha` (`staleRead`).
    pub fn stale_read(
        &mut self,
        reference: &ChangeRequestRef,
        head_sha: &str,
        code: &str,
        now: f64,
    ) {
        let key = reference.key();
        let Some(watch) = self.watches.get_mut(&key) else {
            return;
        };
        if code != "stale" || watch.stale_head.as_deref() == Some(head_sha) {
            return;
        }
        watch.stale_head = Some(head_sha.to_string());
        self.refresh(reference, None, now);
    }

    /// `forge.latest(ref)`.
    pub fn latest(&self, reference: &ChangeRequestRef) -> Option<&ChangeRequestUpdate> {
        self.watches.get(&reference.key())?.latest.as_ref()
    }

    /// The latest snapshot's `baseSha` when it names `head_sha` (what `diff` passes on).
    pub fn base_for_head(&self, reference: &ChangeRequestRef, head_sha: &str) -> Option<String> {
        let latest = self.latest(reference)?;
        let body = latest.result.as_ref().ok()?;
        if body.value.get("headSha")?.as_str()? != head_sha {
            return None;
        }
        Some(body.value.get("baseSha")?.as_str()?.to_string())
    }

    /// When the timer fires next (absolute ms), as `schedule()` computes it.
    pub fn next_wake(&self) -> Option<f64> {
        if self.stopped {
            return None;
        }
        let mut next: Option<f64> = None;
        for watch in self.watches.values() {
            let Some(due) = watch.due_at else { continue };
            if self
                .fetching
                .contains(&lane_of(&watch.reference.repository.forge, watch.level()))
            {
                continue;
            }
            next = Some(next.map_or(due, |n: f64| n.min(due)));
        }
        next
    }

    /// The timer fired: start one fetch per lane with a due watch.
    pub fn poll(&mut self, now: f64) -> Vec<FetchJob> {
        if self.stopped {
            return Vec::new();
        }
        let mut lanes: IndexMap<String, (String, StatusLevel, Vec<(String, u64)>, bool)> =
            IndexMap::new();
        for watch in self.watches.values() {
            let forge = &watch.reference.repository.forge;
            let level = watch.level();
            let lane = lane_of(forge, level);
            let Some(due_at) = watch.due_at else { continue };
            if self.fetching.contains(&lane) {
                continue;
            }
            let due = due_at <= now;
            if !due && watch.join_at.is_none_or(|join| join > now) {
                continue;
            }
            let entry = lanes
                .entry(lane)
                .or_insert_with(|| (forge.clone(), level, Vec::new(), false));
            entry.2.push((watch.key.clone(), watch.id));
            entry.3 |= due;
        }
        let mut jobs = Vec::new();
        for (lane, (forge, level, batch, due)) in lanes {
            if !due {
                continue;
            }
            self.fetching.insert(lane);
            for (key, _) in &batch {
                let watch = self.watches.get_mut(key).expect("batched");
                watch.due_at = None;
                watch.reading = Some(level);
            }
            let registered = self.providers.get(&forge).copied();
            let parts = parts_of(&batch, &self.watches, registered.map(|r| r.shape), level);
            jobs.push(FetchJob {
                forge,
                level,
                batch,
                generation: registered.map(|r| r.generation),
                parts,
                next: 0,
            });
        }
        jobs
    }

    /// The next provider call of `job`, or `None` once every part was read.
    pub fn next_part(&mut self, job: &mut FetchJob, now: f64) -> Option<PartRead> {
        while job.next < job.parts.len() {
            // `fetch` stops at a registration other than the one it started with: a withdrawn or replaced
            // provider's remaining parts are never claimed (its withdrawal settled their watches).
            let current = self.providers.get(&job.forge).map(|r| r.generation);
            if current != job.generation {
                job.next = job.parts.len();
                return None;
            }
            let part = job.parts[job.next].clone();
            job.next += 1;
            let claimed = self.claim(&part, job.level, now);
            if claimed.is_empty() {
                continue;
            }
            let registered = self.providers.get(&job.forge).copied();
            let refs = claimed
                .iter()
                .map(|(key, _)| self.watches[key].reference.clone())
                .collect();
            let current = registered.filter(|r| Some(r.generation) == job.generation);
            return Some(PartRead {
                refs,
                reads_briefs: job.level == StatusLevel::Brief
                    && current.is_some_and(|r| r.shape.reads_briefs),
                missing: if job.generation.is_none() {
                    Some(missing(&job.forge))
                } else {
                    None
                },
                claimed,
            });
        }
        None
    }

    fn claim(
        &mut self,
        part: &[(String, u64)],
        level: StatusLevel,
        now: f64,
    ) -> Vec<(String, u64)> {
        let mut reading = Vec::new();
        for (key, id) in part {
            let Some(watch) = self.watches.get_mut(key) else {
                continue;
            };
            if watch.id != *id || watch.reading != Some(level) {
                continue;
            }
            if watch.level() != level {
                watch.reading = None;
                watch.due_at.get_or_insert(now);
                continue;
            }
            watch.due_at = None;
            watch.polled_at = Some(now);
            reading.push((key.clone(), *id));
        }
        reading
    }

    /// Settle one part with what its provider call returned; a rejected or timed-out call is
    /// `Err(unavailable failure)` carrying the error's message.
    pub fn complete_part(
        &mut self,
        job: &FetchJob,
        part: PartRead,
        result: Result<Reading, ForgeFailure>,
        now: f64,
    ) -> PartOutcome {
        let current = self.providers.get(&job.forge).map(|r| r.generation);
        if self.stopped || current != job.generation {
            return PartOutcome {
                deliveries: Vec::new(),
                stop: true,
            };
        }
        let mut out = Vec::new();
        for (key, id) in part.claimed {
            let Some(watch) = self.watches.get_mut(&key) else {
                continue;
            };
            if watch.id != id {
                continue;
            }
            if watch.reading == Some(job.level) {
                watch.reading = None;
            }
            let refresh_at = watch.due_at;
            let outcome = match &result {
                Err(failure) => Outcome::Failure(failure.clone(), job.level),
                Ok(reading) => outcome_of(&key, job.level, reading),
            };
            self.settle(&key, outcome, refresh_at, now, &mut out);
        }
        PartOutcome {
            deliveries: out,
            stop: false,
        }
    }

    /// The fetch settled (the `finally` of `fetch`).
    pub fn finish(&mut self, job: FetchJob) {
        self.fetching.remove(&lane_of(&job.forge, job.level));
        for (key, id) in job.batch {
            if let Some(watch) = self.watches.get_mut(&key) {
                if watch.id == id && watch.reading == Some(job.level) {
                    watch.reading = None;
                }
            }
        }
    }

    fn settle(
        &mut self,
        key: &str,
        outcome: Outcome,
        refresh_at: Option<f64>,
        fetched_at: f64,
        out: &mut Vec<Delivery>,
    ) {
        let config = self.config;
        let watch = self.watches.get_mut(key).expect("settled watch");
        let mut update: Option<ChangeRequestUpdate> = None;
        let brief: ChangeRequestUpdate;
        let wait: (Option<f64>, Option<f64>);
        match outcome {
            Outcome::Failure(failure, level) => {
                watch.failures += 1.0;
                brief = ChangeRequestUpdate {
                    key: key.to_string(),
                    fetched_at,
                    result: Err(failure),
                };
                if level == StatusLevel::Snapshot {
                    update = Some(brief.clone());
                }
                wait = (
                    Some(fetched_at + backoff_delay(watch.failures, config.intervals())),
                    None,
                );
            }
            Outcome::Snapshot(_) | Outcome::Brief(_) => {
                let (body, is_snapshot) = match outcome {
                    Outcome::Snapshot(body) => (body, true),
                    Outcome::Brief(body) => (body, false),
                    Outcome::Failure(..) => unreachable!(),
                };
                watch.failures = 0.0;
                if is_snapshot {
                    update = Some(ChangeRequestUpdate {
                        key: key.to_string(),
                        fetched_at,
                        result: Ok(body.clone()),
                    });
                }
                let state = body.status;
                brief = ChangeRequestUpdate {
                    key: key.to_string(),
                    fetched_at,
                    result: Ok(body),
                };
                let mut delay =
                    next_poll_delay(state, config.intervals(), watch.unknown_mergeability);
                if let Some(until) = watch.expecting_until {
                    if state.state != ChangeRequestState::Open
                        || state.checks_rollup == ChecksRollup::Pending
                        || fetched_at >= until
                    {
                        watch.expecting_until = None;
                    } else {
                        delay = Some(config.active_interval_ms);
                    }
                }
                wait = wait_of(fetched_at, delay);
                watch.unknown_mergeability = state.mergeability == Mergeability::Unknown;
            }
        }
        if let Some(update) = &update {
            watch.latest = Some(update.clone());
        }
        watch.due_at = refresh_at.or(wait.0);
        watch.join_at = if refresh_at.is_none() { wait.1 } else { None };
        if let Some(update) = update {
            for listener in watch.listeners.iter() {
                out.push(Delivery::Snapshot {
                    listener: *listener,
                    update: update.clone(),
                });
            }
        }
        for listener in watch.brief_listeners.iter() {
            out.push(Delivery::Brief {
                listener: *listener,
                update: brief.clone(),
            });
        }
    }
}

fn outcome_of(key: &str, level: StatusLevel, reading: &Reading) -> Outcome {
    match reading.results.get(key) {
        None => Outcome::Failure(
            ForgeFailure::new(
                "unavailable",
                format!("provider returned no result for {key}"),
            ),
            level,
        ),
        Some(Err(failure)) => Outcome::Failure(failure.clone(), level),
        Some(Ok(body)) => match reading.kind {
            StatusLevel::Snapshot => Outcome::Snapshot(body.clone()),
            StatusLevel::Brief => Outcome::Brief(body.clone()),
        },
    }
}

fn parts_of(
    batch: &[(String, u64)],
    watches: &IndexMap<String, Watch>,
    shape: Option<ProviderShape>,
    level: StatusLevel,
) -> Vec<Vec<(String, u64)>> {
    let size = match shape {
        Some(s) if level == StatusLevel::Brief && s.reads_briefs => s.brief_batch_size,
        Some(s) => s.snapshot_batch_size,
        None => None,
    };
    let Some(size) = size else {
        return vec![batch.to_vec()];
    };
    let mut hosted: IndexMap<String, Vec<(String, u64)>> = IndexMap::new();
    for entry in batch {
        let host = watches[&entry.0].reference.repository.host.to_lowercase();
        hosted.entry(host).or_default().push(entry.clone());
    }
    let mut parts = Vec::new();
    for group in hosted.into_values() {
        for chunk in group.chunks(size) {
            parts.push(chunk.to_vec());
        }
    }
    parts
}
