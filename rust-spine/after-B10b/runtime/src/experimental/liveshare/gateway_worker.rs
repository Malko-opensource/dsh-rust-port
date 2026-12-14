//! Port of `src/owner-gateway/worker.ts`: the owner-side gateway worker. One worker multiplexes
//! every share over IPC to the owner host and owns one outbound Relay socket per share.
//!
//! The original is a Node child process driven by `process.on('message')`, `ws` socket events and
//! `setTimeout`/`setInterval`. This port is the same state machine without I/O: the driver feeds it
//! IPC commands ([`GatewayWorker::command`]), socket events (`on_open`, `on_message`, ...) and time
//! ([`GatewayWorker::advance_to`]), and the worker acts through [`GatewayIo`].
//!
//! Timers follow Node's timer lists (`lib/internal/timers.js`), not a fake clock: timers of one
//! duration share a list in insertion order; at a wake-up every due timer runs once, with the
//! clock at the wake-up time; an interval is re-inserted from the time its callback started. So a
//! loop that stalls past several heartbeat periods runs the heartbeat once and schedules the next
//! one a full period after the wake-up, as Node does (vitest's `advanceTimersByTime` instead runs
//! every missed tick). A driver calls `advance_to(now)` before delivering each event, so
//! `Date.now()` reads are current.
//!
//! Strings from IPC and Relay frames are held JSON text (lone UTF-16 units kept, see
//! `liveshare_protocol::js_string`). Log lines carry held text; a driver writes them with
//! `js_string::well_formed`, as Node's console does.

use indexmap::IndexMap;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap};

use super::owner_identity::{
    relay_refusal, RELAY_TRANSIENT_ATTEMPT_LIMIT, RELAY_TRANSIENT_WINDOW_MS,
};
use super::pending_rpc::{PendingRequest, PendingRpc};
use super::registration_url::registration_url;
use super::retry_backoff::{
    retry_backoff_next, retry_backoff_settled, RetryBackoff, INITIAL_RETRY_BACKOFF,
    RETRY_BACKOFF_MAX_MS, RETRY_STABLE_MS,
};
use crate::experimental::liveshare_protocol::js_json::{
    self, deep_clone, js_number, js_str, JsJson,
};
use crate::experimental::liveshare_protocol::{
    parse_relay_frame, parse_tunnel_worker_command, raw_text, send_frame,
    unsupported_frame_refusal, viewer_request_fields, FrameSocket, SOCKET_OPEN,
};
use crate::scalar_ops::number_text;

/// Heartbeat period of each Relay socket.
pub const HEARTBEAT_INTERVAL_MS: u64 = 25_000;
/// Consecutive unanswered heartbeats tolerated before the worker drops its own Relay socket.
pub const GATEWAY_MAX_MISSED_PONGS: u32 = 2;

/// One outbound Relay socket, named by the worker.
pub type ConnId = u64;

/// The socket close event: `(code, reason bytes)`.
pub type CloseEvent = (u16, Vec<u8>);

/// What the worker does to the outside world.
pub trait GatewayIo {
    /// `new WebSocket(url, { headers })`. Events of the new socket arrive later, through the
    /// worker's `on_*` methods.
    fn dial(&mut self, conn: ConnId, url: &url::Url, headers: &[(String, String)]);
    /// `socket.readyState` (`0` connecting, `1` open, `2` closing, `3` closed).
    fn ready_state(&self, conn: ConnId) -> u16;
    fn send(&mut self, conn: ConnId, text: String);
    fn ping(&mut self, conn: ConnId);
    /// `socket.close(code, reason)`. `Some` when the socket emitted its `close` event during the
    /// call (the worker then handles it at once, as a synchronous listener would); `None` when the
    /// event comes later through [`GatewayWorker::on_close`].
    fn close(&mut self, conn: ConnId, code: u16, reason: &str) -> Option<CloseEvent>;
    /// `socket.terminate()`, with the same contract as [`close`](Self::close).
    fn terminate(&mut self, conn: ConnId) -> Option<CloseEvent>;
    /// `process.send(event)`; a worker without an IPC channel drops the event.
    fn notify(&mut self, event: JsJson);
    /// `console.log` (held text).
    fn log(&mut self, line: String);
    /// `console.warn` (held text).
    fn warn(&mut self, line: String);
}

