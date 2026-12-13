//! `@deepseek-ai/dsh-sandbox-windows-acl` (packages/sandbox/sandbox-windows-acl,
//! original 841f76d): the Windows restricted-token sandbox — `AclSandbox`
//! (write-restricted, Low-integrity token plus capability-SID DACL grants),
//! `AclWriteGrant` (the grants a seam owns), the confinement runner
//! ([`runner`]) and the bundled ACL diagnosis skill ([`skill`]).
//!
//! The parts of `@deepseek-ai/dsh-win32-process` this package uses (the
//! `Win32Error` vocabulary, command-line quoting, piped and Job-confined
//! process creation, the CRT control-descriptor block) are ported inside
//! this module ([`win32`], [`command_line`], [`error`]).
//!
//! Portable layers — SID derivation, path boundaries, option validation,
//! runner argument handling, ACL byte reads, command-line quoting — compile
//! and are tested on every platform. Token, DACL and process calls exist
//! only on Windows (`cfg(windows)`); elsewhere `init` fails closed.
pub mod abi;
pub mod acl_bytes;
pub mod command_line;
pub mod error;
pub mod path_boundary;
pub mod runner;
pub mod skill;
#[cfg(test)]
mod tests;
#[cfg(windows)]
pub mod win32;
pub mod workspace_sid;

pub use error::{AclError, AclResult};
pub use path_boundary::{assert_temp_root_outside_workspace, is_temp_root_inside_workspace};
pub use workspace_sid::{temp_write_sid, workspace_write_sid};

/// The two confined modes a restricted token can carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AclMode {
    ReadOnly,
    WorkspaceWrite,
}

impl AclMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ReadOnly => "read-only",
            Self::WorkspaceWrite => "workspace-write",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "read-only" => Some(Self::ReadOnly),
            "workspace-write" => Some(Self::WorkspaceWrite),
            _ => None,
        }
    }
}

/// `AclSandboxOptions`.
#[derive(Clone, Debug)]
pub struct AclSandboxOptions {
    /// Directories the confined process may write (workspace-write only).
    pub writable_dirs: Vec<String>,
    /// `tempDir`: `None` is absent, `Some(None)` is an explicit `null`,
    /// `Some(Some(dir))` the private temp directory.
    pub temp_dir: Option<Option<String>>,
    pub write_sid: Option<String>,
    pub temp_write_sid: Option<String>,
    pub mode: AclMode,
    /// `manageDacls` (default true): false when the caller already owns the grants.
    pub manage_dacls: bool,
}

impl AclSandboxOptions {
    pub fn new(mode: AclMode) -> Self {
        Self {
            writable_dirs: Vec::new(),
            temp_dir: None,
            write_sid: None,
            temp_write_sid: None,
            mode,
            manage_dacls: true,
        }
    }
}

/// How a confined child's stdio is wired.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AclStdio {
    /// Anonymous pipes for stdout/stderr, immediate stdin EOF.
    Pipe,
    /// The caller's own stdio, inside a kill-on-close Job.
    Inherit,
}

/// `AclSandboxSpawnOptions`.
#[derive(Clone, Debug)]
pub struct AclSandboxSpawnOptions {
    pub command: String,
    pub args: Vec<String>,
    pub cwd: Option<String>,
    pub stdio: AclStdio,
    /// The subprocess control descriptor (7); inherited stdio only.
    pub control_file_descriptor: Option<i32>,
}

/// `AclSandboxChildResult`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AclSandboxChildResult {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    /// The full 32-bit exit code (`GetExitCodeProcess`).
    pub exit_code: u32,
}

/// Node's `path.resolve` for this platform.
fn node_resolve(path: &str) -> String {
    let windows = cfg!(windows);
    if crate::plugins::permissions::is_absolute_for(path, windows) {
        return crate::plugins::permissions::lexical_resolve_for(path, windows);
    }
    let cwd = std::env::current_dir()
        .map(|cwd| cwd.to_string_lossy().into_owned())
        .unwrap_or_default();
    let separator = if windows { "\\" } else { "/" };
    crate::plugins::permissions::lexical_resolve_for(&format!("{cwd}{separator}{path}"), windows)
}

