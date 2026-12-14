//! Port of `src/host/tunnel-worker.ts`: the owner host's supervisor of its gateway worker. It
//! starts the worker lazily, queues commands until the worker is ready, keeps the registrations
//! it published (with a fresh token each), correlates viewer requests and answers, restarts a
//! worker that exited (backoff capped at 10 s) and replays the registrations into the new one, and
//! stops it (shutdown, then SIGTERM after 1 s and SIGKILL after 2 s).
//!
//! Like [`super::gateway_worker`], this is the state machine without I/O: a driver reports the
//! child's `spawn`, `message`, `error` and `exit` and the time (`advance_to`); the supervisor acts
//! through [`TunnelChildIo`]. In the Rust runtime the "child" is a [`super::gateway_driver`] task;
//! [`super::tunnel_child`] is that adapter. Timers are one-shot `setTimeout`s; at a wake-up each due
//! timer runs once, with the clock at the wake-up time.
//!
//! Not ported: the child's environment (`workerTransportEnv`, `workerNodeModeEnv`) and its
//! executable; an in-process worker has the host's own environment.

use indexmap::IndexMap;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

use super::retry_backoff::{
    retry_backoff_next, retry_backoff_settled, RetryBackoff, INITIAL_RETRY_BACKOFF,
    RESTART_BACKOFF_MAX_MS, RETRY_STABLE_MS,
};
use crate::experimental::liveshare_protocol::js_json::{
    self, deep_clone, js_number, js_str, JsJson,
};
use crate::experimental::liveshare_protocol::parse_tunnel_worker_event;
use crate::scalar_ops::number_text;

/// One worker process (or task), named by the supervisor.
pub type ChildId = u64;

/// Delay before `stop()` sends SIGTERM to a worker that has not exited.
pub const STOP_TERM_MS: u64 = 1_000;
/// Delay before `stop()` sends SIGKILL.
pub const STOP_KILL_MS: u64 = 2_000;

/// What the supervisor does to the outside world.
pub trait TunnelChildIo {
    /// `spawn(...)`: start a worker. Its `spawn`, `message`, `error` and `exit` arrive later.
    fn spawn(&mut self, child: ChildId);
    /// `child.send(command)`.
    fn send(&mut self, child: ChildId, command: JsJson);
    /// `child.connected`.
    fn connected(&self, child: ChildId) -> bool;
    /// `child.exitCode !== null || child.signalCode !== null`.
    fn exited(&self, child: ChildId) -> bool;
    /// `child.kill(signal)`.
    fn kill(&mut self, child: ChildId, signal: &str);
    /// Deliver one event to the listeners (`onEvent`).
    fn emit(&mut self, event: JsJson);
    /// `console.warn` (held text).
    fn warn(&mut self, line: String);
    /// `randomUUID()` for a registration token.
    fn new_token(&mut self) -> String;
}

struct Registration {
    spec: JsJson,
    token: String,
    version: Option<f64>,
    connected: bool,
}

struct Request {
    registration_token: String,
    id: f64,
    share_id: String,
}

#[derive(Clone, Copy, Debug)]
enum Timer {
    Restart,
    Term(ChildId),
    Kill(ChildId),
}

/// A `stop()` in progress.
struct Stopping {
    child: ChildId,
    term: (u64, u64),
    kill: (u64, u64),
}

/// The supervisor (`TunnelWorker`).
pub struct TunnelWorker {
    queue: Vec<JsJson>,
    /// Viewer requests by token, in `Map` order.
    requests: IndexMap<String, Request>,
    /// Registrations by share id, in `Map` order.
    registrations: IndexMap<String, Registration>,
    child: Option<ChildId>,
    ready: bool,
    stopping: bool,
    alive_since: Option<f64>,
    backoff: RetryBackoff,
    restart_timer: Option<(u64, u64)>,
    stop: Option<Stopping>,
    timers: BTreeMap<(u64, u64), Timer>,
    next_id: u64,
    now: f64,
}

/// Whether `stop()` has settled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopProgress {
    Pending,
    Stopped,
}

fn object(pairs: Vec<(&str, Value)>) -> JsJson {
    let mut map = Map::new();
    for (key, value) in pairs {
        map.insert(key.into(), value);
    }
    JsJson::from_held(Value::Object(map))
}

impl TunnelWorker {
    pub fn new(now: f64) -> Self {
        Self {
            queue: Vec::new(),
            requests: IndexMap::new(),
            registrations: IndexMap::new(),
            child: None,
            ready: false,
            stopping: false,
            alive_since: None,
            backoff: INITIAL_RETRY_BACKOFF,
            restart_timer: None,
            stop: None,
            timers: BTreeMap::new(),
            next_id: 1,
            now,
        }
    }

