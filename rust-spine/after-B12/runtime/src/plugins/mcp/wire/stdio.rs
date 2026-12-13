//! `StdioClientTransport` of @modelcontextprotocol/client 2.2.0: spawn the
//! server with piped stdin/stdout (stderr inherited, or discarded for a
//! probe sibling), frame newline-delimited JSON-RPC, and close with the
//! SDK's ladder (end stdin → 2 s → SIGTERM → 2 s → SIGKILL). A probe
//! sibling is reaped signal-first (`_dispose`: SIGTERM → 1 s → SIGKILL,
//! awaiting exit, never the pipes' closure).
//!
//! The SDK owns this spawn, not the harness subprocess seam; like the
//! original, only the scrubbed environment is shared with that seam (the
//! caller passes the final environment).
use super::error::ErrorValue;
use super::transport::{serialize, Events, ReadBuffer, SendOptions, Transport, TransportEvent, TransportKind};
use super::BoxFuture;
use serde_json::Value;
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::watch;

/// Spawn parameters (`StdioServerParameters`).
#[derive(Clone, Debug, PartialEq)]
pub struct StdioParams {
    pub command: String,
    pub args: Vec<String>,
    /// The complete child environment (`{...getDefaultEnvironment(), ...env}`).
    pub env: Vec<(String, String)>,
    pub cwd: String,
    /// Discard stderr (the probe sibling) instead of inheriting it.
    pub stderr_ignore: bool,
}

/// `DEFAULT_INHERITED_ENV_VARS` → `getDefaultEnvironment()`.
pub fn default_environment() -> Vec<(String, String)> {
    let keys: &[&str] = if cfg!(windows) {
        &[
            "APPDATA", "COMSPEC", "HOMEDRIVE", "HOMEPATH", "LOCALAPPDATA", "PATH", "PATHEXT",
            "PROCESSOR_ARCHITECTURE", "PROGRAMDATA", "PROGRAMFILES", "PROGRAMFILES(X86)", "PROGRAMW6432",
            "SYSTEMDRIVE", "SYSTEMROOT", "TEMP", "USERNAME", "USERPROFILE", "WINDIR",
        ]
    } else {
        &["HOME", "LOGNAME", "PATH", "SHELL", "TERM", "USER"]
    };
    keys.iter()
        .filter_map(|key| std::env::var(key).ok().map(|value| ((*key).to_owned(), value)))
        .filter(|(_, value)| !value.starts_with("()"))
        .collect()
}

/// Merge `extra` over `base` (`{...base, ...extra}`), keeping first-seen order.
pub fn merge_env(base: Vec<(String, String)>, extra: &[(String, String)]) -> Vec<(String, String)> {
    let mut out = base;
    for (key, value) in extra {
        match out.iter_mut().find(|(existing, _)| existing == key) {
            Some(slot) => slot.1 = value.clone(),
            None => out.push((key.clone(), value.clone())),
        }
    }
    out
}

/// One line for the writer and the acknowledgement of its write.
type Line = (String, tokio::sync::oneshot::Sender<()>);

/// How a live child is signalled: by pid on Unix (the waiter reaps it, so
/// the pid stays ours until `exited`), by its handle elsewhere (Windows
/// terminates through `TerminateProcess`, as Node's `kill` does there).
enum Killer {
    #[cfg(unix)]
    Pid(u32),
    #[cfg(not(unix))]
    Handle(Arc<Mutex<std::process::Child>>),
}

impl Killer {
    fn signal(&self, signal: i32) {
        match self {
            #[cfg(unix)]
            Killer::Pid(pid) => unsafe {
                libc::kill(*pid as libc::pid_t, signal);
            },
            #[cfg(not(unix))]
            Killer::Handle(child) => {
                let _ = signal;
                let _ = child.lock().unwrap().kill();
            }
        }
    }
}

/// Live child facts shared by the reader, the waiter and `close`.
struct Live {
    pid: u32,
    killer: Killer,
    stdin: Mutex<Option<std::sync::mpsc::Sender<Line>>>,
    /// Set once the process exited (`exit`).
    exited: watch::Sender<bool>,
    /// Set once the process exited and its stdout closed (`close`).
    closed: watch::Sender<bool>,
}

impl Live {
    fn signal(&self, signal: i32) {
        if !*self.exited.borrow() {
            self.killer.signal(signal);
        }
    }
}