fn is_directory(path: &str) -> bool {
    std::fs::metadata(path).is_ok_and(|meta| meta.is_dir())
}

/// A Windows sandbox over a write-restricted, Low-integrity token.
pub struct AclSandbox {
    pub writable_dirs: Vec<String>,
    pub write_sid: Option<String>,
    pub temp_write_sid: Option<String>,
    pub mode: AclMode,
    temp_dir_option: Option<Option<String>>,
    #[cfg_attr(not(windows), allow(dead_code))]
    manage_dacls: bool,
    temp_dir_resolved: Option<Option<String>>,
    #[cfg(windows)]
    live: Option<windows_impl::Live>,
}

impl AclSandbox {
    /// Validate the options (`new AclSandbox`): every writable directory
    /// must exist; the SID and temp combinations must be coherent.
    pub fn new(options: AclSandboxOptions) -> AclResult<Self> {
        let writable_dirs = options
            .writable_dirs
            .iter()
            .map(|directory| {
                let absolute = node_resolve(directory);
                if !is_directory(&absolute) {
                    return Err(AclError::message(format!(
                        "AclSandbox writable dir does not exist or is not a directory: {absolute}"
                    )));
                }
                Ok(absolute)
            })
            .collect::<AclResult<Vec<_>>>()?;
        let workspace_write = options.mode == AclMode::WorkspaceWrite;
        let fail = |text: &str| Err(AclError::message(text));
        if workspace_write && options.write_sid.is_none() {
            return fail("AclSandbox workspace-write requires a write SID — derive it from the workspace via workspaceWriteSid()");
        }
        if workspace_write && options.temp_dir.is_none() {
            return fail("AclSandbox workspace-write requires an explicit private temp directory or null");
        }
        if !workspace_write && matches!(options.temp_dir, Some(Some(_))) {
            return fail("AclSandbox read-only does not accept a temp directory");
        }
        if !workspace_write && (options.write_sid.is_some() || options.temp_write_sid.is_some()) {
            return fail("AclSandbox read-only does not accept write SIDs");
        }
        if workspace_write && options.temp_dir != Some(None) && options.temp_write_sid.is_none() {
            return fail("AclSandbox workspace-write with temp requires a temp write SID — derive it via tempWriteSid()");
        }
        if options.temp_dir == Some(None) && options.temp_write_sid.is_some() {
            return fail("AclSandbox temp write SID requires a temp directory");
        }
        if options.write_sid.is_some() && options.temp_write_sid == options.write_sid {
            return fail("AclSandbox workspace and temp write SIDs must be distinct");
        }
        Ok(Self {
            writable_dirs,
            write_sid: options.write_sid,
            temp_write_sid: options.temp_write_sid,
            mode: options.mode,
            temp_dir_option: options.temp_dir,
            manage_dacls: options.manage_dacls,
            temp_dir_resolved: None,
            #[cfg(windows)]
            live: None,
        })
    }

    /// The private temp directory once initialized (`tempDir`): `None`
    /// before `init`, `Some(None)` when there is none.
    pub fn temp_dir(&self) -> Option<Option<String>> {
        self.temp_dir_resolved.clone()
    }

    /// The temp directory `init` uses, validated (`init`'s first phase,
    /// portable): `None` under read-only or an explicit null.
    fn checked_temp_dir(&self) -> AclResult<Option<String>> {
        let temp_dir = match (self.mode, &self.temp_dir_option) {
            (AclMode::ReadOnly, _) | (_, Some(None)) => None,
            (_, Some(Some(dir))) => Some(dir.clone()),
            (_, None) => {
                return Err(AclError::message(
                    "AclSandbox workspace-write temp directory was not resolved",
                ))
            }
        };
        if let Some(dir) = &temp_dir {
            if !is_directory(dir) {
                return Err(AclError::message(format!(
                    "AclSandbox temp dir does not exist or is not a directory: {dir}"
                )));
            }
            path_boundary::assert_private_temp_disjoint(&self.writable_dirs, dir)?;
        }
        Ok(temp_dir)
    }
}

