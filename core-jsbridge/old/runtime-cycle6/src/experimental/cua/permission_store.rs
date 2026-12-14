//! `src/permission-store.ts`: the application-consent state and its process-local
//! store. The state schema (`state`, with the stored-key identity refinement),
//! legacy import, the profile-scoped names and both store paths: process-local
//! without a profile, and domain storage under a profile file lock with
//! per-application leases. The host supplies `storageDomain` and `withFileLock`
//! through [`PermissionStorage`] and [`ProfileLocks`].

use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, OnceLock, RwLock};
use std::time::Duration;

use regex::Regex;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use super::abort::AbortSignal;
use super::application_identity::ApplicationGrant;
use super::native_error::NativeError;
use super::schema::{z, Issue, NumCheck, Schema, StrCheck};

fn application_id() -> Schema {
    static HEX: OnceLock<Regex> = OnceLock::new();
    let regex = HEX
        .get_or_init(|| Regex::new("^[a-f0-9]{64}$").expect("regex"))
        .clone();
    Schema::Str(vec![StrCheck::Regex(regex, "/^[a-f0-9]{64}$/".into())])
}

fn revision() -> Schema {
    z::num(vec![NumCheck::Int, NumCheck::Gt(0.0, true)])
}

fn identity() -> Schema {
    z::object(vec![
        ("id", application_id()),
        ("name", z::string()),
        ("executablePath", z::optional(z::min1())),
        ("iconPath", z::optional(z::min1())),
    ])
}

/// `superRefine`: one issue per application whose saved or session identity names another key.
fn mismatched(value: &Value) -> Vec<String> {
    let Some(applications) = value["applications"].as_object() else {
        return Vec::new();
    };
    applications
        .iter()
        .filter(|(id, app)| {
            app.get("always")
                .is_some_and(|always| always["id"] != id.as_str())
                || app["sessions"].as_object().is_some_and(|sessions| {
                    sessions
                        .values()
                        .any(|s| s["identity"]["id"] != id.as_str())
                })
        })
        .map(|_| "Application identity does not match its stored key".to_owned())
        .collect()
}

/// The validated authoritative state schema (`state`).
pub fn state_schema() -> Schema {
    let session = z::object(vec![
        ("identity", identity()),
        ("decision", z::enumeration(&["allow", "deny", "ask"])),
        ("revision", revision()),
    ]);
    let attributes = z::record(z::min1(), z::array(z::min1()));
    let application = z::object(vec![
        ("attributes", z::optional(attributes)),
        ("revoked", revision()),
        ("always", z::optional(identity())),
        ("sessions", z::record(z::string(), session)),
    ]);
    Schema::SuperRefine(
        Box::new(z::object(vec![
            ("migrated", z::boolean()),
            ("applications", z::record(application_id(), application)),
        ])),
        mismatched,
    )
}

/// The grant as stored JSON (optional paths omitted).
pub fn grant_json(grant: &ApplicationGrant) -> Value {
    let mut out = Map::new();
    out.insert("id".into(), grant.id.clone().into());
    out.insert("name".into(), grant.name.clone().into());
    if let Some(path) = &grant.executable_path {
        out.insert("executablePath".into(), path.clone().into());
    }
    if let Some(path) = &grant.icon_path {
        out.insert("iconPath".into(), path.clone().into());
    }
    Value::Object(out)
}

/// `importLegacy`: one always-grant per legacy grant, marked migrated.
pub fn import_legacy(legacy: &[ApplicationGrant]) -> Value {
    let applications: Map<String, Value> = legacy
        .iter()
        .map(|grant| {
            (
                grant.id.clone(),
                json!({"revoked": 0, "always": grant_json(grant), "sessions": {}}),
            )
        })
        .collect();
    json!({"migrated": true, "applications": applications})
}