#[derive(Default)]
struct State {
    live: Option<Arc<Live>>,
    started: bool,
}

pub struct StdioTransport {
    params: StdioParams,
    state: Mutex<State>,
    closing: Mutex<Option<tokio::sync::watch::Receiver<bool>>>,
    close_requested: super::signal::AbortSignal,
    /// The reader closes the transport on a framing overflow.
    me: std::sync::Weak<StdioTransport>,
}

impl StdioTransport {
    pub fn new(params: StdioParams) -> Arc<Self> {
        Arc::new_cyclic(|me| Self {
            params,
            state: Mutex::default(),
            closing: Mutex::default(),
            close_requested: super::signal::AbortSignal::new(),
            me: me.clone(),
        })
    }

    pub fn params(&self) -> &StdioParams {
        &self.params
    }

    /// The child pid while it runs.
    pub fn pid(&self) -> Option<u32> {
        self.state.lock().unwrap().live.as_ref().map(|live| live.pid)
    }
}

/// `spawn <command> <CODE>` as Node reports a failed spawn.
pub fn spawn_error(command: &str, error: &std::io::Error) -> ErrorValue {
    let code = match error.kind() {
        std::io::ErrorKind::NotFound => "ENOENT".to_owned(),
        std::io::ErrorKind::PermissionDenied => "EACCES".to_owned(),
        _ => match error.raw_os_error() {
            #[cfg(unix)]
            Some(libc::ENOTDIR) => "ENOTDIR".to_owned(),
            #[cfg(unix)]
            Some(libc::E2BIG) => "E2BIG".to_owned(),
            #[cfg(unix)]
            Some(libc::ENOEXEC) => "ENOEXEC".to_owned(),
            _ => "EUNKNOWN".to_owned(),
        },
    };
    ErrorValue::plain(format!("spawn {command} {code}")).with_errno(&code)
}

#[cfg(unix)]
const SIGTERM: i32 = libc::SIGTERM;
#[cfg(unix)]
const SIGKILL: i32 = libc::SIGKILL;
#[cfg(not(unix))]
const SIGTERM: i32 = 15;
#[cfg(not(unix))]
const SIGKILL: i32 = 9;

/// Kill ladders still running, joined at process exit: the SDK's child
/// process stays referenced (and keeps Node alive) while its close ladder
/// runs, so a host that exits mid-ladder still ends the child.
static LADDERS: std::sync::LazyLock<(Mutex<usize>, std::sync::Condvar)> =
    std::sync::LazyLock::new(|| (Mutex::new(0), std::sync::Condvar::new()));

/// The longest ladder: stdin end, 2 s, SIGTERM, 2 s, SIGKILL (dispose: 1 s).
const LADDER_EXIT_WAIT: Duration = Duration::from_secs(6);

extern "C" {
    fn atexit(callback: extern "C" fn()) -> std::os::raw::c_int;
}

extern "C" fn join_ladders_at_exit() {
    let (count, changed) = &*LADDERS;
    let deadline = std::time::Instant::now() + LADDER_EXIT_WAIT;
    let mut running = count.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    while *running > 0 {
        let now = std::time::Instant::now();
        if now >= deadline {
            break;
        }
        running = changed.wait_timeout(running, deadline - now).unwrap_or_else(|poisoned| poisoned.into_inner()).0;
    }
}

/// One running ladder; dropping it lets process exit proceed.
struct Ladder;

impl Ladder {
    fn start() -> Ladder {
        static REGISTERED: std::sync::Once = std::sync::Once::new();
        REGISTERED.call_once(|| unsafe {
            atexit(join_ladders_at_exit);
        });
        *LADDERS.0.lock().unwrap() += 1;
        Ladder
    }
}

impl Drop for Ladder {
    fn drop(&mut self) {
        let (count, changed) = &*LADDERS;
        let mut running = count.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        *running -= 1;
        changed.notify_all();
    }
}

async fn wait_flag(receiver: &mut watch::Receiver<bool>, limit: Option<Duration>) -> bool {
    let wait = receiver.wait_for(|value| *value);
    match limit {
        Some(limit) => matches!(tokio::time::timeout(limit, wait).await, Ok(Ok(_))),
        None => wait.await.is_ok(),
    }
}

