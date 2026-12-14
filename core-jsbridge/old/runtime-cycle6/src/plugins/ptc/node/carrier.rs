//! Where the Node child comes from (E-171): the executable is `$DSH_NODE` or
//! `node` resolved on `PATH` (as `sdk_cli::js_host` does), and the child's
//! code is the original's own runner, bundled from
//! `packages/ptc-runtime/ptc-runtime-node/src/process-entry.ts` exactly as
//! the original's `tsdown.config.ts` builds `lib/process.js`
//! (`resources/ptc-runtime-node-process.js`). The bundle is written once per
//! content hash to a private directory so the child can load it by path, the
//! way the original maps its package's `lib/process.js` into the execution
//! world (`launch.ts` `scriptBootstrapArgs`).
//!
//! Host-side JavaScript services the original runs in its own process (type
//! stripping, workflow body compilation) go to one long-lived helper child
//! (`resources/ptc-host-helper.mjs`).
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex, OnceLock};

/// The bundled runner (`lib/process.js` of the original).
pub const PROCESS_BUNDLE: &str = include_str!("../../../../resources/ptc-runtime-node-process.js");
const HELPER: &str = include_str!("../../../../resources/ptc-host-helper.mjs");

/// Resolve `command` the way a spawn would: a path is taken as given,
/// a bare name is searched on `PATH`.
pub fn resolve_executable(command: &str) -> Result<String, String> {
    let missing = || format!("PTC programs need Node.js ({command}): not found; set DSH_NODE or put node on PATH");
    if command.contains('/') || (cfg!(windows) && command.contains('\\')) {
        return if Path::new(command).is_file() { Ok(command.to_owned()) } else { Err(missing()) };
    }
    let path = std::env::var_os("PATH").ok_or_else(missing)?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(command);
        if is_executable(&candidate) {
            return Ok(candidate.to_string_lossy().into_owned());
        }
        if cfg!(windows) {
            let exe = dir.join(format!("{command}.exe"));
            if exe.is_file() {
                return Ok(exe.to_string_lossy().into_owned());
            }
        }
    }
    Err(missing())
}

fn is_executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.metadata().is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    {
        path.is_file()
    }
}

/// The packaged bootstrap's path in the execution world, written on first use.
pub fn bootstrap_path() -> Result<PathBuf, String> {
    static PATH: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    PATH.get_or_init(|| materialize("process.js", PROCESS_BUNDLE)).clone()
}

fn materialize(name: &str, content: &str) -> Result<PathBuf, String> {
    use sha2::Digest;
    let digest = sha2::Sha256::digest(content.as_bytes());
    let tag: String = digest.iter().take(8).map(|b| format!("{b:02x}")).collect();
    let dir = std::env::temp_dir().join(format!("dsh-ptc-runtime-node-{tag}"));
    let file = dir.join(name);
    if std::fs::read(&file).is_ok_and(|bytes| bytes == content.as_bytes()) {
        return Ok(file);
    }
    let fail = |e: std::io::Error| format!("PTC runtime bootstrap could not be written to {}: {e}", file.display());
    std::fs::create_dir_all(&dir).map_err(fail)?;
    let staging = tempfile::NamedTempFile::new_in(&dir).map_err(fail)?;
    std::fs::write(staging.path(), content).map_err(fail)?;
    staging.persist(&file).map_err(|e| fail(e.error))?;
    Ok(file)
}

struct HelperProcess {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next: u64,
}

impl Drop for HelperProcess {
    fn drop(&mut self) {
        // The pid names this helper only while it is alive and unreaped.
        let _ = HELPER_PID.compare_exchange(
            self.child.id() as i32,
            0,
            std::sync::atomic::Ordering::SeqCst,
            std::sync::atomic::Ordering::SeqCst,
        );
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn helper() -> &'static Arc<Mutex<Option<HelperProcess>>> {
    static HELPER_PROCESS: OnceLock<Arc<Mutex<Option<HelperProcess>>>> = OnceLock::new();
    HELPER_PROCESS.get_or_init(|| Arc::new(Mutex::new(None)))
}

fn start_helper() -> Result<HelperProcess, String> {
    let node = resolve_executable(&super::config::default_node())?;
    let mut child = Command::new(&node)
        .args(["--input-type=module", "--eval", HELPER])
        .env_clear()
        .envs(std::env::vars_os().filter(|(key, _)| {
            key.to_str().is_some_and(|key| {
                super::process::STARTUP_ENVIRONMENT_NAMES.contains(&key.to_uppercase().as_str())
            })
        }))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("PTC programs need Node.js ({node}): {e}"))?;
    HELPER_PID.store(child.id() as i32, std::sync::atomic::Ordering::SeqCst);
    let stdin = child.stdin.take().ok_or("PTC host helper stdin")?;
    let stdout = BufReader::new(child.stdout.take().ok_or("PTC host helper stdout")?);
    Ok(HelperProcess { child, stdin, stdout, next: 0 })
}