#[cfg(not(windows))]
impl AclSandbox {
    /// Off Windows there is no restricted token: `init` fails closed after
    /// the portable checks.
    pub fn init(&mut self) -> AclResult<()> {
        let _ = self.checked_temp_dir()?;
        Err(AclError::message("AclSandbox requires Windows"))
    }

    pub fn dispose(&mut self) -> AclResult<()> {
        Ok(())
    }
}

#[cfg(windows)]
mod windows_impl {
    use super::win32::{self, Handle, Sid};
    use super::*;

    /// What `init` acquired.
    pub(super) struct Live {
        pub token: Handle,
        pub write_sid: Option<Sid>,
        pub temp_write_sid: Option<Sid>,
        /// The temp directory granted the temp SID (revocable).
        pub granted: Vec<String>,
    }

    /// A spawned confined child (`AclSandboxChild`).
    pub struct AclSandboxChild {
        pub pid: u32,
        waiter: Waiter,
    }

    enum Waiter {
        Inherited(win32::JobChild),
        Piped {
            process: Handle,
            stdout: Drain,
            stderr: Drain,
        },
    }

    type Drain = std::thread::JoinHandle<AclResult<Vec<u8>>>;

    impl AclSandboxChild {
        /// Wait for exit (`wait`). Piped output has been draining on two
        /// threads since spawn, so a full pipe never blocks the child. A
        /// failed wait still closes the job (killing its tree). Blocking: run
        /// it on a blocking thread.
        pub fn wait(self) -> AclResult<AclSandboxChildResult> {
            match self.waiter {
                Waiter::Inherited(child) => {
                    let mut job = child.job;
                    let exit_code = win32::wait_for_exit(child.process)?;
                    job.close("kill-on-close job")?;
                    Ok(AclSandboxChildResult {
                        stdout: Vec::new(),
                        stderr: Vec::new(),
                        exit_code,
                    })
                }
                Waiter::Piped { process, stdout, stderr } => {
                    let join = |thread: Drain| {
                        thread
                            .join()
                            .unwrap_or_else(|_| Err(AclError::message("pipe drain panicked")))
                    };
                    let stdout = join(stdout);
                    let stderr = join(stderr);
                    let exit_code = win32::wait_for_exit(process);
                    Ok(AclSandboxChildResult {
                        stdout: stdout?,
                        stderr: stderr?,
                        exit_code: exit_code?,
                    })
                }
            }
        }
    }

    fn free_sid(sid: Option<Sid>, label: &str, failures: &mut Vec<AclError>) {
        if let Some(sid) = sid {
            if let Err(error) = sid.free(label) {
                failures.push(error);
            }
        }
    }