impl StdioTransport {
    fn spawn_child(&self, events: Events) -> Result<Arc<Live>, ErrorValue> {
        let params = &self.params;
        let mut command = Command::new(&params.command);
        command
            .args(&params.args)
            .env_clear()
            .envs(params.env.iter().map(|(key, value)| (key, value)))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(if params.stderr_ignore { Stdio::null() } else { Stdio::inherit() });
        if !params.cwd.is_empty() {
            command.current_dir(&params.cwd);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW (windowsHide)
        }
        let mut child = command.spawn().map_err(|error| spawn_error(&params.command, &error))?;
        let pid = child.id();
        let mut stdin = child.stdin.take().expect("piped stdin");
        let mut stdout = child.stdout.take().expect("piped stdout");
        let (stdin_sender, stdin_receiver) = std::sync::mpsc::channel::<Line>();
        #[cfg(unix)]
        let (killer, mut child) = (Killer::Pid(pid), child);
        #[cfg(not(unix))]
        let (killer, child) = {
            let child = Arc::new(Mutex::new(child));
            (Killer::Handle(child.clone()), child)
        };
        let live = Arc::new(Live {
            pid,
            killer,
            stdin: Mutex::new(Some(stdin_sender)),
            exited: watch::channel(false).0,
            closed: watch::channel(false).0,
        });
        // Published before the reader starts: an overflow close in the
        // reader's first read must find (and end) this child.
        self.state.lock().unwrap().live = Some(live.clone());
        // Writer: lines in order, each acknowledged once written (the
        // `drain` backpressure of the SDK's send); a dropped sender ends
        // stdin, and a failed write leaves later sends unacknowledged.
        {
            let events = events.clone();
            std::thread::Builder::new()
                .name("dsh-mcp-stdin".into())
                .spawn(move || {
                    while let Ok((line, ack)) = stdin_receiver.recv() {
                        if let Err(error) = stdin.write_all(line.as_bytes()).and_then(|()| stdin.flush()) {
                            let code = if error.kind() == std::io::ErrorKind::BrokenPipe { "EPIPE" } else { "EIO" };
                            let _ = events.send(TransportEvent::Error(
                                ErrorValue::plain(format!("write {code}")).with_errno(code),
                            ));
                            break;
                        }
                        let _ = ack.send(());
                    }
                    drop(stdin);
                })
                .map_err(|error| ErrorValue::plain(error.to_string()))?;
        }
        let (eof_sender, eof_receiver) = std::sync::mpsc::channel::<()>();
        // Reader: frame stdout; report schema failures; an overflow is
        // reported and closes the transport, as the SDK's data handler does.
        {
            let events = events.clone();
            let me = self.me.clone();
            std::thread::Builder::new()
                .name("dsh-mcp-stdout".into())
                .spawn(move || {
                    let mut buffer = ReadBuffer::default();
                    let mut chunk = vec![0u8; 64 * 1024];
                    loop {
                        match stdout.read(&mut chunk) {
                            Ok(0) | Err(_) => break,
                            Ok(read) => {
                                if let Err(error) = buffer.append(&chunk[..read]) {
                                    let _ = events.send(TransportEvent::Error(error));
                                    if let Some(transport) = me.upgrade() {
                                        super::runtime::spawn(transport.close());
                                    }
                                    continue;
                                }
                                loop {
                                    match buffer.read_message() {
                                        Ok(Some(message)) => {
                                            let _ = events.send(TransportEvent::Message(message));
                                        }
                                        Ok(None) => break,
                                        Err(error) => {
                                            let _ = events.send(TransportEvent::Error(error));
                                        }
                                    }
                                }
                            }
                        }
                    }
                    let _ = eof_sender.send(());
                })
                .map_err(|error| ErrorValue::plain(error.to_string()))?;
        }
        // Waiter: `exit`, then `close` once stdout also ended.
        {
            let live = live.clone();
            std::thread::Builder::new()
                .name("dsh-mcp-wait".into())
                .spawn(move || {
                    #[cfg(unix)]
                    let _ = child.wait();
                    #[cfg(not(unix))]
                    loop {
                        match child.lock().unwrap().try_wait() {
                            Ok(None) => {}
                            _ => break,
                        }
                        std::thread::sleep(Duration::from_millis(20));
                    }
                    live.exited.send_replace(true);
                    let _ = eof_receiver.recv();
                    live.closed.send_replace(true);
                    let _ = events.send(TransportEvent::Close);
                })
                .map_err(|error| ErrorValue::plain(error.to_string()))?;
        }
        Ok(live)
    }

