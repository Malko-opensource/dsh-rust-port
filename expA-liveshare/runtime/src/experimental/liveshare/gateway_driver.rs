//! The live gateway worker: [`GatewayWorker`] driven by real time and real Relay sockets
//! ([`RelaySocket`]), standing in for the original's `owner-gateway/cli.ts` child process.
//!
//! Everything runs on the runtime thread (thread policy): [`run_gateway`] is a future for a
//! `LocalSet`, the sockets are local tasks, and the host talks to it through two channels. Before
//! each command, socket event or timer wake-up the worker's clock is moved to the current time
//! (`advance_to(now)`), which also runs every timer due by then, as Node's loop would before it
//! delivers the event. The wake-up for timers comes from `next_due()`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use tokio::sync::mpsc;

use super::gateway_worker::{CloseEvent, ConnId, Flow, GatewayIo, GatewayWorker, Uncaught};
use super::relay_socket::{RelaySocket, SocketEvent, CLOSED, CONNECTING, OPEN};
use crate::experimental::liveshare_protocol::JsJson;

/// What the host sends the worker (`child.send(command)`, or the IPC channel closing).
pub enum GatewayInput {
    Command(JsJson),
    /// `process.on('disconnect')`.
    Disconnect,
}

/// What the worker sends the host.
#[derive(Debug)]
pub enum GatewayOutput {
    /// `process.send(event)`.
    Event(JsJson),
    /// `console.log` (held text).
    Log(String),
    /// `console.warn` (held text).
    Warn(String),
    /// `process.exit(code)`.
    Exit(i32),
    /// An exception the original does not catch: the worker process would crash.
    Crash(Uncaught),
}

/// Milliseconds on `Date.now()`'s scale from a monotonic clock. Known difference: the worker
/// uses this one clock for its timers (Node's loop time) and for its `Date.now()` reads
/// (`openedAt`, the 30 s stability check, `elapsedMs`), so a wall-clock step does not move those
/// reads as it would in Node.
#[derive(Clone, Copy)]
pub struct Clock {
    start_ms: u64,
    start: tokio::time::Instant,
}

impl Clock {
    pub fn system() -> Self {
        let start_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64);
        Self {
            start_ms,
            start: tokio::time::Instant::now(),
        }
    }
    /// A clock that reads `start_ms` now (tests pin `Date.now()` with it).
    pub fn at(start_ms: u64) -> Self {
        Self {
            start_ms,
            start: tokio::time::Instant::now(),
        }
    }
    pub fn now(&self) -> u64 {
        self.start_ms + self.start.elapsed().as_millis() as u64
    }
    fn instant(&self, ms: u64) -> tokio::time::Instant {
        self.start + std::time::Duration::from_millis(ms.saturating_sub(self.start_ms))
    }
}

struct LiveIo {
    client: reqwest::Client,
    clock: Clock,
    sockets: HashMap<ConnId, RelaySocket>,
    /// Socket events with the time each one happened.
    events: mpsc::UnboundedSender<(ConnId, SocketEvent, u64)>,
    /// Sockets whose `open` the worker has handled: `ws` makes `readyState` OPEN and emits
    /// `open` in the same tick, so the worker never sees OPEN before its `open`.
    opened: std::collections::HashSet<ConnId>,
    output: Rc<RefCell<dyn FnMut(GatewayOutput)>>,
}

impl GatewayIo for LiveIo {
    fn dial(&mut self, conn: ConnId, url: &url::Url, headers: &[(String, String)]) {
        let events = self.events.clone();
        let clock = self.clock;
        let sink = Box::new(move |event| {
            let _ = events.send((conn, event, clock.now()));
        });
        let socket = RelaySocket::connect(&self.client, url, headers, sink);
        self.sockets.insert(conn, socket);
    }
    fn ready_state(&self, conn: ConnId) -> u16 {
        match self.sockets.get(&conn).map(RelaySocket::ready_state) {
            None => CLOSED,
            Some(OPEN) if !self.opened.contains(&conn) => CONNECTING,
            Some(state) => state,
        }
    }
    fn send(&mut self, conn: ConnId, text: String) {
        if let Some(socket) = self.sockets.get(&conn) {
            // Frames are held JSON text; the wire carries UTF-8, as `ws` encodes a JS string.
            let wire = crate::experimental::liveshare_protocol::js_string::well_formed(&text);
            let _ = socket.send(wire);
        }
    }
    fn ping(&mut self, conn: ConnId) {
        if let Some(socket) = self.sockets.get(&conn) {
            let _ = socket.ping(Vec::new());
        }
    }
    fn close(&mut self, conn: ConnId, code: u16, reason: &str) -> Option<CloseEvent> {
        if let Some(socket) = self.sockets.get(&conn) {
            let _ = socket.close(Some(code), reason);
        }
        None
    }
    fn terminate(&mut self, conn: ConnId) -> Option<CloseEvent> {
        if let Some(socket) = self.sockets.get(&conn) {
            socket.terminate();
        }
        None
    }
    fn notify(&mut self, event: JsJson) {
        (self.output.borrow_mut())(GatewayOutput::Event(event));
    }
    fn log(&mut self, line: String) {
        (self.output.borrow_mut())(GatewayOutput::Log(line));
    }
    fn warn(&mut self, line: String) {
        (self.output.borrow_mut())(GatewayOutput::Warn(line));
    }
}

