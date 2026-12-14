//! Platform-profile builders for the local sandbox provider
//! (packages/sandbox/sandbox-local/src/profiles.ts) and the Landlock
//! launcher's grant arguments (`grantArgs` of
//! `@deepseek-ai/node-addon-system/landlock-run`).
use crate::plugins::permissions::sandbox::{
    workspace_writable_roots, writable_roots, SandboxError, SandboxExecutionPolicy, SandboxMode,
};

/// The launcher binary's file name (`LAUNCHER_BIN`).
pub const LAUNCHER_BIN: &str = "landlock-run";
/// The launcher's own failure exit (`LAUNCHER_FAILURE_EXIT`).
pub const LAUNCHER_FAILURE_EXIT: i32 = 125;

/// `grantArgs`: `--ro <root>` for each read-only root, then `--rw <root>`.
pub fn landlock_grant_args(read_only: &[String], read_write: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for root in read_only {
        out.extend(["--ro".to_owned(), root.clone()]);
    }
    for root in read_write {
        out.extend(["--rw".to_owned(), root.clone()]);
    }
    out
}

/// `bwrapProfileArgs`.
pub fn bwrap_profile_args(policy: &SandboxExecutionPolicy) -> Result<Vec<String>, SandboxError> {
    let mut args: Vec<String> = ["--ro-bind", "/", "/", "--dev", "/dev", "--unshare-pid", "--proc", "/proc", "--die-with-parent"]
        .map(str::to_owned)
        .to_vec();
    if policy.mode == SandboxMode::WorkspaceWrite {
        args.extend(["--tmpfs".to_owned(), "/tmp".to_owned()]);
        for root in workspace_writable_roots(policy)? {
            args.extend(["--bind".to_owned(), root.clone(), root]);
        }
    }
    Ok(args)
}

/// `landlockProfileArgs`.
pub fn landlock_profile_args(policy: &SandboxExecutionPolicy) -> Result<Vec<String>, SandboxError> {
    let mut read_write = vec!["/dev/null".to_owned()];
    if policy.mode == SandboxMode::WorkspaceWrite {
        read_write.push("/tmp".to_owned());
        read_write.extend(workspace_writable_roots(policy)?);
    }
    Ok(landlock_grant_args(&["/".to_owned()], &read_write))
}

/// Quote one path as an SBPL string literal (`sbplString`).
pub(super) fn sbpl_string(path: &str) -> String {
    format!("\"{}\"", path.replace('\\', "\\\\").replace('"', "\\\""))
}

/// `seatbeltProfileArgs`: `-p <SBPL>`; writes are denied except `/dev/null`
/// and, under workspace-write, the shared writable roots.
pub fn seatbelt_profile_args(policy: &SandboxExecutionPolicy) -> Result<Vec<String>, SandboxError> {
    let mut forms = vec![
        "(version 1)".to_owned(),
        "(allow default)".to_owned(),
        "(deny file-write*)".to_owned(),
        format!("(allow file-write* (literal {}))", sbpl_string("/dev/null")),
    ];
    let roots = writable_roots(policy)?;
    if !roots.is_empty() {
        let subpaths: Vec<String> = roots.iter().map(|root| format!("(subpath {})", sbpl_string(root))).collect();
        forms.push(format!("(allow file-write* {})", subpaths.join(" ")));
    }
    Ok(vec!["-p".to_owned(), forms.join(" ")])
}