/// Domain name for a resolved profile directory: `cua_permissions_<sha256(directory)>`.
pub fn domain_name(real_directory: &str) -> String {
    let digest: String = Sha256::digest(real_directory.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("cua_permissions_{digest}")
}

/// Profile lock file names: the state lock and one per-application lease.
pub const STATE_LOCK: &str = "cua-permissions";
pub fn application_lock(id: &str) -> String {
    format!("cua-application-{id}")
}

/// One locked operation's view (`PermissionTransaction`). `state` is the snapshot read
/// at admission; `save` resolves only after the write is durable.
pub struct PermissionTransaction<'a> {
    state: Value,
    write: &'a mut dyn FnMut(&Value) -> Result<(), NativeError>,
}

impl PermissionTransaction<'_> {
    pub fn state(&self) -> &Value {
        &self.state
    }

    /// `save(next)`.
    ///
    /// # Errors
    /// The storage write's failure.
    pub fn save(&mut self, next: Value) -> Result<(), NativeError> {
        (self.write)(&next)
    }
}

/// `realpath(path)` as Node spells it: on Windows libuv strips the extended-length
/// prefix (`\\?\C:\p` is `C:\p`, `\\?\UNC\s\x` is `\\s\x`), which
/// `std::fs::canonicalize` keeps. The consent domain hashes this text.
fn node_realpath(path: &Path) -> Result<PathBuf, NativeError> {
    let resolved = std::fs::canonicalize(path).map_err(|error| plain_error(&error.to_string()))?;
    Ok(PathBuf::from(node_path_spelling(
        &resolved.to_string_lossy(),
    )))
}

/// libuv's `fs__realpath_handle` prefix handling for a resolved Windows path.
pub fn node_path_spelling(resolved: &str) -> String {
    if let Some(rest) = resolved.strip_prefix("\\\\?\\UNC\\") {
        format!("\\\\{rest}")
    } else if let Some(rest) = resolved.strip_prefix("\\\\?\\") {
        rest.to_owned()
    } else {
        resolved.to_owned()
    }
}

/// The plain `Error` the original throws for configuration and storage failures.
pub fn plain_error(message: &str) -> NativeError {
    NativeError {
        code: "Error".into(),
        message: message.into(),
    }
}

/// `withFileLock` from `@deepseek-ai/dsh-atomic-write`, supplied by the host.
pub trait ProfileLocks: Send + Sync {
    /// Hold an exclusive lock at `path` until the returned guard drops, waiting at most
    /// `wait` and stopping when `signal` aborts.
    ///
    /// # Errors
    /// Contention past `wait`, the abort reason, or an I/O failure.
    fn lock(
        &self,
        path: &Path,
        signal: &AbortSignal,
        wait: Duration,
    ) -> Result<Box<dyn Send>, NativeError>;
}

/// The host's `storageDomain` global value for one domain (`defineDomain` with a global schema).
pub trait PermissionStorage: Send + Sync {
    /// The stored global value, or `None` before the first write.
    ///
    /// # Errors
    /// Storage failures.
    fn read(&self, domain: &str) -> Result<Option<Value>, NativeError>;
    /// Durably replace the global value.
    ///
    /// # Errors
    /// Storage failures.
    fn write(&self, domain: &str, value: &Value) -> Result<(), NativeError>;
}

/// The profile the store belongs to (`profileContext.dir`) and its lock service.
#[derive(Clone)]
pub struct ProfileStore {
    pub directory: PathBuf,
    pub locks: Arc<dyn ProfileLocks>,
}

#[derive(Default)]
struct Pending {
    count: Mutex<usize>,
    settled: Condvar,
}

struct Admitted<'a>(&'a Pending);

impl Drop for Admitted<'_> {
    fn drop(&mut self) {
        let mut count = self.0.count.lock().expect("pending lock");
        *count -= 1;
        self.0.settled.notify_all();
    }
}

/// `CuaPermissionStore`: fresh state under a profile lock for every decision and native
/// operation. Without a profile, only process-local session decisions are writable,
/// serialized in call order. A profile requires domain storage.
pub struct CuaPermissionStore {
    profile: Option<ProfileStore>,
    storage: RwLock<Option<Arc<dyn PermissionStorage>>>,
    legacy: Vec<ApplicationGrant>,
    wait: Duration,
    memory: Mutex<Value>,
    pending: Pending,
    #[cfg(test)]
    capability: Mutex<Option<bool>>,
}