    fn take_live(&self) -> Option<Arc<Live>> {
        self.state.lock().unwrap().live.take()
    }
}

impl Transport for StdioTransport {
    fn kind(&self) -> TransportKind {
        TransportKind::Stdio
    }

    fn start(&self, events: Events) -> BoxFuture<'static, Result<(), ErrorValue>> {
        let result = (|| {
            let mut state = self.state.lock().unwrap();
            if state.started {
                return Err(ErrorValue::plain(
                    "StdioClientTransport already started! If using Client class, note that connect() calls start() automatically.",
                ));
            }
            state.started = true;
            drop(state);
            match self.spawn_child(events.clone()) {
                Ok(_) => Ok(()),
                Err(error) => {
                    let _ = events.send(TransportEvent::Error(error.clone()));
                    Err(error)
                }
            }
        })();
        Box::pin(async move { result })
    }

    fn send(&self, message: Value, _options: SendOptions) -> BoxFuture<'static, Result<(), ErrorValue>> {
        let live = self.state.lock().unwrap().live.clone();
        let Some(live) = live else {
            return Box::pin(async { Err(ErrorValue::sdk(super::error::sdk_code::NOT_CONNECTED, "Not connected")) });
        };
        let (ack, written) = tokio::sync::oneshot::channel();
        if let Some(sender) = live.stdin.lock().unwrap().as_ref() {
            let _ = sender.send((serialize(&message), ack));
        }
        Box::pin(async move {
            // Resolves once written. A line the writer can no longer write
            // stays pending like the SDK's unanswered `drain`; it settles
            // with the child's closure, whose `onclose` already rejected
            // every request that waited on it.
            if written.await.is_err() {
                let mut closed = live.closed.subscribe();
                wait_flag(&mut closed, None).await;
            }
            Ok(())
        })
    }

    fn close(&self) -> BoxFuture<'static, Result<(), ErrorValue>> {
        self.close_requested.abort(ErrorValue::plain("closed"));
        let mut closing = self.closing.lock().unwrap();
        if let Some(done) = closing.clone() {
            return Box::pin(async move {
                let mut done = done;
                let _ = done.wait_for(|value| *value).await;
                Ok(())
            });
        }
        let (finished, done) = watch::channel(false);
        let done_receiver = done.clone();
        *closing = Some(done);
        drop(closing);
        let live = self.take_live();
        let ladder = live.as_ref().map(|_| Ladder::start());
        // The ladder runs as its own task: a caller's deadline that drops
        // the returned future (cleanup timeout) never cancels the signals
        // that still have to reach the child.
        super::runtime::spawn(async move {
            if let Some(live) = live {
                let mut closed = live.closed.subscribe();
                let exited = live.exited.subscribe();
                live.stdin.lock().unwrap().take();
                if !wait_flag(&mut closed, Some(Duration::from_secs(2))).await && !*exited.borrow() {
                    live.signal(SIGTERM);
                    wait_flag(&mut closed, Some(Duration::from_secs(2))).await;
                }
                live.signal(SIGKILL);
            }
            drop(ladder);
            finished.send_replace(true);
        });
        let mut done = done_receiver;
        Box::pin(async move {
            let _ = done.wait_for(|value| *value).await;
            Ok(())
        })
    }

    fn close_requested(&self) -> super::signal::AbortSignal {
        self.close_requested.clone()
    }

    fn probe_sibling(&self) -> Option<Arc<dyn Transport>> {
        let mut params = self.params.clone();
        params.stderr_ignore = true;
        Some(StdioTransport::new(params))
    }

    fn dispose(&self) -> BoxFuture<'static, ()> {
        let live = self.take_live();
        let ladder = live.as_ref().map(|_| Ladder::start());
        let reaping = super::runtime::spawn(async move {
            let _ladder = ladder;
            let Some(live) = live else { return };
            let mut exited = live.exited.subscribe();
            if !*exited.borrow() {
                live.stdin.lock().unwrap().take();
                live.signal(SIGTERM);
                if !wait_flag(&mut exited, Some(Duration::from_secs(1))).await {
                    live.signal(SIGKILL);
                }
                wait_flag(&mut exited, None).await;
            }
        });
        Box::pin(async move {
            let _ = reaping.await;
        })
    }
}