/// What a command or event asks of the process.
#[derive(Clone, Debug, PartialEq)]
pub enum Flow {
    Continue,
    /// `process.exit(code)`.
    Exit(i32),
}

/// A thrown error the original does not catch (it ends the worker process): an unbuildable
/// registration URL, or a frame too deep to stringify. `String(error)`.
pub type Uncaught = String;

/// A timer handle (`Timeout` object identity).
type TimerKey = u64;

struct TimerEntry {
    /// `_idleStart`: the loop time the timer was (re)inserted at.
    start: u64,
    /// `_idleTimeout`: the list it lives in.
    duration: u64,
    timer: Timer,
}

/// One `TimerList`: the timers of one duration, in insertion order.
struct TimerList {
    expiry: u64,
    /// Tie-break of equal expiries (`timerListId`).
    id: u64,
    queue: std::collections::VecDeque<TimerKey>,
}

#[derive(Clone, Copy, Debug)]
enum Timer {
    Deadline(u64),
    Retry(u64),
    Heartbeat(ConnId),
}

struct ShareState {
    registration_token: String,
    /// Latest owner intent or committed Relay snapshot, used by the next handshake (held object).
    spec: JsJson,
    access_version: Option<f64>,
    gateway: Option<ConnId>,
    heartbeat: Option<TimerKey>,
    retry_timer: Option<TimerKey>,
    retry: RetryBackoff,
    transient_attempts: u32,
    deadline: Option<TimerKey>,
    opened_at: Option<f64>,
    stopped: bool,
}

impl ShareState {
    fn share_id(&self) -> String {
        self.spec
            .get("shareId")
            .and_then(js_str)
            .unwrap_or_default()
            .to_owned()
    }
}

/// Per-socket closure state of `connectShare`.
struct Connection {
    state: u64,
    share_id: String,
    registration_token: String,
    awaiting_pong: bool,
    missed_pongs: u32,
    close_reason: String,
    handshake_status: Option<f64>,
}

/// The worker (`runGatewayWorker`).
pub struct GatewayWorker {
    /// Share id → state, in `Map` insertion order.
    shares: IndexMap<String, u64>,
    /// Every state a timer or socket may still name; a removed share's state is gone, which reads
    /// as `stopped`.
    states: HashMap<u64, ShareState>,
    connections: HashMap<ConnId, Connection>,
    pending: PendingRpc<ConnId>,
    timers: HashMap<TimerKey, TimerEntry>,
    lists: BTreeMap<u64, TimerList>,
    next_list_id: u64,
    /// The interval whose callback is running, and whether that callback cleared it.
    running_interval: Option<(TimerKey, bool)>,
    next_id: u64,
    now: f64,
}

/// The `{ type, registrationToken, shareId }` head every share event starts with.
fn share_event(kind: &str, registration_token: &str, share_id: &str) -> Map<String, Value> {
    let mut event = Map::new();
    event.insert("type".into(), kind.into());
    event.insert("registrationToken".into(), registration_token.into());
    event.insert("shareId".into(), share_id.into());
    event
}

struct SocketRef<'a> {
    io: &'a mut dyn GatewayIo,
    conn: ConnId,
}

impl FrameSocket for SocketRef<'_> {
    fn ready_state(&self) -> u16 {
        self.io.ready_state(self.conn)
    }
    fn send(&mut self, data: String) {
        self.io.send(self.conn, data);
    }
}

impl GatewayWorker {
    /// Start the worker at time `now` (ms) and report `ready`.
    pub fn start(io: &mut dyn GatewayIo, now: f64) -> Self {
        let mut ready = Map::new();
        ready.insert("type".into(), "ready".into());
        io.notify(JsJson::from_held(Value::Object(ready)));
        Self {
            shares: IndexMap::new(),
            states: HashMap::new(),
            connections: HashMap::new(),
            pending: PendingRpc::new(),
            timers: HashMap::new(),
            lists: BTreeMap::new(),
            next_list_id: 1,
            running_interval: None,
            next_id: 1,
            now,
        }
    }

    /// The loop time of the next wake-up a timer needs, if any (the earliest list expiry).
    pub fn next_due(&self) -> Option<u64> {
        self.lists.values().map(|l| l.expiry).min()
    }