    /// The time the next timer is due.
    pub fn next_due(&self) -> Option<u64> {
        self.timers.keys().next().map(|k| k.0)
    }

    /// The worker currently supervised.
    pub fn child(&self) -> Option<ChildId> {
        self.child
    }

    fn fresh_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn set_timer(&mut self, delay_ms: f64, timer: Timer) -> (u64, u64) {
        let delay = if delay_ms.is_finite() && delay_ms >= 1.0 {
            delay_ms.trunc() as u64
        } else {
            1
        };
        let key = (self.now as u64 + delay, self.fresh_id());
        self.timers.insert(key, timer);
        key
    }

    /// The loop woke at `now`: run every due timer once, with the clock at `now`.
    pub fn advance_to(&mut self, io: &mut dyn TunnelChildIo, now: u64) {
        self.now = self.now.max(now as f64);
        let now = self.now as u64;
        let due: Vec<((u64, u64), Timer)> = self
            .timers
            .range(..=(now, u64::MAX))
            .map(|(k, t)| (*k, *t))
            .collect();
        for (key, timer) in due {
            if self.timers.remove(&key).is_none() {
                continue;
            }
            match timer {
                Timer::Restart => {
                    self.restart_timer = None;
                    if self.stopping || self.child.is_some() {
                        continue;
                    }
                    self.replay_registrations();
                    self.start(io);
                }
                Timer::Term(child) => io.kill(child, "SIGTERM"),
                Timer::Kill(child) => io.kill(child, "SIGKILL"),
            }
        }
    }

    /// `start()`.
    pub fn start(&mut self, io: &mut dyn TunnelChildIo) {
        if self.stopping || self.child.is_some() {
            return;
        }
        if let Some(key) = self.restart_timer.take() {
            self.timers.remove(&key);
        }
        let child = self.fresh_id();
        self.child = Some(child);
        io.spawn(child);
    }

    /// `send(command)`: one host command (a `TunnelWorkerInput`, without a registration token).
    pub fn send(&mut self, io: &mut dyn TunnelChildIo, command: &JsJson) {
        if self.stopping {
            return;
        }
        let text = |value: &JsJson, key: &str| {
            value
                .get(key)
                .and_then(js_str)
                .unwrap_or_default()
                .to_owned()
        };
        let kind = text(command, "type");
        if kind == "share-rpc-response" {
            let token = text(command, "token");
            let Some(request) = self.requests.get(&token) else {
                return;
            };
            let id = command.get("id").and_then(js_number);
            let held = self
                .registrations
                .get(&request.share_id)
                .map(|r| r.token.as_str());
            if id != Some(request.id)
                || request.share_id != text(command, "shareId")
                || held != Some(request.registration_token.as_str())
            {
                return;
            }
            let request = self.requests.shift_remove(&token).expect("found above");
            if let Some(child) = self.child.filter(|c| self.ready && io.connected(*c)) {
                let mut ipc = command.clone().into_held();
                if let Some(record) = ipc.as_object_mut() {
                    record.insert(
                        "registrationToken".into(),
                        request.registration_token.into(),
                    );
                }
                io.send(child, JsJson::from_held(ipc));
            }
            return;
        }
        let ipc = if kind == "add-share" {
            let share = command.get("share").map(deep_clone).unwrap_or(Value::Null);
            let share_id = share
                .get("shareId")
                .and_then(js_str)
                .unwrap_or_default()
                .to_owned();
            self.cancel_requests(io, Some(&share_id));
            let token = io.new_token();
            let mut ipc = command.clone().into_held();
            if let Some(record) = ipc.as_object_mut() {
                record.insert("registrationToken".into(), token.clone().into());
            }
            let registration = Registration {
                spec: JsJson::from_held(share),
                token,
                version: None,
                connected: false,
            };
            if let Some(slot) = self.registrations.get_mut(&share_id) {
                *slot = registration;
            } else {
                self.registrations.insert(share_id, registration);
            }
            JsJson::from_held(ipc)
        } else {
            command.clone()
        };
        if kind == "remove-share" {
            let share_id = text(command, "shareId");
            self.cancel_requests(io, Some(&share_id));
            self.registrations.shift_remove(&share_id);
        }
        match self.child {
            Some(child) if !io.exited(child) => {
                if self.ready && io.connected(child) {
                    io.send(child, ipc);
                } else {
                    self.queue.push(ipc);
                }
            }
            _ => {
                self.queue.push(ipc);
                if self.restart_timer.is_none() {
                    self.start(io);
                }
            }
        }
    }

