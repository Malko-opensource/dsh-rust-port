//! The windows-acl confinement runner (packages/sandbox/sandbox-windows-acl/src/runner.ts):
//! the argv-prefix wrapper the sandbox seam spawns in place of the caller's
//! command. It creates the write-restricted token, spawns the wrapped argv
//! under it with the caller's stdio inherited, mirrors the child's exit
//! code, and revokes its temp grant on exit.
//!
//! The original runs as `node runner.js`; here it is a hidden mode of the
//! one shipped binary: `[current_exe, "--sandbox-acl-runner", --workspace
//! <dir>, --temp <dir>, --mode <read-only|workspace-write>, [--write-sid
//! <sid>, --temp-write-sid <sid>], --, <argv...>]`. The binary dispatches
//! `argv[1] == RUNNER_FLAG` to [`main`] with the arguments after the flag
//! and exits with its result through `std::process::exit`, which carries
//! the full 32-bit Windows exit code (the `i32` is the same bit pattern).
//!
//! Failure contract: every runner-side failure prints `windows-acl-run:
//! <detail>` to stderr and exits 127. The child is never spawned
//! unrestricted.
use super::{workspace_sid, AclMode};
use std::io::Write;

/// The hidden mode flag of the shipped binary.
pub const RUNNER_FLAG: &str = "--sandbox-acl-runner";
/// The stderr signature of every runner-side failure.
pub const RUNNER_SIGNATURE: &str = "windows-acl-run";
/// The exit status of every runner-side failure.
pub const RUNNER_FAILURE_EXIT: i32 = 127;
/// `SUBPROCESS_CONTROL_ENV` / `SUBPROCESS_CONTROL_FD` (packages/subprocess/subprocess/src/control.ts).
pub const SUBPROCESS_CONTROL_ENV: &str = "DSH_SUBPROCESS_CONTROL";
pub const SUBPROCESS_CONTROL_FD: i32 = 7;

/// The runner's argv prefix — the one place that names the binary and its
/// hidden mode. The seam appends [`runner_arguments`]. A binary path that is
/// not valid Unicode is refused (`InvalidData`): a lossy spelling would
/// launch a different file, or none.
pub fn runner_argv_prefix() -> std::io::Result<Vec<String>> {
    let exe = std::env::current_exe()?.into_os_string();
    let exe = crate::plugins::permissions::sandbox::unicode_path(exe, "the runner binary path")?;
    Ok(vec![exe, RUNNER_FLAG.to_owned()])
}

/// The runner's own arguments: directories, mode, the optional seam SID
/// pair, `--`, then the wrapped argv.
pub fn runner_arguments(
    workspace: &str,
    temp: &str,
    mode: AclMode,
    seam_sids: Option<(&str, &str)>,
    argv: &[String],
) -> Vec<String> {
    let mut out: Vec<String> = ["--workspace", workspace, "--temp", temp, "--mode", mode.as_str()]
        .iter()
        .map(|text| (*text).to_owned())
        .collect();
    if let Some((write_sid, temp_write_sid)) = seam_sids {
        out.extend(["--write-sid", write_sid, "--temp-write-sid", temp_write_sid].map(str::to_owned));
    }
    out.push("--".into());
    out.extend(argv.iter().cloned());
    out
}

/// The parsed contract.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedArgs {
    pub workspace: String,
    pub temp: String,
    pub mode: AclMode,
    pub write_sid: Option<String>,
    pub temp_write_sid: Option<String>,
    pub command: String,
    pub args: Vec<String>,
}

/// `parseArgs`: flag/value pairs up to `--`, then the command. `Err` is
/// the failure detail.
pub fn parse_args(raw: &[String]) -> Result<ParsedArgs, String> {
    let (mut workspace, mut temp, mut mode, mut write_sid, mut temp_write_sid) = (None, None, None, None, None);
    let mut index = 0;
    while index < raw.len() {
        let token = &raw[index];
        if token == "--" {
            index += 1;
            break;
        }
        index += 1;
        let Some(value) = raw.get(index).cloned() else {
            return Err(format!("missing value after {token}"));
        };
        match token.as_str() {
            "--workspace" => workspace = Some(value),
            "--temp" => temp = Some(value),
            "--mode" => mode = Some(value),
            "--write-sid" => write_sid = Some(value),
            "--temp-write-sid" => temp_write_sid = Some(value),
            _ => return Err(format!("unknown argument: {token}")),
        }
        index += 1;
    }
    let workspace = workspace.ok_or("missing --workspace")?;
    let temp = temp.ok_or("missing --temp")?;
    let mode = mode
        .as_deref()
        .and_then(AclMode::parse)
        .ok_or_else(|| format!("unknown mode: {}", mode.as_deref().unwrap_or("undefined")))?;
    let argv = raw.get(index..).unwrap_or_default();
    let command = argv.first().cloned().ok_or("missing command after --")?;
    Ok(ParsedArgs {
        workspace,
        temp,
        mode,
        write_sid,
        temp_write_sid,
        command,
        args: argv[1..].to_vec(),
    })
}