    /// Number of live shares.
    pub fn share_count(&self) -> usize {
        self.shares.len()
    }

    /// Forget a socket the driver has fully disposed of (after its `close` event). The original
    /// keeps listening to a closed socket; a real one emits nothing after `close`.
    pub fn forget(&mut self, conn: ConnId) {
        self.connections.remove(&conn);
    }

    fn fresh_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn set_timer(&mut self, delay_ms: f64, timer: Timer) -> TimerKey {
        // `setTimeout` coerces a delay outside 1..=TIMEOUT_MAX to 1 ms.
        let duration = if delay_ms.is_finite() && delay_ms >= 1.0 {
            delay_ms.trunc() as u64
        } else {
            1
        };
        let key = self.fresh_id();
        self.insert_timer(key, self.now as u64, duration, timer);
        key
    }

    /// `insert(item, msecs, start)`: append to the duration's list, creating it if needed.
    fn insert_timer(&mut self, key: TimerKey, start: u64, duration: u64, timer: Timer) {
        self.timers.insert(
            key,
            TimerEntry {
                start,
                duration,
                timer,
            },
        );
        if !self.lists.contains_key(&duration) {
            let id = self.next_list_id;
            self.next_list_id += 1;
            self.lists.insert(
                duration,
                TimerList {
                    expiry: start + duration,
                    id,
                    queue: Default::default(),
                },
            );
        }
        self.lists
            .get_mut(&duration)
            .expect("inserted above")
            .queue
            .push_back(key);
    }

    /// `clearTimeout`/`clearInterval` (`unenroll`): an emptied list is deleted.
    fn clear_timer(&mut self, key: Option<TimerKey>) {
        let Some(key) = key else {
            return;
        };
        if let Some((running, cleared)) = &mut self.running_interval {
            if *running == key {
                *cleared = true;
            }
        }
        let Some(entry) = self.timers.remove(&key) else {
            return;
        };
        if let Some(list) = self.lists.get_mut(&entry.duration) {
            list.queue.retain(|k| *k != key);
            if list.queue.is_empty() {
                self.lists.remove(&entry.duration);
            }
        }
    }

    /// The event loop woke at `now` (ms): run every due timer once, as `processTimers(now)` does,
    /// with `Date.now()` reading `now`. In tests this stands for `vi.advanceTimersByTime` steps
    /// that land on or past each timer.
    pub fn advance_to(&mut self, io: &mut dyn GatewayIo, now: u64) -> Result<Flow, Uncaught> {
        self.now = self.now.max(now as f64);
        let now = self.now as u64;
        loop {
            // `timerListQueue.peek()`: the list with the earliest expiry, then the oldest list id.
            let Some(duration) = self
                .lists
                .iter()
                .min_by_key(|(_, l)| (l.expiry, l.id))
                .filter(|(_, l)| l.expiry <= now)
                .map(|(d, _)| *d)
            else {
                break;
            };
            // `listOnTimeout(list, now)`.
            loop {
                let Some(&key) = self.lists.get(&duration).and_then(|l| l.queue.front()) else {
                    self.lists.remove(&duration);
                    break;
                };
                let start = self.timers[&key].start;
                if now - start < duration {
                    let id = self.next_list_id;
                    self.next_list_id += 1;
                    let list = self.lists.get_mut(&duration).expect("peeked");
                    list.expiry = (start + duration).max(now + 1);
                    list.id = id;
                    break;
                }
                let list = self.lists.get_mut(&duration).expect("peeked");
                list.queue.pop_front();
                if list.queue.is_empty() {
                    self.lists.remove(&duration);
                }
                let entry = self.timers.remove(&key).expect("listed");
                match entry.timer {
                    Timer::Deadline(state) => {
                        if let Some(s) = self.states.get_mut(&state) {
                            s.deadline = None;
                        }
                        self.stop_reconnect(io, state, "automatic reconnect deadline reached")?;
                    }
                    Timer::Retry(state) => {
                        if let Some(s) = self.states.get_mut(&state) {
                            s.retry_timer = None;
                        }
                        self.connect_share(io, state)?;
                    }
                    Timer::Heartbeat(conn) => {
                        // The interval is re-inserted after its callback, from the time the
                        // callback started, unless the callback cleared it.
                        self.running_interval = Some((key, false));
                        let outcome = self.heartbeat(io, conn);
                        let cleared = matches!(self.running_interval.take(), Some((_, true)));
                        outcome?;
                        if !cleared {
                            self.insert_timer(key, now, duration, entry.timer);
                        }
                    }
                }
            }
        }
        Ok(Flow::Continue)
    }

