//! `@deepseek-ai/dsh-spill-local` (packages/spill/spill-local/src/index.ts,
//! store.ts): the host-filesystem `spillStore`. Files land under
//! `<root>/session-<hash>/<12 hex>-<encoded name>` with an exclusive 0600
//! write below a 0700 session directory; the default root is a private
//! per-process `mkdtemp` directory under the OS temp dir. After activation
//! one best-effort startup sweep ([`super::cleanup`]) reclaims files older
//! than `cleanupPeriodDays`; it never delays activation, and the fiber's
//! asynchronous disposer awaits it.
use super::cleanup::{gather_sweep_roots, sweep_spill_roots, SweepRoot};
use super::{provide, SaveTextSpill, SpillRef, SpillStore, SpillStoreService};
use crate::leaf_modules::spill_store::{encode_segment, session_dir as leaf_session_dir};
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::fs::paths;
use serde_json::Value;
use std::io::Write;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};

/// `DEFAULT_ROOT_PREFIX`: shared by default-root creation and discovery.
pub const DEFAULT_ROOT_PREFIX: &str = "dsh-spill-";

/// The retrieval guidance of every local spill.
pub const RETRIEVAL_HINT: &str = "Use read with offset/limit, or grep this path to search within it.";

const MS_PER_DAY: f64 = 24.0 * 60.0 * 60.0 * 1000.0;

/// `os.tmpdir()`: `TMPDIR`/`TMP`/`TEMP` (else `/tmp`) without a trailing
/// separator on POSIX; `TEMP`/`TMP` (else `%SystemRoot%\temp`) without a
/// trailing `\` on Windows, in Node's order (not `GetTempPath`'s, which reads
/// `TMP` first).
pub fn node_tmpdir() -> String {
    crate::plugins::permissions::sandbox::tmpdir()
}

static DEFAULT_ROOT: OnceLock<Mutex<Option<String>>> = OnceLock::new();

/// `privateRoot()`: the lazily created private (0700) per-process root.
pub fn private_root() -> Result<String, String> {
    let mut root = DEFAULT_ROOT.get_or_init(Mutex::default).lock().unwrap();
    if let Some(root) = root.as_ref() {
        return Ok(root.clone());
    }
    let mut builder = tempfile::Builder::new();
    builder.prefix(DEFAULT_ROOT_PREFIX).rand_bytes(6);
    // `mkdtemp` creates the directory 0700 (narrowed further by the umask).
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(std::fs::Permissions::from_mode(0o700));
    }
    let created = builder
        .tempdir_in(node_tmpdir())
        .map_err(|error| format!("Error: {error}"))?
        .keep();
    let created = created.to_string_lossy().into_owned();
    *root = Some(created.clone());
    Ok(created)
}

/// `sessionDir(root, sessionId)`: `<root>/session-<12 hex of sha256(id)>`.
pub fn session_dir(root: &str, session_id: &str) -> String {
    let root: Vec<u16> = root.encode_utf16().collect();
    let id: Vec<u16> = session_id.encode_utf16().collect();
    String::from_utf16_lossy(&leaf_session_dir(&root, &id))
}

/// A written spill file: its path and UTF-8 byte length.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedText {
    pub path: String,
    pub bytes: u64,
}

fn random_hex(bytes: usize) -> String {
    let mut out = String::new();
    while out.len() < bytes * 2 {
        out.push_str(&uuid::Uuid::new_v4().simple().to_string());
    }
    out.truncate(bytes * 2);
    out
}

#[cfg(unix)]
fn create_dir_private(dir: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir)
}

/// `mkdir(dir, { recursive: true })` as Node does it on Windows: an existing
/// non-directory that is the target itself fails with EEXIST, one above the
/// target with ENOTDIR (`MKDirpSync`), where `create_dir_all` reports the
/// ancestor's EEXIST.
#[cfg(not(unix))]
fn create_dir_private(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir).map_err(|error| {
        if error.kind() == std::io::ErrorKind::AlreadyExists && under_a_non_directory(dir) {
            std::io::Error::from(std::io::ErrorKind::NotADirectory)
        } else {
            error
        }
    })
}