impl CuaPermissionStore {
    /// `new CuaPermissionStore(ctx, legacy, waitMs)`; `storage` is the context's
    /// `storageDomain`, which may also appear or disappear later ([`Self::set_storage`]).
    pub fn new(
        profile: Option<ProfileStore>,
        storage: Option<Arc<dyn PermissionStorage>>,
        legacy: &[ApplicationGrant],
        wait: Duration,
    ) -> Self {
        Self {
            profile,
            storage: RwLock::new(storage),
            legacy: legacy.to_vec(),
            wait,
            memory: Mutex::new(import_legacy(legacy)),
            pending: Pending::default(),
            #[cfg(test)]
            capability: Mutex::new(None),
        }
    }

    /// The store without a profile.
    pub fn memory(legacy: &[ApplicationGrant]) -> Self {
        Self::new(None, None, legacy, Duration::from_secs(1))
    }

    /// Replace the context's `storageDomain` service.
    pub fn set_storage(&self, storage: Option<Arc<dyn PermissionStorage>>) {
        *self.storage.write().expect("storage lock") = storage;
    }

    /// Test hook standing in for the original fixture's `persistent` getter spy.
    #[cfg(test)]
    pub fn set_persistent_for_test(&self, value: Option<bool>) {
        *self.capability.lock().unwrap() = value;
    }

    /// Whether this composition can retain application and session grants across restarts.
    pub fn persistent(&self) -> bool {
        #[cfg(test)]
        if let Some(value) = *self.capability.lock().unwrap() {
            return value;
        }
        self.profile.is_some() && self.storage.read().expect("storage lock").is_some()
    }

    fn admit(&self) -> Admitted<'_> {
        *self.pending.count.lock().expect("pending lock") += 1;
        Admitted(&self.pending)
    }

    /// `withState`: serialize a read, write, or authorized dispatch against all other users
    /// of this profile. `signal` cancels the wait; admitted operations own their cancellation.
    ///
    /// # Errors
    /// The abort reason, lock and storage failures, a profile without `storageDomain`,
    /// or the operation's own error.
    pub fn with_state<T>(
        &self,
        signal: &AbortSignal,
        operation: impl FnOnce(&mut PermissionTransaction<'_>) -> Result<T, NativeError>,
    ) -> Result<T, NativeError> {
        let _admitted = self.admit();
        let Some(profile) = &self.profile else {
            let mut memory = self
                .memory
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            signal.throw_if_aborted()?;
            let state = memory.clone();
            let mut write = |next: &Value| {
                *memory = next.clone();
                Ok(())
            };
            return operation(&mut PermissionTransaction {
                state,
                write: &mut write,
            });
        };
        let storage = self
            .storage
            .read()
            .expect("storage lock")
            .clone()
            .ok_or_else(|| plain_error("Profile application permissions require storageDomain"))?;
        let directory = node_realpath(&profile.directory)?;
        let name = domain_name(&directory.to_string_lossy());
        let _lock = profile
            .locks
            .lock(&directory.join(STATE_LOCK), signal, self.wait)?;
        let mut state = match storage.read(&name)? {
            Some(stored) => validate_state(&stored).map_err(|issues| {
                plain_error(&format!(
                    "invalid-record: {}",
                    issues
                        .iter()
                        .map(Issue::message)
                        .collect::<Vec<_>>()
                        .join("; ")
                ))
            })?,
            None => json!({"migrated": false, "applications": {}}),
        };
        if state["migrated"] != true {
            state = import_legacy(&self.legacy);
            storage.write(&name, &state)?;
        }
        let mut write = |next: &Value| storage.write(&name, next);
        operation(&mut PermissionTransaction {
            state,
            write: &mut write,
        })
    }

    /// `withApplication`: coordinate native dispatch and whole-application revocation
    /// without blocking other applications.
    ///
    /// # Errors
    /// The abort reason, lease failures, or the operation's error.
    pub fn with_application<T>(
        &self,
        id: &str,
        signal: &AbortSignal,
        operation: impl FnOnce() -> Result<T, NativeError>,
    ) -> Result<T, NativeError> {
        let _admitted = self.admit();
        signal.throw_if_aborted()?;
        let Some(profile) = &self.profile else {
            return operation();
        };
        let directory = node_realpath(&profile.directory)?;
        let _lease =
            profile
                .locks
                .lock(&directory.join(application_lock(id)), signal, self.wait)?;
        operation()
    }

    /// `drain`: join accepted operations before withdrawing this provider.
    pub fn drain(&self) {
        let mut count = self.pending.count.lock().expect("pending lock");
        while *count > 0 {
            count = self.pending.settled.wait(count).expect("pending lock");
        }
    }
}