    /// `stop()`: `Stopped` at once when no worker runs; otherwise `Pending` until its exit.
    pub fn stop(&mut self, io: &mut dyn TunnelChildIo) -> StopProgress {
        self.stopping = true;
        self.cancel_requests(io, None);
        self.registrations.clear();
        self.queue.clear();
        if let Some(key) = self.restart_timer.take() {
            self.timers.remove(&key);
        }
        let Some(child) = self.child else {
            return StopProgress::Stopped;
        };
        if io.connected(child) {
            io.send(child, object(vec![("type", "shutdown".into())]));
        }
        let term = self.set_timer(STOP_TERM_MS as f64, Timer::Term(child));
        let kill = self.set_timer(STOP_KILL_MS as f64, Timer::Kill(child));
        self.stop = Some(Stopping { child, term, kill });
        StopProgress::Pending
    }

    /// The child started (`spawn`).
    pub fn on_spawn(&mut self, child: ChildId) {
        if self.child == Some(child) {
            self.alive_since = Some(self.now);
        }
    }

    /// The child failed (`error`).
    pub fn on_error(&mut self, io: &mut dyn TunnelChildIo, child: ChildId, message: &str) {
        if self.child == Some(child) {
            self.on_exit(io, message);
        }
    }

    /// The child exited (`exit`); `code` and `signal` as Node reports them (`None` for `null`).
    /// `Stopped` when this exit settles a `stop()`.
    pub fn on_exit_event(
        &mut self,
        io: &mut dyn TunnelChildIo,
        child: ChildId,
        code: Option<i32>,
        signal: Option<&str>,
    ) -> StopProgress {
        if self.child == Some(child) {
            let code = code.map_or("null".to_owned(), |c| c.to_string());
            let signal = signal.unwrap_or("null");
            self.on_exit(
                io,
                &format!("tunnel worker exited code={code} signal={signal}"),
            );
        }
        match &self.stop {
            Some(stop) if stop.child == child => {
                let (term, kill) = (stop.term, stop.kill);
                self.timers.remove(&term);
                self.timers.remove(&kill);
                self.stop = None;
                self.child = None;
                self.ready = false;
                self.alive_since = None;
                self.queue.clear();
                StopProgress::Stopped
            }
            _ => StopProgress::Pending,
        }
    }

    /// One IPC message from the child.
    pub fn on_message(&mut self, io: &mut dyn TunnelChildIo, child: ChildId, value: &JsJson) {
        if self.child != Some(child) || self.stopping {
            return;
        }
        let Some(event) = parse_tunnel_worker_event(value) else {
            let named = match value.as_held() {
                Value::Object(record) => record.get("type").and_then(js_str),
                _ => None,
            };
            io.warn(format!(
                "[liveshare] host dropped one worker event type={}",
                named.unwrap_or("unnamed")
            ));
            return;
        };
        let field = |key: &str| {
            event
                .get(key)
                .and_then(js_str)
                .unwrap_or_default()
                .to_owned()
        };
        let kind = field("type");
        let share_id = field("shareId");
        if kind != "ready"
            && self.registrations.get(&share_id).map(|r| r.token.as_str())
                != Some(field("registrationToken").as_str())
        {
            return;
        }
        match kind.as_str() {
            "share-access-state" => {
                let version = event.get("version").and_then(js_number).unwrap_or(0.0);
                let Some(registration) = self.registrations.get_mut(&share_id) else {
                    return;
                };
                if !registration.connected || registration.version.is_some_and(|v| v >= version) {
                    return;
                }
                let mut spec = registration.spec.clone().into_held();
                if let Some(record) = spec.as_object_mut() {
                    if let Some(old) = record.shift_remove("expiresAt") {
                        js_json::dispose(old);
                    }
                    for key in ["accessMode", "allowedSubjectIds", "sessionMode"] {
                        let value = event.get(key).map(deep_clone).unwrap_or(Value::Null);
                        if let Some(old) = record.insert(key.into(), value) {
                            js_json::dispose(old);
                        }
                    }
                    let allows_fork = event.get("allowsFork") == Some(&Value::Bool(true));
                    record.insert("allowsFork".into(), allows_fork.into());
                    if let Some(expires) = event.get("expiresAt") {
                        record.insert("expiresAt".into(), deep_clone(expires));
                    }
                }
                registration.spec = JsJson::from_held(spec);
                registration.version = Some(version);
            }
            "share-rpc-request" => {
                let request = Request {
                    registration_token: field("registrationToken"),
                    id: event.get("id").and_then(js_number).unwrap_or(0.0),
                    share_id: share_id.clone(),
                };
                let token = field("token");
                if let Some(slot) = self.requests.get_mut(&token) {
                    *slot = request;
                } else {
                    self.requests.insert(token, request);
                }
            }
            "share-rpc-cancel" => {
                let token = field("token");
                let id = event.get("id").and_then(js_number);
                let matches = self.requests.get(&token).is_some_and(|r| {
                    r.share_id == share_id
                        && Some(r.id) == id
                        && r.registration_token == field("registrationToken")
                });
                if !matches {
                    return;
                }
                self.requests.shift_remove(&token);
            }
            _ => {}
        }
        match kind.as_str() {
            "share-connected" => {
                if let Some(registration) = self.registrations.get_mut(&share_id) {
                    registration.connected = true;
                    registration.version = None;
                }
            }
            "share-error" | "share-closed" => {
                if let Some(registration) = self.registrations.get_mut(&share_id) {
                    registration.connected = false;
                    registration.version = None;
                }
            }
            _ => {}
        }
        self.emit(io, event);
    }

