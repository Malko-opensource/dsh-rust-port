//! The live [`TunnelWorker`]: the supervisor driven by real time, with each "child process" a
//! [`run_gateway`] task on the runtime thread instead of `owner-gateway/cli.ts` under Node.
//!
//! Child events map onto the ones the original's `ChildProcess` raises: `spawn` right after the
//! task is started, every [`GatewayOutput::Event`] as a `message`, [`GatewayOutput::Exit`] as
//! `exit(code, null)`, [`GatewayOutput::Crash`] as Node's uncaught-exception exit
//! (`exit(1, null)`, the error written to the log), and `kill(signal)` as the task being dropped
//! and `exit(null, signal)`. The child's log lines (its stdout and stderr in the original) go to
//! `liveshare-worker-XXXXXX/tunnel.log` under the system temporary folder, one folder per start,
//! as the original does.
//!
//! Everything runs inside the host thread's `LocalSet` (thread policy). The log is written with
//! blocking `std::fs` appends: a few short lines per share event.

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Write;
use std::rc::Rc;

use tokio::sync::{mpsc, oneshot};

use super::gateway_driver::{run_gateway, Clock, GatewayInput, GatewayOutput};
use super::tunnel_worker::{ChildId, StopProgress, TunnelChildIo, TunnelWorker};
use crate::experimental::liveshare_protocol::js_string::well_formed;
use crate::experimental::liveshare_protocol::JsJson;

/// What the host asks of its supervisor.
pub enum TunnelHostInput {
    /// `worker.send(command)`.
    Send(JsJson),
    /// `worker.start()`.
    Start,
    /// `worker.stop()`; answered once the worker has exited.
    Stop(oneshot::Sender<()>),
}

enum ChildEvent {
    Spawned,
    Output(GatewayOutput),
    /// `kill(signal)`: the task was dropped.
    Killed(String),
}

struct Child {
    input: mpsc::UnboundedSender<GatewayInput>,
    task: tokio::task::JoinHandle<()>,
    /// `exitCode`/`signalCode` set.
    exited: bool,
    log: Option<std::fs::File>,
}

struct LiveChildren {
    children: HashMap<ChildId, Child>,
    events: mpsc::UnboundedSender<(ChildId, ChildEvent)>,
    client: reqwest::Client,
    clock: Clock,
    listener: Rc<RefCell<dyn FnMut(JsJson)>>,
    warn: Rc<RefCell<dyn FnMut(String)>>,
    /// `crypto.randomUUID`.
    token: Box<dyn FnMut() -> String>,
}

fn open_log() -> Option<std::fs::File> {
    let dir = tempfile::Builder::new()
        .prefix("liveshare-worker-")
        .tempdir()
        .ok()?
        .keep();
    let mut options = std::fs::OpenOptions::new();
    options.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(dir.join("tunnel.log")).ok()
}

impl TunnelChildIo for LiveChildren {
    fn spawn(&mut self, child: ChildId) {
        let (input, receiver) = mpsc::unbounded_channel();
        let events = self.events.clone();
        let output: Rc<RefCell<dyn FnMut(GatewayOutput)>> = Rc::new(RefCell::new(move |o| {
            let _ = events.send((child, ChildEvent::Output(o)));
        }));
        let (client, clock) = (self.client.clone(), self.clock);
        let task = tokio::task::spawn_local(async move {
            let _ = run_gateway(receiver, output, client, clock).await;
        });
        let _ = self.events.send((child, ChildEvent::Spawned));
        self.children.insert(
            child,
            Child {
                input,
                task,
                exited: false,
                log: open_log(),
            },
        );
    }
    fn send(&mut self, child: ChildId, command: JsJson) {
        if let Some(c) = self.children.get(&child) {
            let _ = c.input.send(GatewayInput::Command(command));
        }
    }
    fn connected(&self, child: ChildId) -> bool {
        self.children
            .get(&child)
            .is_some_and(|c| !c.exited && !c.input.is_closed())
    }
    fn exited(&self, child: ChildId) -> bool {
        self.children.get(&child).is_none_or(|c| c.exited)
    }
    fn kill(&mut self, child: ChildId, signal: &str) {
        let Some(c) = self.children.get_mut(&child) else {
            return;
        };
        if c.exited {
            return;
        }
        c.task.abort();
        c.exited = true;
        let _ = self
            .events
            .send((child, ChildEvent::Killed(signal.to_owned())));
    }
    fn emit(&mut self, event: JsJson) {
        (self.listener.borrow_mut())(event);
    }
    fn warn(&mut self, line: String) {
        (self.warn.borrow_mut())(line);
    }
    fn new_token(&mut self) -> String {
        (self.token)()
    }
}