    /// One IPC message from the owner host (`process.on('message')`).
    pub fn command(&mut self, io: &mut dyn GatewayIo, value: &JsJson) -> Result<Flow, Uncaught> {
        let Some(command) = parse_tunnel_worker_command(value) else {
            io.warn("[liveshare] worker refused one owner command".into());
            return Ok(Flow::Continue);
        };
        let field = |key: &str| {
            command
                .get(key)
                .and_then(js_str)
                .unwrap_or_default()
                .to_owned()
        };
        match command.get("type").and_then(js_str).unwrap_or_default() {
            "share-rpc-response" => {
                let share_id = field("shareId");
                let registration_token = field("registrationToken");
                let id = command.get("id").and_then(js_number).unwrap_or(0.0) as i64;
                let owner = self
                    .shares
                    .get(&share_id)
                    .and_then(|s| self.states.get(s))
                    .and_then(|s| s.gateway)
                    .and_then(|g| self.connections.get(&g).map(|c| (g, c)));
                match owner {
                    Some((_, c)) if c.registration_token == registration_token => {}
                    _ => return Ok(Flow::Continue),
                }
                let Some(request) = self.pending.take(&field("token"), &share_id, id) else {
                    // The Relay already stopped waiting, this worker restarted, or the answer
                    // states an id that names no single waiting request.
                    io.warn(format!(
                        "[liveshare] worker dropped late read response relayId={}",
                        number_text(id as f64)
                    ));
                    return Ok(Flow::Continue);
                };
                let status = command.get("status").and_then(js_number).unwrap_or(0.0);
                if io.ready_state(request.owner) == SOCKET_OPEN {
                    let empty = JsJson::from_held(Value::Null);
                    let body = command.get("body");
                    let (op, stream_id) = match body {
                        Some(b) => viewer_request_fields(&JsJson::from_held(deep_clone(b))),
                        None => viewer_request_fields(&empty),
                    };
                    io.log(format!(
                        "[liveshare] worker read answered share={} relayId={} op={op} streamId={stream_id} status={} elapsedMs={}",
                        request.share_id,
                        number_text(id as f64),
                        number_text(status),
                        number_text(self.now - request.since),
                    ));
                    let mut frame = Map::new();
                    frame.insert("type".into(), "share-rpc-res".into());
                    frame.insert("id".into(), id.into());
                    frame.insert("status".into(), (status as i64).into());
                    if let Some(body) = body {
                        frame.insert("body".into(), deep_clone(body));
                    }
                    let frame = JsJson::from_held(Value::Object(frame));
                    send_frame(
                        &mut SocketRef {
                            io,
                            conn: request.owner,
                        },
                        &frame,
                    )?;
                } else {
                    // The owner answered, and its gateway is gone: the Relay will time this read out.
                    io.warn(format!(
                        "[liveshare] worker cannot deliver read response share={} relayId={} — gateway is not connected",
                        request.share_id,
                        number_text(id as f64)
                    ));
                }
                Ok(Flow::Continue)
            }
            "add-share" => {
                let token = field("registrationToken");
                let spec =
                    JsJson::from_held(command.get("share").map(deep_clone).unwrap_or(Value::Null));
                self.add_share(io, spec, token)?;
                Ok(Flow::Continue)
            }
            "remove-share" => {
                let share_id = field("shareId");
                io.warn(format!(
                    "[liveshare] worker dropping one share by owner command share={share_id}"
                ));
                self.remove_share(io, &share_id)?;
                Ok(Flow::Continue)
            }
            other => {
                // Every share closes with code 1000 here: a deliberate teardown, not a failure.
                io.warn(format!(
                    "[liveshare] worker shutting down command={other} shares={}",
                    self.shares.len()
                ));
                self.remove_all(io)?;
                Ok(Flow::Exit(0))
            }
        }
    }