/// One blocking helper round trip; restarts a dead helper once.
fn ask_blocking(
    shared: &Mutex<Option<HelperProcess>>,
    mut request: Value,
    abandoned: &std::sync::atomic::AtomicBool,
) -> Result<Result<Value, String>, String> {
    let mut guard = shared.lock().unwrap();
    for attempt in 0..2 {
        // A request whose caller timed out never starts (or restarts) a helper.
        if abandoned.load(std::sync::atomic::Ordering::SeqCst) {
            return Err("the PTC host helper request was abandoned".into());
        }
        if guard.is_none() {
            *guard = Some(start_helper()?);
        }
        let process = guard.as_mut().expect("helper");
        process.next += 1;
        request["id"] = json!(process.next);
        let line = format!("{request}\n");
        let mut reply = String::new();
        let exchanged = process.stdin.write_all(line.as_bytes()).and_then(|_| process.stdin.flush()).is_ok()
            && process.stdout.read_line(&mut reply).is_ok_and(|n| n > 0);
        if !exchanged {
            *guard = None;
            if attempt == 1 {
                return Err("the PTC host helper (Node.js) exited".into());
            }
            continue;
        }
        let reply: Value = serde_json::from_str(&reply).map_err(|e| format!("PTC host helper reply: {e}"))?;
        return Ok(match reply.get("error").and_then(Value::as_str) {
            Some(error) => Err(error.to_owned()),
            None => Ok(reply.get("ok").cloned().unwrap_or(Value::Null)),
        });
    }
    unreachable!()
}

/// The live helper's pid, so a stalled request can be cut off.
static HELPER_PID: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

/// Longest wait for one helper answer; a stalled helper is killed (its
/// blocked read then ends) and restarted by the next request.
const HELPER_DEADLINE: std::time::Duration = std::time::Duration::from_secs(30);

async fn ask(request: Value) -> Result<Result<Value, String>, String> {
    // One request at a time: each deadline starts once its turn has come, so
    // a queued request never times out (or kills) another request's helper.
    static TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _turn = TURN.lock().await;
    let shared = helper().clone();
    let abandoned = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = abandoned.clone();
    let job = crate::offthread::blocking(move || ask_blocking(&shared, request, &flag));
    match tokio::time::timeout(HELPER_DEADLINE, job).await {
        Ok(answer) => answer,
        Err(_) => {
            abandoned.store(true, std::sync::atomic::Ordering::SeqCst);
            #[cfg(unix)]
            {
                let pid = HELPER_PID.load(std::sync::atomic::Ordering::SeqCst);
                if pid > 0 {
                    // SAFETY: signals the helper child this module started.
                    unsafe { libc::kill(pid, libc::SIGKILL) };
                }
            }
            Err(format!("the PTC host helper (Node.js) did not answer within {}s", HELPER_DEADLINE.as_secs()))
        }
    }
}

/// `stripTypeScriptTypes(source)` without the runtime's own warning. The
/// outer `Err` is a host failure (no Node); the inner one the thrown message.
pub async fn strip_types(source: String) -> Result<Result<String, String>, String> {
    Ok(ask(json!({"op": "strip", "source": source}))
        .await?
        .map(|value| value.as_str().unwrap_or_default().to_owned()))
}

/// `void new vm.Script(source, { filename, lineOffset: -1 })`; the inner
/// `Err` is `String(error)` of the compile failure.
pub async fn compile_script(source: String, filename: String) -> Result<Result<(), String>, String> {
    Ok(ask(json!({"op": "parse", "source": source, "filename": filename})).await?.map(|_| ()))
}