/// Run one gateway worker until it exits or crashes. Must run inside a `LocalSet` on the runtime
/// thread. Returns the exit code, or the uncaught error.
pub async fn run_gateway(
    mut input: mpsc::UnboundedReceiver<GatewayInput>,
    output: Rc<RefCell<dyn FnMut(GatewayOutput)>>,
    client: reqwest::Client,
    clock: Clock,
) -> Result<i32, Uncaught> {
    let (events_tx, mut events) = mpsc::unbounded_channel();
    let mut io = LiveIo {
        client,
        clock,
        sockets: HashMap::new(),
        events: events_tx,
        opened: std::collections::HashSet::new(),
        output: output.clone(),
    };
    let mut worker = GatewayWorker::start(&mut io, clock.now() as f64);
    let flow = loop {
        let due = worker.next_due();
        let wake = async move {
            match due {
                Some(at) => tokio::time::sleep_until(clock.instant(at)).await,
                None => std::future::pending().await,
            }
        };
        let step = tokio::select! {
            command = input.recv() => {
                let advanced = worker.advance_to(&mut io, clock.now());
                match (advanced, command) {
                    (Err(e), _) => Err(e),
                    (Ok(Flow::Exit(code)), _) => Ok(Flow::Exit(code)),
                    (Ok(_), Some(GatewayInput::Command(value))) => worker.command(&mut io, &value),
                    (Ok(_), Some(GatewayInput::Disconnect) | None) => worker.disconnect(&mut io),
                }
            }
            Some((conn, event, at)) = events.recv() => {
                // Node handles the event in the poll phase it arrived in: only the timers due
                // by then run first; later ones wait for the next turn of this loop.
                match worker.advance_to(&mut io, at) {
                    Ok(Flow::Continue) => deliver(&mut worker, &mut io, conn, event),
                    other => other,
                }
            }
            _ = wake => worker.advance_to(&mut io, clock.now()),
        };
        match step {
            Ok(Flow::Continue) => {}
            Ok(Flow::Exit(code)) => break Ok(code),
            Err(e) => break Err(e),
        }
    };
    let message = match &flow {
        Ok(code) => GatewayOutput::Exit(*code),
        Err(e) => GatewayOutput::Crash(e.clone()),
    };
    (output.borrow_mut())(message);
    // The process would end here: every socket goes with it.
    for socket in io.sockets.values() {
        socket.terminate();
    }
    flow
}

fn deliver(
    worker: &mut GatewayWorker,
    io: &mut LiveIo,
    conn: ConnId,
    event: SocketEvent,
) -> Result<Flow, Uncaught> {
    match event {
        SocketEvent::Open => {
            io.opened.insert(conn);
            worker.on_open(io, conn)
        }
        SocketEvent::Message { data, .. } => worker.on_message(io, conn, &data)?,
        SocketEvent::Pong(_) => worker.on_pong(conn),
        SocketEvent::Error(message) => worker.on_error(io, conn, &message)?,
        SocketEvent::UnexpectedResponse(status) => {
            worker.on_unexpected_response(io, conn, status)?
        }
        SocketEvent::Close(code, reason) => {
            worker.on_close(io, conn, code, &reason)?;
            // A closed `ws` socket emits nothing more.
            worker.forget(conn);
            io.sockets.remove(&conn);
            io.opened.remove(&conn);
        }
    }
    Ok(Flow::Continue)
}

#[cfg(test)]
#[path = "gateway_driver_tests.rs"]
mod tests;