/// Validate stored state read back from the domain.
///
/// # Errors
/// zod's issues (the storage layer reports them as `invalid-record`).
pub fn validate_state(value: &Value) -> Result<Value, Vec<Issue>> {
    state_schema().parse(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grant() -> ApplicationGrant {
        ApplicationGrant {
            id: "a".repeat(64),
            name: "Fixture".into(),
            executable_path: Some("/fixture/app".into()),
            icon_path: None,
        }
    }

    // tests/permission-store.spec.ts: legacy import, temporary decisions without a
    // profile, and identity-mismatched data rejected.
    #[test]
    fn imports_validates_and_keeps_temporary_decisions() {
        let id = "a".repeat(64);
        let imported = import_legacy(&[grant()]);
        assert_eq!(
            imported["applications"][&id]["always"],
            json!({"id": id, "name": "Fixture", "executablePath": "/fixture/app"})
        );
        assert!(validate_state(&imported).is_ok());
        let store = CuaPermissionStore::memory(&[]);
        assert!(!store.persistent());
        let session = json!({"identity": grant_json(&grant()), "decision": "allow", "revision": 1});
        let live = AbortSignal::never();
        store
            .with_state(&live, |t| {
                t.save(json!({"migrated": true, "applications": {&id: {"revoked": 0, "sessions": {"conversation": session}}}}))
            })
            .unwrap();
        let decision = store
            .with_state(&live, |t| {
                Ok(t.state()["applications"][&id]["sessions"]["conversation"]["decision"].clone())
            })
            .unwrap();
        assert_eq!(decision, "allow");
        let aborted = super::super::abort::AbortController::new();
        aborted.abort(super::super::abort::abort_error());
        assert!(store.with_state(&aborted.signal(), |_| Ok(())).is_err());

        let mut altered = imported.clone();
        altered["applications"][&id]["always"]["id"] = "b".repeat(64).into();
        let issues = validate_state(&altered).unwrap_err();
        assert_eq!(issues.len(), 1);
        let other = "c".repeat(64);
        altered["applications"][&other] =
            json!({"revoked": 0, "always": grant_json(&grant()), "sessions": {}});
        assert_eq!(
            validate_state(&altered).unwrap_err().len(),
            2,
            "one issue per application"
        );
        assert_eq!(
            issues[0].message(),
            "Application identity does not match its stored key"
        );
        let bad_key =
            json!({"migrated": true, "applications": {"x": {"revoked": -1, "sessions": {}}}});
        assert!(validate_state(&bad_key).is_err());
        assert_eq!(domain_name("/p").len(), "cua_permissions_".len() + 64);
        // Node/libuv spelling of resolved Windows paths (Codex b3).
        assert_eq!(node_path_spelling(r"\\?\C:\Users\p"), r"C:\Users\p");
        assert_eq!(
            node_path_spelling(r"\\?\UNC\server\share\p"),
            r"\\server\share\p"
        );
        assert_eq!(node_path_spelling("/home/p"), "/home/p");
    }
}