    impl AclSandbox {
        /// Create the restricted token and, when this instance owns the
        /// DACLs, the grants (`init`). Workspace grants are standing; the
        /// temp grant is revocable. Any failure releases what was acquired
        /// and revokes the temp grant (fail closed).
        pub fn init(&mut self) -> AclResult<()> {
            if self.live.is_some() {
                return Err(AclError::message("AclSandbox is already initialized"));
            }
            let mut current = win32::open_current_process_token()?;
            let mut current_open = true;
            let mut restricted: Option<Handle> = None;
            let mut write_sid: Option<Sid> = None;
            let mut temp_sid: Option<Sid> = None;
            let mut granted: Vec<String> = Vec::new();
            let attempt = (|| -> AclResult<()> {
                write_sid = self.write_sid.as_deref().map(win32::parse_sid).transpose()?;
                temp_sid = self.temp_write_sid.as_deref().map(win32::parse_sid).transpose()?;
                let temp_dir = self.checked_temp_dir()?;
                self.temp_dir_resolved = Some(temp_dir.clone());
                let low_label = win32::make_well_known_sid(abi::WIN_LOW_LABEL_SID)?;
                let world = win32::make_well_known_sid(abi::WIN_WORLD_SID)?;
                if self.manage_dacls {
                    if let Some(sid) = &write_sid {
                        for path in &self.writable_dirs {
                            win32::grant_write(path, sid, &low_label, &world)?;
                        }
                        if let (Some(dir), Some(temp)) = (&temp_dir, &temp_sid) {
                            // Recorded before granting: a failure after a
                            // successful apply must still be revoked.
                            granted.push(dir.clone());
                            win32::grant_write(dir, temp, &low_label, &world)?;
                        }
                    }
                }
                let logon = win32::find_logon_sid(&current)?;
                let write_sids: Vec<&Sid> = write_sid.iter().chain(temp_sid.iter()).collect();
                let token = win32::create_restricted_token(
                    &current,
                    &logon,
                    &write_sids,
                    &world,
                    self.mode == AclMode::WorkspaceWrite,
                )?;
                let token = restricted.insert(token);
                win32::restrict_token_integrity(token, &low_label)?;
                let default_grant = temp_sid.as_ref().or(write_sid.as_ref()).unwrap_or(&world);
                win32::set_token_default_dacl_grant(token, default_grant)?;
                current.close("current process token")?;
                current_open = false;
                Ok(())
            })();
            match attempt {
                Ok(()) => {
                    self.live = Some(Live {
                        token: restricted.take().expect("restricted token"),
                        write_sid: write_sid.take(),
                        temp_write_sid: temp_sid.take(),
                        granted,
                    });
                    Ok(())
                }
                Err(error) => {
                    let mut failures = Vec::new();
                    if current_open {
                        if let Err(failure) = current.close("current process token after init failure") {
                            failures.push(failure);
                        }
                    }
                    if let Some(mut token) = restricted.take() {
                        if let Err(failure) = token.close("restricted token after init failure") {
                            failures.push(failure);
                        }
                    }
                    if let Some(sid) = &temp_sid {
                        for path in &granted {
                            if let Err(failure) = win32::revoke_write(path, sid) {
                                failures.push(failure);
                            }
                        }
                    }
                    free_sid(write_sid.take(), "workspace write SID", &mut failures);
                    free_sid(temp_sid.take(), "temp write SID", &mut failures);
                    self.temp_dir_resolved = None;
                    if failures.is_empty() {
                        return Err(error);
                    }
                    let count = failures.len();
                    let mut errors = vec![error];
                    errors.extend(failures);
                    Err(AclError::Aggregate {
                        message: format!("AclSandbox init failed and {count} cleanup operation(s) also failed"),
                        errors,
                    })
                }
            }
        }

        /// Spawn one confined child (`spawn`); never unrestricted.
        pub fn spawn(&self, options: AclSandboxSpawnOptions) -> AclResult<AclSandboxChild> {
            let live = self
                .live
                .as_ref()
                .ok_or_else(|| AclError::message("AclSandbox is not initialized: call init() first"))?;
            if options.control_file_descriptor.is_some() && options.stdio != AclStdio::Inherit {
                return Err(AclError::message("control pipe requires inherited stdio"));
            }
            let cwd = match options.cwd {
                Some(cwd) => cwd,
                None => std::env::current_dir()
                    .map(|cwd| cwd.to_string_lossy().into_owned())
                    .map_err(|error| AclError::message(error.to_string()))?,
            };
            match options.stdio {
                AclStdio::Inherit => {
                    let child = win32::spawn_inherited(&live.token, &options.command, &options.args, &cwd, options.control_file_descriptor)?;
                    Ok(AclSandboxChild { pid: child.pid, waiter: Waiter::Inherited(child) })
                }
                AclStdio::Pipe => {
                    let child = win32::spawn_piped(&live.token, &options.command, &options.args, &cwd)?;
                    // Both drains start now, as the original's reads start
                    // at spawn: the child never stalls on a full pipe
                    // before someone waits.
                    let (stdout_read, stderr_read) = (child.stdout_read, child.stderr_read);
                    // OS-side readers (host-thread policy): foreign threads
                    // that never post to the host, so their mailbox loop is
                    // dropped at once.
                    let drain = |label: &str, pipe: win32::Handle| -> AclResult<Drain> {
                        let (mailbox, _unused) = crate::mailbox::mailbox(format!("acl-drain-{label}"));
                        crate::offthread::thread(format!("acl-drain-{label}"), mailbox, move |_| win32::drain_pipe(pipe))
                            .map_err(|error| AclError::message(format!("pipe drain thread: {error}")))
                    };
                    let stdout = drain("stdout", stdout_read)?;
                    let stderr = drain("stderr", stderr_read)?;
                    Ok(AclSandboxChild {
                        pid: child.pid,
                        waiter: Waiter::Piped { process: child.process, stdout, stderr },
                    })
                }
            }
        }