/// Run the supervisor until the host stops it (and the worker exits) or drops its sender. Every
/// event goes to `listener`; the supervisor's own warnings to `warn`.
pub async fn run_tunnel_worker(
    mut input: mpsc::UnboundedReceiver<TunnelHostInput>,
    listener: Rc<RefCell<dyn FnMut(JsJson)>>,
    warn: Rc<RefCell<dyn FnMut(String)>>,
    client: reqwest::Client,
    clock: Clock,
) {
    let (events_tx, mut events) = mpsc::unbounded_channel();
    let mut io = LiveChildren {
        children: HashMap::new(),
        events: events_tx,
        client,
        clock,
        listener,
        warn,
        token: Box::new(|| uuid::Uuid::new_v4().to_string()),
    };
    let mut worker = TunnelWorker::new(clock.now() as f64);
    let mut stopping: Vec<oneshot::Sender<()>> = Vec::new();
    let mut host_gone = false;
    loop {
        let due = worker.next_due();
        let wake = async move {
            match due {
                Some(at) => {
                    let wait = at.saturating_sub(clock.now());
                    tokio::time::sleep(std::time::Duration::from_millis(wait)).await
                }
                None => std::future::pending().await,
            }
        };
        let settled = tokio::select! {
            request = input.recv(), if !host_gone => {
                worker.advance_to(&mut io, clock.now());
                match request {
                    Some(TunnelHostInput::Send(command)) => {
                        worker.send(&mut io, &command);
                        StopProgress::Pending
                    }
                    Some(TunnelHostInput::Start) => {
                        worker.start(&mut io);
                        StopProgress::Pending
                    }
                    Some(TunnelHostInput::Stop(done)) => {
                        stopping.push(done);
                        worker.stop(&mut io)
                    }
                    None => {
                        host_gone = true;
                        worker.stop(&mut io)
                    }
                }
            }
            Some((child, event)) = events.recv() => {
                worker.advance_to(&mut io, clock.now());
                deliver(&mut worker, &mut io, child, event)
            }
            _ = wake => {
                worker.advance_to(&mut io, clock.now());
                StopProgress::Pending
            }
        };
        if settled == StopProgress::Stopped && (host_gone || !stopping.is_empty()) {
            for done in stopping.drain(..) {
                let _ = done.send(());
            }
            return;
        }
    }
}

fn deliver(
    worker: &mut TunnelWorker,
    io: &mut LiveChildren,
    child: ChildId,
    event: ChildEvent,
) -> StopProgress {
    let log_line = |io: &mut LiveChildren, line: &str| {
        if let Some(log) = io.children.get_mut(&child).and_then(|c| c.log.as_mut()) {
            let _ = writeln!(log, "{}", well_formed(line));
        }
    };
    match event {
        ChildEvent::Spawned => {
            worker.on_spawn(child);
            StopProgress::Pending
        }
        ChildEvent::Output(GatewayOutput::Event(event)) => {
            worker.on_message(io, child, &event);
            StopProgress::Pending
        }
        ChildEvent::Output(GatewayOutput::Log(line) | GatewayOutput::Warn(line)) => {
            log_line(io, &line);
            StopProgress::Pending
        }
        ChildEvent::Output(GatewayOutput::Exit(code)) => {
            if let Some(c) = io.children.get_mut(&child) {
                c.exited = true;
            }
            let progress = worker.on_exit_event(io, child, Some(code), None);
            io.children.remove(&child);
            progress
        }
        ChildEvent::Output(GatewayOutput::Crash(error)) => {
            // Node prints the uncaught error and exits with code 1.
            log_line(io, &error);
            if let Some(c) = io.children.get_mut(&child) {
                c.exited = true;
            }
            let progress = worker.on_exit_event(io, child, Some(1), None);
            io.children.remove(&child);
            progress
        }
        ChildEvent::Killed(signal) => {
            let progress = worker.on_exit_event(io, child, None, Some(&signal));
            io.children.remove(&child);
            progress
        }
    }
}

#[cfg(test)]
#[path = "tunnel_child_tests.rs"]
mod tests;
