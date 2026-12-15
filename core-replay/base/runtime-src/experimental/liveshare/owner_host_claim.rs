//! Port of `src/host/owner-host-claim.ts`: one running host's claim on a LiveShare owner state
//! directory. The holder restores, registers and mutates the shares; every other host reads them
//! without publishing anything. The claim is advisory, has no expiry, and a record left by a process
//! that is gone (or naming this process) is reclaimed.

use std::io::Write;
use std::path::{Path, PathBuf};

use super::base64_url::base64_url;
use super::random::random_bytes;
use crate::experimental::liveshare_protocol::js_json;

/// Base name of the claim file inside the owner state directory.
pub const OWNER_HOST_CLAIM_FILENAME: &str = "owner-host.json";

/// How claiming failed.
#[derive(Debug)]
pub enum OwnerHostClaimError {
    /// `OwnerHostClaimHeldError`: another running host already owns the directory.
    Held { holder_pid: f64 },
    /// A filesystem failure the original lets surface.
    Io(std::io::Error),
}

impl std::fmt::Display for OwnerHostClaimError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Held { holder_pid } => write!(
                f,
                "the LiveShare owner state is held by dsh pid {}",
                crate::scalar_ops::number_text(*holder_pid)
            ),
            Self::Io(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for OwnerHostClaimError {}

impl OwnerHostClaimError {
    /// The error's `name`.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Held { .. } => "OwnerHostClaimHeldError",
            Self::Io(_) => "Error",
        }
    }
}

impl From<std::io::Error> for OwnerHostClaimError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

/// One held claim, released by the host that took it.
#[derive(Debug)]
pub struct OwnerHostClaim {
    path: PathBuf,
    /// Record this claim carries, which names the holder that took it.
    pub host_id: String,
}

impl OwnerHostClaim {
    /// `release()`: remove the claim when the file still names this host. A removal error other
    /// than an already-absent file surfaces.
    pub fn release(&self) -> std::io::Result<()> {
        let Some(content) = read_claim(&self.path) else {
            return Ok(());
        };
        if names_host(&content, &self.host_id) {
            unlink_claim(&self.path)?;
        }
        Ok(())
    }

    /// `holds()`: whether the claim file still names this host.
    pub fn holds(&self) -> bool {
        read_claim(&self.path).is_some_and(|content| names_host(&content, &self.host_id))
    }
}

/// `ownerHostClaimPath(dir)`.
pub fn owner_host_claim_path(dir: &Path) -> PathBuf {
    dir.join(OWNER_HOST_CLAIM_FILENAME)
}

/// `claimOwnerHost(dir, { alive })`: the held claim, or the holder that blocks it. `alive`
/// defaults to [`process_alive`].
pub fn claim_owner_host(
    dir: &Path,
    alive: Option<&dyn Fn(f64) -> bool>,
) -> Result<OwnerHostClaim, OwnerHostClaimError> {
    claim_as(dir, alive, std::process::id())
}

fn claim_as(
    dir: &Path,
    alive: Option<&dyn Fn(f64) -> bool>,
    own_pid: u32,
) -> Result<OwnerHostClaim, OwnerHostClaimError> {
    let path = owner_host_claim_path(dir);
    create_private_dir(dir)?;
    let host_id = base64_url(&random_bytes(9));
    let record = format!(r#"{{"hostId":"{host_id}","pid":{own_pid}}}"#);
    let alive = alive.unwrap_or(&process_alive);
    for _ in 0..2 {
        if publish_claim(&path, &record, &host_id)? {
            return Ok(OwnerHostClaim { path, host_id });
        }
        let Some(current) = read_claim(&path) else {
            continue;
        };
        // An unreadable record states no holder to judge and is left alone.
        let holder = claim_pid_of(&current);
        if let Some(holder) = holder {
            if holder != f64::from(own_pid) && alive(holder) {
                return Err(OwnerHostClaimError::Held { holder_pid: holder });
            }
        }
        // Remove the judged record unless another host published one first. Both reads are
        // decoded text, so the comparison is between strings, as the original's `===`.
        if read_claim(&path).as_ref() == Some(&current) {
            unlink_claim(&path)?;
        }
    }
    let raced = read_claim(&path);
    Err(OwnerHostClaimError::Held {
        holder_pid: raced
            .and_then(|r| claim_pid_of(&r))
            .unwrap_or(f64::from(own_pid)),
    })
}

fn create_private_dir(dir: &Path) -> std::io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(dir)
}

/// Write the record beside the claim, then link it into place: a link publishes the whole file or
/// fails because the name exists.
fn publish_claim(path: &Path, record: &str, host_id: &str) -> std::io::Result<bool> {
    let mut staged = path.as_os_str().to_owned();
    staged.push(format!(".{host_id}.tmp"));
    let staged = PathBuf::from(staged);
    let write = || -> std::io::Result<()> {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        options.open(&staged)?.write_all(record.as_bytes())
    };
    // `writeFileSync` runs before the `try`, so a failed write leaves the staged file alone.
    write()?;
    let result = match std::fs::hard_link(&staged, path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
        Err(error) => Err(error),
    };
    // `finally { rmSync(staged, { force: true }) }`: a removal error replaces the result.
    unlink_claim(&staged)?;
    result
}