/// `requireDirectory`.
fn require_directory(label: &str, path: &str) -> Result<(), String> {
    if !std::fs::metadata(path).is_ok_and(|meta| meta.is_dir()) {
        return Err(format!("{label} is not an existing directory: {path}"));
    }
    Ok(())
}

/// Whether the seam supplied (part of) its SID pair.
fn seam_managed(parsed: &ParsedArgs) -> bool {
    parsed.write_sid.is_some() || parsed.temp_write_sid.is_some()
}

/// The checks that run before any Win32 call: both directories in both
/// modes, the SID-pair shape, and the temp root outside the workspace.
pub fn precheck(parsed: &ParsedArgs) -> Result<(), String> {
    require_directory("--workspace", &parsed.workspace)?;
    require_directory("--temp", &parsed.temp)?;
    if parsed.mode == AclMode::ReadOnly && seam_managed(parsed) {
        return Err("read-only does not accept --write-sid or --temp-write-sid".into());
    }
    if parsed.mode == AclMode::WorkspaceWrite && parsed.write_sid.is_none() != parsed.temp_write_sid.is_none() {
        return Err("workspace-write requires --write-sid and --temp-write-sid together".into());
    }
    if parsed.mode == AclMode::WorkspaceWrite {
        super::assert_temp_root_outside_workspace(&parsed.workspace, &parsed.temp)
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}

/// The seam's SIDs must be the ones its paths derive (workspace-write with
/// the pair): `(workspace SID, private temp SID)`.
pub fn check_seam_sids(parsed: &ParsedArgs) -> Result<(String, String), String> {
    let write_sid = workspace_sid::workspace_write_sid(&parsed.workspace);
    if parsed.write_sid.as_deref() != Some(write_sid.as_str()) {
        return Err("--write-sid does not match --workspace".into());
    }
    let temp_sid = workspace_sid::temp_write_sid(&parsed.temp);
    if parsed.temp_write_sid.as_deref() != Some(temp_sid.as_str()) {
        return Err("--temp-write-sid does not match --temp".into());
    }
    Ok((write_sid, temp_sid))
}

/// The shipped binary's early entry: call first in `main`, before any other
/// startup work:
///
/// ```ignore
/// if let Some(code) = windows_acl::runner::dispatch() {
///     std::process::exit(code);
/// }
/// ```
///
/// `None` unless `argv[1]` is [`RUNNER_FLAG`]. Otherwise the runner's exit
/// status: the child's full 32-bit Windows exit code (as the same `i32` bit
/// pattern, which `std::process::exit` passes to `ExitProcess` unchanged),
/// or 127 with a `windows-acl-run: <detail>` stderr line for every
/// runner-side failure. Arguments that are not valid Unicode fail closed
/// (127): a lossy conversion could name a different directory.
pub fn dispatch() -> Option<i32> {
    dispatch_args(std::env::args_os(), &mut std::io::stderr())
}

/// [`dispatch`] over an explicit argv (the executable first).
pub fn dispatch_args(argv: impl IntoIterator<Item = std::ffi::OsString>, stderr: &mut dyn Write) -> Option<i32> {
    let mut argv = argv.into_iter().skip(1);
    if argv.next()? != RUNNER_FLAG {
        return None;
    }
    let mut args = Vec::new();
    for arg in argv {
        match arg.into_string() {
            Ok(arg) => args.push(arg),
            Err(arg) => {
                report(stderr, &format!("runner arguments must be valid Unicode: {}", arg.to_string_lossy()));
                return Some(RUNNER_FAILURE_EXIT);
            }
        }
    }
    Some(run(&args, stderr))
}

/// Run the runner over the arguments after [`RUNNER_FLAG`]; returns the
/// process exit status (the child's code bit-cast, or 127).
pub fn main(args: Vec<String>) -> i32 {
    let mut stderr = std::io::stderr();
    run(&args, &mut stderr)
}

fn report(stderr: &mut dyn Write, detail: &str) {
    let _ = writeln!(stderr, "{RUNNER_SIGNATURE}: {detail}");
}

fn run(args: &[String], stderr: &mut dyn Write) -> i32 {
    let parsed = match parse_args(args).and_then(|parsed| precheck(&parsed).map(|()| parsed)) {
        Ok(parsed) => parsed,
        Err(detail) => {
            report(stderr, &detail);
            return RUNNER_FAILURE_EXIT;
        }
    };
    platform::run(parsed, stderr)
}

#[cfg(not(windows))]
mod platform {
    use super::*;

    /// No restricted token exists off Windows: fail closed (the original's
    /// Win32 binding load fails the same way).
    pub(super) fn run(_parsed: ParsedArgs, stderr: &mut dyn Write) -> i32 {
        report(stderr, "the Windows ACL runner requires Windows");
        RUNNER_FAILURE_EXIT
    }
}

#[cfg(windows)]
mod platform {
    use super::super::{win32, AclSandbox, AclSandboxOptions, AclSandboxSpawnOptions, AclStdio};
    use super::*;

    #[link(name = "kernel32")]
    extern "system" {
        fn SetEnvironmentVariableW(name: *const u16, value: *const u16) -> i32;
        fn GetLastError() -> u32;
    }

    fn set_environment(name: &str, value: &str) -> Result<(), String> {
        let (wide_name, wide_value) = (win32::wide(name), win32::wide(value));
        if unsafe { SetEnvironmentVariableW(wide_name.as_ptr(), wide_value.as_ptr()) } == 0 {
            return Err(format!("SetEnvironmentVariableW {name} failed (Win32 {})", unsafe { GetLastError() }));
        }
        Ok(())
    }

    pub(super) fn run(parsed: ParsedArgs, stderr: &mut dyn Write) -> i32 {
        // Ignore this process's own CTRL+C: the confined child keeps handling
        // its own; the runner must survive to revoke grants and mirror the code.
        if let Err(error) = win32::ignore_console_ctrl() {
            report(stderr, &error.to_string());
            return RUNNER_FAILURE_EXIT;
        }
        let mut owned_temp: Option<std::path::PathBuf> = None;
        let mut sandbox: Option<AclSandbox> = None;
        let outcome = (|| -> Result<u32, String> {
            let mut options = AclSandboxOptions::new(parsed.mode);
            if parsed.mode == AclMode::WorkspaceWrite {
                options.writable_dirs = vec![parsed.workspace.clone()];
                let (write_sid, private_temp, temp_sid) = if seam_managed(&parsed) {
                    let (write_sid, temp_sid) = check_seam_sids(&parsed)?;
                    (write_sid, parsed.temp.clone(), temp_sid)
                } else {
                    let dir = tempfile::Builder::new()
                        .prefix("dsh-")
                        .tempdir_in(&parsed.temp)
                        .map_err(|error| error.to_string())?
                        .keep();
                    let text = dir.to_string_lossy().into_owned();
                    owned_temp = Some(dir);
                    let temp_sid = workspace_sid::temp_write_sid(&text);
                    (workspace_sid::workspace_write_sid(&parsed.workspace), text, temp_sid)
                };
                options.write_sid = Some(write_sid);
                options.temp_dir = Some(Some(private_temp));
                options.temp_write_sid = Some(temp_sid);
            }
            options.manage_dacls = !seam_managed(&parsed);
            let instance = sandbox.insert(AclSandbox::new(options).map_err(|error| error.to_string())?);
            instance.init().map_err(|error| error.to_string())?;
            if let Some(Some(private_temp)) = instance.temp_dir() {
                set_environment("TMP", &private_temp)?;
                set_environment("TEMP", &private_temp)?;
            }
            let control = std::env::var(SUBPROCESS_CONTROL_ENV).is_ok_and(|value| value == "pipe");
            let child = instance
                .spawn(AclSandboxSpawnOptions {
                    command: parsed.command.clone(),
                    args: parsed.args.clone(),
                    cwd: None,
                    stdio: AclStdio::Inherit,
                    control_file_descriptor: control.then_some(SUBPROCESS_CONTROL_FD),
                })
                .map_err(|error| error.to_string())?;
            if control {
                // A failed close (`closeSync(7)` throwing) is a runner
                // failure: reported with the signature, exit 127; dropping
                // the child closes its kill-on-close job.
                win32::close_descriptor(SUBPROCESS_CONTROL_FD)?;
            }
            child.wait().map(|result| result.exit_code).map_err(|error| error.to_string())
        })();
        // Cleanup failures must not mask the child's exit code.
        if let Some(mut sandbox) = sandbox {
            if let Err(error) = sandbox.dispose() {
                report(stderr, &format!("cleanup: {error}"));
            }
        }
        if let Some(dir) = owned_temp {
            if let Err(error) = std::fs::remove_dir_all(&dir) {
                if error.kind() != std::io::ErrorKind::NotFound {
                    report(stderr, &format!("cleanup: {error}"));
                }
            }
        }
        match outcome {
            Ok(code) => code as i32,
            Err(detail) => {
                report(stderr, &detail);
                RUNNER_FAILURE_EXIT
            }
        }
    }
}

#[cfg(test)]
pub(super) fn run_for_test(args: &[String]) -> (i32, String) {
    let mut stderr = Vec::new();
    let code = run(args, &mut stderr);
    (code, String::from_utf8(stderr).unwrap())
}