    fn on_exit(&mut self, io: &mut dyn TunnelChildIo, message: &str) {
        if self.child.is_none() {
            return;
        }
        self.child = None;
        self.ready = false;
        if self
            .alive_since
            .is_some_and(|since| self.now - since >= RETRY_STABLE_MS)
        {
            self.backoff = retry_backoff_settled();
        }
        self.alive_since = None;
        for registration in self.registrations.values_mut() {
            registration.connected = false;
            registration.version = None;
        }
        self.cancel_requests(io, None);
        if self.stopping {
            return;
        }
        self.queue.clear();
        let errors: Vec<JsJson> = self
            .registrations
            .iter()
            .map(|(share_id, r)| {
                object(vec![
                    ("type", "share-error".into()),
                    ("registrationToken", r.token.clone().into()),
                    ("shareId", share_id.clone().into()),
                    ("message", message.into()),
                ])
            })
            .collect();
        for error in errors {
            self.emit(io, error);
        }
        if !self.registrations.is_empty() {
            self.schedule_restart(io);
        }
    }

    fn schedule_restart(&mut self, io: &mut dyn TunnelChildIo) {
        if self.stopping || self.child.is_some() || self.restart_timer.is_some() {
            return;
        }
        let delay = self.backoff.delay_ms;
        self.backoff = retry_backoff_next(self.backoff, RESTART_BACKOFF_MAX_MS);
        io.warn(format!(
            "[liveshare] restarting tunnel worker delayMs={} attempt={} shares={}",
            number_text(delay),
            number_text(self.backoff.attempt),
            self.registrations.len()
        ));
        let key = self.set_timer(delay, Timer::Restart);
        self.restart_timer = Some(key);
    }

    fn replay_registrations(&mut self) {
        self.queue
            .retain(|c| c.get("type").and_then(js_str) != Some("add-share"));
        for registration in self.registrations.values() {
            self.queue.push(object(vec![
                ("type", "add-share".into()),
                ("registrationToken", registration.token.clone().into()),
                ("share", registration.spec.clone().into_held()),
            ]));
        }
    }

    fn cancel_requests(&mut self, io: &mut dyn TunnelChildIo, share_id: Option<&str>) {
        let tokens: Vec<String> = self
            .requests
            .iter()
            .filter(|(_, r)| share_id.is_none_or(|s| r.share_id == s))
            .map(|(t, _)| t.clone())
            .collect();
        let removed: Vec<(String, Request)> = tokens
            .into_iter()
            .filter_map(|t| self.requests.shift_remove(&t).map(|r| (t, r)))
            .collect();
        for (token, request) in removed {
            let event = object(vec![
                ("type", "share-rpc-cancel".into()),
                ("registrationToken", request.registration_token.into()),
                ("token", token.into()),
                ("id", js_json::number_value(request.id)),
                ("shareId", request.share_id.into()),
            ]);
            self.emit(io, event);
        }
    }

    fn emit(&mut self, io: &mut dyn TunnelChildIo, event: JsJson) {
        if event.get("type").and_then(js_str) == Some("ready") {
            self.ready = true;
            for command in std::mem::take(&mut self.queue) {
                match self.child {
                    Some(child) if io.connected(child) => io.send(child, command),
                    _ => {}
                }
            }
        }
        io.emit(event);
    }
}

#[cfg(test)]
#[path = "tunnel_worker_tests.rs"]
mod tests;