/// `readFileSync(path, 'utf8')`: malformed bytes decode to U+FFFD.
fn read_claim(path: &Path) -> Option<String> {
    std::fs::read(path)
        .ok()
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
}

fn parsed(content: &str) -> Option<js_json::PlainJson> {
    js_json::parse_plain(content)
}

fn names_host(content: &str, host_id: &str) -> bool {
    parsed(content).is_some_and(|v| v.is_object() && v["hostId"].as_str() == Some(host_id))
}

/// The positive safe-integer pid a record names.
fn claim_pid_of(content: &str) -> Option<f64> {
    let value = parsed(content)?;
    let pid = value.as_object()?.get("pid")?.as_f64()?;
    (pid.fract() == 0.0 && pid > 0.0 && pid <= 9_007_199_254_740_991.0).then_some(pid)
}

/// `rmSync(path, { force: true })`: a removal another host already made is not a failure; every
/// other removal error surfaces.
fn unlink_claim(path: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(path) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// `processAlive(pid)`: `process.kill(pid, 0)` succeeds or fails with `EPERM`. A pid that is not
/// a 32-bit integer makes `process.kill` throw a type error, which reads as not running.
pub fn process_alive(pid: f64) -> bool {
    if pid.fract() != 0.0 || pid <= 0.0 || pid > f64::from(i32::MAX) {
        return false;
    }
    !crate::atomic_write::exited(pid as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_live_holder_blocks_and_a_gone_holder_is_reclaimed() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("owner");
        let first = claim_as(&state, Some(&|_| true), 100).unwrap();
        assert!(first.holds());
        let held = claim_as(&state, Some(&|_| true), 200).unwrap_err();
        assert_eq!(
            held.to_string(),
            "the LiveShare owner state is held by dsh pid 100"
        );
        assert_eq!(held.name(), "OwnerHostClaimHeldError");
        // A record naming this process is reclaimed, and so is one whose process is gone.
        let second = claim_as(&state, Some(&|_| true), 100).unwrap();
        assert!(!first.holds());
        first.release().unwrap();
        assert!(second.holds());
        let third = claim_as(&state, Some(&|_| false), 300).unwrap();
        assert!(third.holds() && !second.holds());
        third.release().unwrap();
        assert!(!owner_host_claim_path(&state).exists());
    }

    // owner-host-claim.spec.ts: 'reclaims a record whose holder field cannot be read'.
    #[test]
    fn a_record_without_a_readable_holder_is_reclaimed() {
        for value in [
            "not json",
            "{}",
            r#"{"pid":"7"}"#,
            r#"{"pid":0}"#,
            r#"{"pid":-1}"#,
            r#"{"pid":1.5}"#,
            "[]",
        ] {
            let dir = tempfile::tempdir().unwrap();
            std::fs::write(owner_host_claim_path(dir.path()), value).unwrap();
            let claim = claim_as(dir.path(), Some(&|_| true), 7).unwrap();
            assert!(claim.holds(), "{value}");
            let names: Vec<_> = std::fs::read_dir(dir.path())
                .unwrap()
                .map(|e| e.unwrap().file_name())
                .collect();
            assert_eq!(names, [OWNER_HOST_CLAIM_FILENAME]);
        }
    }

    // 'leaves a record another host publishes after this call judged the earlier one'.
    #[test]
    fn a_record_published_after_the_verdict_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let path = owner_host_claim_path(dir.path());
        std::fs::write(&path, r#"{"hostId":"dead-host","pid":999999}"#).unwrap();
        let published = std::cell::Cell::new(false);
        let alive = |_: f64| {
            if published.get() {
                return true;
            }
            published.set(true);
            std::fs::write(&path, r#"{"hostId":"raced-host","pid":999999}"#).unwrap();
            false
        };
        let error = claim_as(dir.path(), Some(&alive), 7).unwrap_err();
        assert!(
            matches!(error, OwnerHostClaimError::Held { holder_pid } if holder_pid == 999_999.0)
        );
        assert!(std::fs::read_to_string(&path)
            .unwrap()
            .contains("raced-host"));
    }

    // 'release': a successor, a missing file, unparsable and non-record content are left alone.
    #[test]
    fn release_touches_only_its_own_record() {
        let dir = tempfile::tempdir().unwrap();
        let path = owner_host_claim_path(dir.path());
        for other in [
            r#"{"hostId":"successor-host","pid":4242}"#,
            "not json",
            "[]",
        ] {
            let claim = claim_as(dir.path(), Some(&|_| false), 7).unwrap();
            std::fs::write(&path, other).unwrap();
            assert!(!claim.holds());
            claim.release().unwrap();
            assert_eq!(std::fs::read_to_string(&path).unwrap(), other);
            std::fs::remove_file(&path).unwrap();
            claim.release().unwrap();
        }
        // A directory at the claim path refuses the claim.
        std::fs::create_dir(&path).unwrap();
        assert!(claim_as(dir.path(), None, 7).is_err());
    }

    #[test]
    fn liveness_follows_process_kill() {
        assert!(process_alive(f64::from(std::process::id())));
        assert!(!process_alive(2_147_483_648.0));
        assert!(!process_alive(1.5));
    }
}
