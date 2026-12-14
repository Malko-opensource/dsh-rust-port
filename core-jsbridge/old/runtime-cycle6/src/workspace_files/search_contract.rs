// Generated from the workspace search endpoint, packaged ripgrep and local child environment.
pub const MAX_RESULTS: f64 = 512.0;
pub const MAX_ENTRIES: f64 = 100000.0;
pub const GRACE_MS: f64 = 3000.0;
pub const TIMEOUT_MS: f64 = 30000.0;
pub const STDERR_MAX_BYTES: f64 = 65536.0;
pub const ARGS: &[&str] = &["--no-config", "--files", "--sort=path", "--null", "--path-separator=/"];
pub const VCS: &[&str] = &[".git", ".svn", ".hg", ".bzr", ".jj", ".sl"];
pub const SCRUB: &[&str] = &["KEY", "PASSWORD", "SECRET", "TOKEN"];
pub const PRIVATE_ENV: &str = "DSH_";
pub const EMPTY_QUERY: &str = "query must not be blank";
pub const NO_PROVIDER: &str = "Workspace file search requires a subprocess provider";
pub const TIMEOUT: &str = "Workspace file search timed out; narrow the workspace or increase search.timeoutMs";
pub const LAUNCH_PREFIX: &str = "Could not launch or read workspace file search: ";
pub const LAUNCH_SUFFIX: &str = "; the subprocess provider must be able to execute the packaged ripgrep binary";
pub const EXIT_MESSAGE: &[&str; 3] = &["Workspace file search exited with code ", " and signal ", "; check the subprocess provider"];
#[cfg(windows)]
pub fn spawn_errno(code: i32) -> (&'static str, bool) { match code {
    2 => ("ENOENT", true),
    3 => ("ENOENT", true),
    267 => ("ENOENT", true),
    5 => ("EPERM", false),
    193 => ("EFTYPE", false),
    740 => ("EACCES", true),
    _ => ("UNKNOWN", false),
} }
pub const ACCEPTED_EXITS: &[i64] = &[0, 1, 2];