    /// The IPC channel closed (`process.on('disconnect')`).
    pub fn disconnect(&mut self, io: &mut dyn GatewayIo) -> Result<Flow, Uncaught> {
        io.warn(format!(
            "[liveshare] worker lost its host connection shares={}",
            self.shares.len()
        ));
        self.remove_all(io)?;
        Ok(Flow::Exit(0))
    }

    fn remove_all(&mut self, io: &mut dyn GatewayIo) -> Result<(), Uncaught> {
        let ids: Vec<String> = self.shares.keys().cloned().collect();
        for id in ids {
            self.remove_share(io, &id)?;
        }
        Ok(())
    }

    fn add_share(
        &mut self,
        io: &mut dyn GatewayIo,
        spec: JsJson,
        registration_token: String,
    ) -> Result<(), Uncaught> {
        let share_id = spec
            .get("shareId")
            .and_then(js_str)
            .unwrap_or_default()
            .to_owned();
        let same = self
            .shares
            .get(&share_id)
            .and_then(|s| self.states.get(s))
            .is_some_and(|s| s.registration_token == registration_token);
        if same {
            return Ok(());
        }
        self.remove_share(io, &share_id)?;
        let id = self.fresh_id();
        self.states.insert(
            id,
            ShareState {
                registration_token,
                spec,
                access_version: None,
                gateway: None,
                heartbeat: None,
                retry_timer: None,
                retry: INITIAL_RETRY_BACKOFF,
                transient_attempts: 0,
                deadline: None,
                opened_at: None,
                stopped: false,
            },
        );
        self.shares.insert(share_id, id);
        self.connect_share(io, id)
    }

    fn remove_share(&mut self, io: &mut dyn GatewayIo, share_id: &str) -> Result<(), Uncaught> {
        let Some(&id) = self.shares.get(share_id) else {
            return Ok(());
        };
        let (retry, deadline, heartbeat, gateway) = {
            let state = self.states.get_mut(&id).expect("a live share has a state");
            state.stopped = true;
            (
                state.retry_timer,
                state.deadline,
                state.heartbeat,
                state.gateway,
            )
        };
        self.clear_timer(retry);
        self.clear_timer(deadline);
        self.clear_timer(heartbeat);
        if let Some(conn) = gateway {
            self.clear_pending_rpc(io, conn);
            if let Some((code, reason)) = io.close(conn, 1000, "share removed") {
                self.on_close(io, conn, code, &reason)?;
            }
        }
        self.shares.shift_remove(share_id);
        self.states.remove(&id);
        Ok(())
    }

    fn stop_reconnect(
        &mut self,
        io: &mut dyn GatewayIo,
        state: u64,
        message: &str,
    ) -> Result<(), Uncaught> {
        let Some(s) = self.states.get(&state) else {
            return Ok(());
        };
        let share_id = s.share_id();
        let token = s.registration_token.clone();
        self.remove_share(io, &share_id)?;
        io.warn(format!(
            "[liveshare] worker stopped share={share_id} {message}"
        ));
        let mut event = share_event("share-error", &token, &share_id);
        event.insert("message".into(), message.into());
        event.insert("reconnectStopped".into(), true.into());
        io.notify(JsJson::from_held(Value::Object(event)));
        Ok(())
    }

    fn connect_share(&mut self, io: &mut dyn GatewayIo, state: u64) -> Result<(), Uncaught> {
        let Some(s) = self.states.get(&state) else {
            return Ok(());
        };
        let url = registration_url(&s.spec.clone().into_plain())?;
        let text = |key: &str| {
            s.spec
                .get(key)
                .and_then(js_str)
                .map(crate::experimental::liveshare_protocol::js_string::well_formed)
        };
        let mut headers = vec![(
            "authorization".to_owned(),
            format!("Bearer {}", text("gatewayToken").unwrap_or_default()),
        )];
        if let Some(credential) = text("ownerCredential").filter(|c| !c.is_empty()) {
            headers.push(("x-liveshare-owner-credential".into(), credential));
        }
        let share_id = s.share_id();
        let registration_token = s.registration_token.clone();
        let conn = self.fresh_id();
        self.connections.insert(
            conn,
            Connection {
                state,
                share_id,
                registration_token,
                awaiting_pong: false,
                missed_pongs: 0,
                close_reason: "unknown".into(),
                handshake_status: None,
            },
        );
        io.dial(conn, &url, &headers);
        let needs_deadline = {
            let s = self.states.get_mut(&state).expect("checked above");
            s.gateway = Some(conn);
            s.deadline.is_none()
        };
        if needs_deadline {
            let key = self.set_timer(RELAY_TRANSIENT_WINDOW_MS as f64, Timer::Deadline(state));
            self.states.get_mut(&state).expect("checked above").deadline = Some(key);
        }
        let key = self.set_timer(HEARTBEAT_INTERVAL_MS as f64, Timer::Heartbeat(conn));
        self.states
            .get_mut(&state)
            .expect("checked above")
            .heartbeat = Some(key);
        Ok(())
    }