        /// Revoke the temp grant, release the SIDs, close the token; the
        /// standing workspace grants stay (`dispose`). Every cleanup failure
        /// is reported.
        pub fn dispose(&mut self) -> AclResult<()> {
            let Some(mut live) = self.live.take() else {
                return Ok(());
            };
            let mut failures = Vec::new();
            if self.manage_dacls {
                if let Some(sid) = &live.temp_write_sid {
                    for path in &live.granted {
                        if let Err(error) = win32::revoke_write(path, sid) {
                            failures.push(error);
                        }
                    }
                }
            }
            free_sid(live.write_sid, "workspace write SID", &mut failures);
            free_sid(live.temp_write_sid, "temp write SID", &mut failures);
            if let Err(error) = live.token.close("restricted token") {
                failures.push(error);
            }
            if failures.is_empty() {
                return Ok(());
            }
            Err(AclError::Aggregate {
                message: format!("AclSandbox dispose completed with {} cleanup failure(s)", failures.len()),
                errors: failures,
            })
        }
    }

    /// The write grants a sandbox seam owns (`AclWriteGrant`): standing
    /// paths keep their ACE on dispose, revocable paths lose it.
    pub struct AclWriteGrant {
        pub write_sid: String,
        sid: Option<Sid>,
        low_label: Sid,
        world: Sid,
        revocable: Vec<String>,
        standing: Vec<String>,
    }

    impl AclWriteGrant {
        pub fn create(write_sid: &str) -> AclResult<Self> {
            let sid = win32::parse_sid(write_sid)?;
            let low_label = match win32::make_well_known_sid(abi::WIN_LOW_LABEL_SID) {
                Ok(sid) => sid,
                Err(error) => {
                    let _ = sid.free("write SID");
                    return Err(error);
                }
            };
            let world = match win32::make_well_known_sid(abi::WIN_WORLD_SID) {
                Ok(sid) => sid,
                Err(error) => {
                    let _ = sid.free("write SID");
                    return Err(error);
                }
            };
            Ok(Self {
                write_sid: write_sid.to_owned(),
                sid: Some(sid),
                low_label,
                world,
                revocable: Vec::new(),
                standing: Vec::new(),
            })
        }

        /// Grant `path`; recorded before the grant so a partial apply is
        /// still revoked.
        pub fn add(&mut self, path: &str, standing: bool) -> AclResult<()> {
            if standing {
                self.standing.push(path.to_owned());
            } else {
                self.revocable.push(path.to_owned());
            }
            let sid = self.sid.as_ref().ok_or_else(|| AclError::message("AclWriteGrant is disposed"))?;
            win32::grant_write(path, sid, &self.low_label, &self.world)
        }

        /// Standing paths, then revocable ones.
        pub fn paths(&self) -> Vec<String> {
            self.standing.iter().chain(&self.revocable).cloned().collect()
        }

        pub fn dispose(&mut self) -> AclResult<()> {
            let Some(sid) = self.sid.take() else {
                return Ok(());
            };
            let mut failures = Vec::new();
            for path in &self.revocable {
                if let Err(error) = win32::revoke_write(path, &sid) {
                    failures.push(error);
                }
            }
            free_sid(Some(sid), "write SID", &mut failures);
            if failures.is_empty() {
                return Ok(());
            }
            Err(AclError::Aggregate {
                message: format!("AclWriteGrant dispose completed with {} cleanup failure(s)", failures.len()),
                errors: failures,
            })
        }
    }
}

#[cfg(windows)]
pub use windows_impl::{AclSandboxChild, AclWriteGrant};