/// Whether `dir` is absent and its nearest existing ancestor is not a
/// directory (any other inspection failure keeps the original error).
#[cfg(not(unix))]
fn under_a_non_directory(dir: &Path) -> bool {
    use std::io::ErrorKind::{NotADirectory, NotFound};
    if !matches!(std::fs::symlink_metadata(dir), Err(e) if matches!(e.kind(), NotFound | NotADirectory)) {
        return false;
    }
    for ancestor in dir.ancestors().skip(1) {
        match std::fs::metadata(ancestor) {
            Ok(meta) => return !meta.is_dir(),
            Err(e) if matches!(e.kind(), NotFound | NotADirectory) => continue,
            Err(_) => return false,
        }
    }
    false
}

fn open_exclusive(path: &Path) -> std::io::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}

/// `saveTextFile`: write `content` to a fresh 0600 file below the private
/// session directory; the error is the failure's `String(error)`.
pub fn save_text_file(
    root: &str,
    session_id: &str,
    suggested_name: &str,
    content: &str,
) -> Result<SavedText, String> {
    let dir = session_dir(root, session_id);
    let name: Vec<u16> = suggested_name.encode_utf16().collect();
    let path = paths::join(&[&dir, &format!("{}-{}", random_hex(6), encode_segment(&name))]);
    let dir_path = Path::new(&dir);
    let file_path = Path::new(&path);
    let mut file = loop {
        create_dir_private(dir_path)
            .map_err(|error| super::cleanup::error_text(&error, "mkdir", dir_path))?;
        match open_exclusive(file_path) {
            Ok(file) => break file,
            // The session directory was pruned between mkdir and open.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(super::cleanup::error_text(&error, "open", file_path)),
        }
    };
    file.write_all(content.as_bytes())
        .map_err(|error| super::cleanup::error_text(&error, "write", file_path))?;
    Ok(SavedText {
        path,
        bytes: content.len() as u64,
    })
}

/// Resolved `Config` (schemastery applied the defaults).
#[derive(Clone, Debug, PartialEq)]
pub struct LocalConfig {
    pub root: Option<String>,
    pub cleanup_period_days: f64,
}

fn js_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Number(number) => {
            crate::plugins::fs::schema::js_number(number.as_f64().unwrap_or(f64::NAN))
        }
        other => other.to_string(),
    }
}

impl LocalConfig {
    /// `LocalSpillStore.Config`: `root: string`, `cleanupPeriodDays:
    /// number, step 1, min 0, default 30`.
    pub fn parse(config: &Value) -> Result<Self, String> {
        let empty = Value::Object(Default::default());
        let config = if config.is_null() { &empty } else { config };
        if !config.is_object() {
            return Err(format!("expected object but got {}", js_text(config)));
        }
        let root = match config.get("root") {
            None | Some(Value::Null) => None,
            Some(Value::String(root)) => Some(root.clone()),
            Some(other) => return Err(format!("$.root expected string but got {}", js_text(other))),
        };
        let days = match config.get("cleanupPeriodDays") {
            None | Some(Value::Null) => 30.0,
            Some(Value::Number(number)) => {
                let days = number.as_f64().unwrap_or(f64::NAN);
                if days.fract() != 0.0 {
                    return Err(format!(
                        "$.cleanupPeriodDays expected number multiple of 1 but got {}",
                        js_text(&Value::Number(number.clone()))
                    ));
                }
                if days < 0.0 {
                    return Err(format!(
                        "$.cleanupPeriodDays expected number >= 0 but got {}",
                        js_text(&Value::Number(number.clone()))
                    ));
                }
                days
            }
            Some(other) => {
                return Err(format!(
                    "$.cleanupPeriodDays expected number but got {}",
                    js_text(other)
                ))
            }
        };
        Ok(Self {
            root,
            cleanup_period_days: days,
        })
    }
}