    fn heartbeat(&mut self, io: &mut dyn GatewayIo, conn: ConnId) -> Result<(), Uncaught> {
        if io.ready_state(conn) != SOCKET_OPEN {
            return Ok(());
        }
        let Some(c) = self.connections.get_mut(&conn) else {
            return Ok(());
        };
        if c.awaiting_pong {
            c.missed_pongs += 1;
            if c.missed_pongs >= GATEWAY_MAX_MISSED_PONGS {
                c.close_reason = format!("heartbeat-timeout missedPongs={}", c.missed_pongs);
                if let Some((code, reason)) = io.terminate(conn) {
                    self.on_close(io, conn, code, &reason)?;
                }
                return Ok(());
            }
            io.warn(format!(
                "[liveshare] worker heartbeat missed share={} missedPongs={}",
                c.share_id, c.missed_pongs
            ));
            return Ok(());
        }
        c.awaiting_pong = true;
        io.ping(conn);
        Ok(())
    }

    /// Whether `conn` is the live socket of a running share.
    fn is_current(&self, conn: ConnId) -> Option<u64> {
        let state = self.connections.get(&conn)?.state;
        let s = self.states.get(&state)?;
        (!s.stopped && s.gateway == Some(conn)).then_some(state)
    }

    /// The socket answered a ping.
    pub fn on_pong(&mut self, conn: ConnId) {
        if let Some(c) = self.connections.get_mut(&conn) {
            c.awaiting_pong = false;
            c.missed_pongs = 0;
        }
    }

    /// The Relay admitted the share.
    pub fn on_open(&mut self, io: &mut dyn GatewayIo, conn: ConnId) {
        let Some(state) = self.is_current(conn) else {
            return;
        };
        let (deadline, token, share_id) = {
            let s = self.states.get_mut(&state).expect("current");
            // The failures before an admission belong to a sequence that ended.
            s.transient_attempts = 0;
            s.opened_at = Some(self.now);
            (
                s.deadline.take(),
                s.registration_token.clone(),
                s.share_id(),
            )
        };
        self.clear_timer(deadline);
        io.notify(JsJson::from_held(Value::Object(share_event(
            "share-connected",
            &token,
            &share_id,
        ))));
    }

    /// One data frame from the Relay (`message`), as received bytes.
    pub fn on_message(
        &mut self,
        io: &mut dyn GatewayIo,
        conn: ConnId,
        data: &[u8],
    ) -> Result<(), Uncaught> {
        let Some(c) = self.connections.get_mut(&conn) else {
            return Ok(());
        };
        // Any traffic proves the peer is alive.
        c.awaiting_pong = false;
        c.missed_pongs = 0;
        let share_id = c.share_id.clone();
        let text = raw_text(&[data]);
        if let Some(frame) = parse_relay_frame(&text) {
            if let Some(state) = self.is_current(conn) {
                self.handle_gateway_frame(io, state, conn, frame)?;
            }
            return Ok(());
        }
        // A frame this build cannot serve is answered rather than dropped.
        let refusal = unsupported_frame_refusal(&text);
        let detail = match &refusal {
            None => "unanswerable".to_owned(),
            Some(r) => format!(
                "status={} relayId={}",
                number_text(r.get("status").and_then(js_number).unwrap_or(0.0)),
                number_text(r.get("id").and_then(js_number).unwrap_or(0.0))
            ),
        };
        io.warn(format!(
            "[liveshare] worker refused one relay frame share={share_id} frame={detail}"
        ));
        if let Some(refusal) = refusal {
            if self.is_current(conn).is_some() {
                send_frame(&mut SocketRef { io, conn }, &refusal)?;
            }
        }
        Ok(())
    }

    fn handle_gateway_frame(
        &mut self,
        io: &mut dyn GatewayIo,
        state: u64,
        conn: ConnId,
        frame: JsJson,
    ) -> Result<(), Uncaught> {
        let (share_id, token) = {
            let s = &self.states[&state];
            (s.share_id(), s.registration_token.clone())
        };
        let id = frame.get("id").and_then(js_number).unwrap_or(0.0) as i64;
        match frame.get("type").and_then(js_str).unwrap_or_default() {
            "share-access-state" => {
                let version = frame.get("version").and_then(js_number).unwrap_or(0.0);
                let s = self.states.get_mut(&state).expect("current");
                if s.access_version.is_some_and(|v| v >= version) {
                    return Ok(());
                }
                let mut spec = s.spec.clone().into_held();
                if let Some(record) = spec.as_object_mut() {
                    if let Some(old) = record.shift_remove("expiresAt") {
                        js_json::dispose(old);
                    }
                    for key in ["accessMode", "allowedSubjectIds", "sessionMode"] {
                        let value = frame.get(key).map(deep_clone).unwrap_or(Value::Null);
                        if let Some(old) = record.insert(key.into(), value) {
                            js_json::dispose(old);
                        }
                    }
                    // A Relay that states no switch states it off.
                    let allows_fork = frame.get("allowsFork") == Some(&Value::Bool(true));
                    record.insert("allowsFork".into(), allows_fork.into());
                    if let Some(expires) = frame.get("expiresAt") {
                        record.insert("expiresAt".into(), deep_clone(expires));
                    }
                }
                s.spec = JsJson::from_held(spec);
                s.access_version = Some(version);
                let mut event = frame.into_held();
                if let Some(record) = event.as_object_mut() {
                    record.insert("registrationToken".into(), token.into());
                    record.insert("shareId".into(), share_id.into());
                }
                io.notify(JsJson::from_held(event));
            }
            "share-rpc" => {
                if let Some(previous) = self.pending.cancel(&conn, id) {
                    self.notify_cancellation(io, &previous);
                }
                // The id was cancelled above; the original's throw would leave the listener.
                let request = self.pending.add(&share_id, id, conn, self.now)?;
                let body = frame.get("body").map(deep_clone).unwrap_or(Value::Null);
                let body = JsJson::from_held(body);
                let (op, stream_id) = viewer_request_fields(&body);
                io.log(format!(
                    "[liveshare] worker read received share={share_id} relayId={} op={op} streamId={stream_id}",
                    number_text(id as f64)
                ));
                let mut event = Map::new();
                event.insert("type".into(), "share-rpc-request".into());
                let conn_token = self.connections[&conn].registration_token.clone();
                event.insert("registrationToken".into(), conn_token.into());
                event.insert("token".into(), request.token.into());
                event.insert("id".into(), id.into());
                event.insert("shareId".into(), share_id.into());
                event.insert("body".into(), body.into_held());
                // The Relay asserted this identity; the owner host acts on it and never on the body.
                let actor = frame.get("actor").map(deep_clone).unwrap_or(Value::Null);
                event.insert("actor".into(), actor);
                io.notify(JsJson::from_held(Value::Object(event)));
            }
            "share-rpc-cancel" => {
                if let Some(request) = self.pending.cancel(&conn, id) {
                    self.notify_cancellation(io, &request);
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// The socket closed (`close`), with the reason bytes the peer sent.
    pub fn on_close(
        &mut self,
        io: &mut dyn GatewayIo,
        conn: ConnId,
        code: u16,
        socket_reason: &[u8],
    ) -> Result<(), Uncaught> {
        self.clear_pending_rpc(io, conn);
        let Some(c) = self.connections.get(&conn) else {
            return Ok(());
        };
        let (state, close_reason, handshake_status) =
            (c.state, c.close_reason.clone(), c.handshake_status);
        let heartbeat = match self.states.get_mut(&state) {
            Some(s) if s.gateway == Some(conn) => {
                s.gateway = None;
                s.access_version = None;
                s.heartbeat.take()
            }
            _ => return Ok(()),
        };
        self.clear_timer(heartbeat);
        let s = self.states.get_mut(&state).expect("checked above");
        if s.stopped {
            return Ok(());
        }
        io.warn(format!(
            "[liveshare] worker gateway closed share={} code={code} reason={close_reason} socketReason={} retryMs={}",
            s.share_id(),
            String::from_utf8_lossy(socket_reason),
            number_text(s.retry.delay_ms)
        ));
        if let Some(refusal) = relay_refusal(handshake_status) {
            return self.stop_reconnect(io, state, &refusal);
        }
        if handshake_status.is_some() || s.opened_at.is_none() {
            s.transient_attempts += 1;
            if s.transient_attempts >= RELAY_TRANSIENT_ATTEMPT_LIMIT {
                let last_failure = match handshake_status {
                    None => close_reason,
                    Some(status) => {
                        format!("relay answered registration status={}", number_text(status))
                    }
                };
                let message = format!("automatic reconnect attempts exhausted: {last_failure}");
                return self.stop_reconnect(io, state, &message);
            }
        }
        if s.opened_at
            .is_some_and(|at| self.now - at >= RETRY_STABLE_MS)
        {
            s.retry = retry_backoff_settled();
        }
        s.opened_at = None;
        let delay = s.retry.delay_ms;
        s.retry = retry_backoff_next(s.retry, RETRY_BACKOFF_MAX_MS);
        let token = s.registration_token.clone();
        let share_id = s.share_id();
        let key = self.set_timer(delay, Timer::Retry(state));
        self.states
            .get_mut(&state)
            .expect("checked above")
            .retry_timer = Some(key);
        io.notify(JsJson::from_held(Value::Object(share_event(
            "share-closed",
            &token,
            &share_id,
        ))));
        Ok(())
    }

    /// The socket failed (`error`); `message` is `error.message` for an `Error`, else `String(error)`.
    pub fn on_error(
        &mut self,
        io: &mut dyn GatewayIo,
        conn: ConnId,
        message: &str,
    ) -> Result<(), Uncaught> {
        let Some(state) = self.is_current(conn) else {
            return Ok(());
        };
        let c = self.connections.get_mut(&conn).expect("current");
        // A refused handshake arrives as the socket error ws raises in place of the response.
        let detail = match c.handshake_status {
            None => message.to_owned(),
            Some(status) => relay_refusal(Some(status)).unwrap_or_else(|| {
                format!("relay answered registration status={}", number_text(status))
            }),
        };
        c.close_reason = format!("gateway-error {detail}");
        let s = &self.states[&state];
        let mut event = share_event("share-error", &s.registration_token, &s.share_id());
        event.insert("message".into(), detail.into());
        io.notify(JsJson::from_held(Value::Object(event)));
        if let Some((code, reason)) = io.terminate(conn) {
            self.on_close(io, conn, code, &reason)?;
        }
        Ok(())
    }

    /// The Relay answered the upgrade with an HTTP status (`unexpected-response`).
    pub fn on_unexpected_response(
        &mut self,
        io: &mut dyn GatewayIo,
        conn: ConnId,
        status: u16,
    ) -> Result<(), Uncaught> {
        if let Some(c) = self.connections.get_mut(&conn) {
            c.handshake_status = Some(f64::from(status));
        }
        if let Some((code, reason)) = io.terminate(conn) {
            self.on_close(io, conn, code, &reason)?;
        }
        Ok(())
    }

    /// Cancel Host work before forgetting requests on a closed Relay socket.
    fn clear_pending_rpc(&mut self, io: &mut dyn GatewayIo, conn: ConnId) {
        for request in self.pending.clear(&conn) {
            self.notify_cancellation(io, &request);
        }
    }

    fn notify_cancellation(&self, io: &mut dyn GatewayIo, request: &PendingRequest<ConnId>) {
        let token = self
            .connections
            .get(&request.owner)
            .map(|c| c.registration_token.clone())
            .unwrap_or_default();
        let mut event = Map::new();
        event.insert("type".into(), "share-rpc-cancel".into());
        event.insert("registrationToken".into(), token.into());
        event.insert("token".into(), request.token.clone().into());
        event.insert("shareId".into(), request.share_id.clone().into());
        event.insert("id".into(), request.id.into());
        io.notify(JsJson::from_held(Value::Object(event)));
    }
}

#[cfg(test)]
#[path = "gateway_worker_tests.rs"]
mod tests;