/// Root gathering of the startup sweep (`gatherRoots`): a test seam.
pub type GatherRoots = Arc<dyn Fn(&Path, &(dyn Fn(&str) + Sync)) -> Vec<SweepRoot> + Send + Sync>;

/// The sweep's test seams (`defaultRootsBase()` and `gatherRoots()`).
#[derive(Clone, Default)]
pub struct SweepSeams {
    /// Directory scanned for prior default roots; the OS temp dir when unset.
    pub defaults_base: Option<String>,
    /// Replaces root gathering entirely.
    pub gather: Option<GatherRoots>,
}

/// `LocalSpillStore`.
pub struct LocalSpillStore {
    /// Resolved absolute root, fixed at construction.
    pub root: String,
    pub config: LocalConfig,
}

impl LocalSpillStore {
    pub fn new(config: LocalConfig) -> Result<Self, String> {
        let root = match &config.root {
            Some(root) => paths::resolve(&[root]),
            None => private_root()?,
        };
        Ok(Self { root, config })
    }
}

/// Run blocking file work off the async executor when one is running.
async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    match tokio::runtime::Handle::try_current() {
        Ok(_) => tokio::task::spawn_blocking(work)
            .await
            .expect("blocking spill task panicked"),
        Err(_) => work(),
    }
}

impl SpillStore for LocalSpillStore {
    fn save_text(&self, input: SaveTextSpill) -> BoxFuture<'static, Result<SpillRef, String>> {
        let root = self.root.clone();
        Box::pin(async move {
            let saved = blocking(move || {
                save_text_file(
                    &root,
                    &input.owner.session_id,
                    &input.suggested_name,
                    &input.content,
                )
            })
            .await?;
            Ok(SpillRef {
                locator: saved.path,
                bytes: saved.bytes,
                retrieval_hint: RETRIEVAL_HINT.to_owned(),
            })
        })
    }
}

/// The one-shot startup sweep of `store` at `now - cleanupPeriodDays`.
pub fn run_cleanup(root: &str, days: f64, seams: &SweepSeams, warn: &(dyn Fn(&str) + Sync)) {
    let cutoff = crate::plugins::now_ms() as f64 - days * MS_PER_DAY;
    let roots = match &seams.gather {
        Some(gather) => gather(Path::new(root), warn),
        None => {
            let base = seams.defaults_base.clone().unwrap_or_else(node_tmpdir);
            gather_sweep_roots(Path::new(root), warn, Path::new(&base))
        }
    };
    sweep_spill_roots(&roots, cutoff, warn);
}

/// Mount the store on `ctx` with the given sweep seams; returns the store.
pub fn mount(ctx: &Context, config: &Value, seams: SweepSeams) -> Result<Arc<LocalSpillStore>, String> {
    let config = LocalConfig::parse(config)?;
    let store = Arc::new(LocalSpillStore::new(config)?);
    let service: SpillStoreService = store.clone();
    provide(ctx, service)?;
    // The sweep starts now without delaying activation; the asynchronous
    // disposer awaits the same run, so unloading reaches quiescence.
    let sweep = (store.config.cleanup_period_days > 0.0).then(|| {
        let root = store.root.clone();
        let days = store.config.cleanup_period_days;
        let warner = ctx.clone();
        std::thread::spawn(move || {
            let warn = move |message: &str| warner.warn(message);
            run_cleanup(&root, days, &seams, &warn);
        })
    });
    ctx.effect_async(move || {
        Box::pin(async move {
            if let Some(sweep) = sweep {
                let _ = blocking(move || sweep.join()).await;
            }
        })
    })?;
    Ok(store)
}

/// `apply` of `@deepseek-ai/dsh-spill-local`.
pub fn apply(ctx: &Context, config: Value) -> Result<(), String> {
    mount(ctx, &config, SweepSeams::default()).map(drop)
}
