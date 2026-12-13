//! `@deepseek-ai/dsh-session-persistence-jsonl`: the `sessionPersistence`
//! service over the reused JSONL store (`session_files::SessionStore`:
//! generation files, leases, migration and torn-tail repair) and its live
//! writers (`sqlite_sessions::LiveSqliteSessions`, whose JSONL backend
//! publishes generations without clobbering and surfaces write failures on
//! the next barrier).
use super::FnPlugin;
use crate::plugin_host::fiber::Plugin;
use crate::plugin_host::{Context, ServiceBridge};
use crate::session_files::{Encoding, Header, SessionStore};
use crate::sqlite_sessions::{BufferedSessionEvents, LiveSqliteSessions};
use crate::wire::WireText;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;

pub struct SessionPersistence {
    pub store: Arc<SessionStore>,
    /// The process's one live writer registry (ask 26): every Session this
    /// service creates or opens is bound here, so other services (the
    /// session host's follow/query, permissions' session log) share it
    /// through `persistence.live.clone()` instead of keeping their own.
    pub live: Arc<LiveSqliteSessions>,
    /// Owners that must finish with their writers before the store closes
    /// (the agent loop: its turns flush and append `turn/end`).
    holds: tokio::sync::watch::Sender<usize>,
}

/// Keeps the store open until dropped (`SessionPersistence::hold`).
pub struct PersistenceHold(tokio::sync::watch::Sender<usize>);

impl Drop for PersistenceHold {
    fn drop(&mut self) {
        self.0.send_modify(|count| *count -= 1);
    }
}

impl SessionPersistence {
    pub fn new(store: Arc<SessionStore>, live: Arc<LiveSqliteSessions>) -> Self {
        Self {
            store,
            live,
            holds: tokio::sync::watch::channel(0).0,
        }
    }

    /// Delay closing the live writers on unload until the hold drops, as
    /// the original disposes the agent loop before session persistence.
    pub fn hold(&self) -> PersistenceHold {
        self.holds.send_modify(|count| *count += 1);
        PersistenceHold(self.holds.clone())
    }

    /// Materialize a new Session; an existing id is refused by the store.
    pub fn create(&self, header: &Header) -> Result<Arc<BufferedSessionEvents>, String> {
        crate::debug_assert_host_thread!();
        self.live
            .create(header, None)?
            .ok_or_else(|| "session persistence cannot create JSONL sessions".to_owned())
    }

    /// Materialize a new Session whose first `inherited` events are a
    /// fork-inherited prefix (`inheritedEventCount`).
    pub fn create_inherited(
        &self,
        header: &Header,
        inherited: Option<u64>,
    ) -> Result<Arc<BufferedSessionEvents>, String> {
        self.live
            .create(header, inherited)?
            .ok_or_else(|| "session persistence cannot create JSONL sessions".to_owned())
    }

    /// Materialize a forked Session from its parent's cut and constructor
    /// log (`parentSource`).
    pub fn fork_inherited(
        &self,
        header: &Header,
        inherited: Option<u64>,
        source: crate::sqlite_sessions::ForkSource<'_>,
    ) -> Result<Arc<BufferedSessionEvents>, String> {
        self.live
            .fork(header, inherited, source)?
            .ok_or_else(|| "session persistence cannot fork JSONL sessions".to_owned())
    }

    /// Open a stored Session for writing, migrating older formats.
    pub fn open(&self, id: &str) -> Result<Arc<BufferedSessionEvents>, String> {
        crate::debug_assert_host_thread!();
        let id = WireText::from(id);
        let header = self.store.header_for_id(&id)?.ok_or_else(|| {
            format!(
                "session \"{}\" was not found",
                String::from_utf16_lossy(&id.0)
            )
        })?;
        self.live
            .open(&header)?
            .ok_or_else(|| "session persistence cannot open JSONL sessions".to_owned())
    }

    /// `SessionPersistence.stat` (ask 8): the stored Session's
    /// `{header, formatStatus, revision, sizeBytes, location}`, or `None`
    /// when no log is stored under `id`.
    pub fn stat(&self, id: &str) -> Result<Option<Value>, String> {
        crate::debug_assert_host_thread!();
        let id = WireText::from(id);
        let Some((_, path)) = self.store.find_jsonl(&id)? else {
            return Ok(None);
        };
        let Some(header) = self.store.header_for_id(&id)? else {
            return Ok(None);
        };
        let identity = match std::fs::metadata(&path) {
            Ok(identity) => identity,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.to_string()),
        };
        let revision = {
            use std::os::unix::fs::MetadataExt;
            let ns =
                |seconds: i64, nanos: i64| i128::from(seconds) * 1_000_000_000 + i128::from(nanos);
            let file = format!(
                "{}:{}:{}:{}:{}",
                identity.dev(),
                identity.ino(),
                identity.size(),
                ns(identity.mtime(), identity.mtime_nsec()),
                ns(identity.ctime(), identity.ctime_nsec()),
            );
            file
        };
        let format_status = if header.stored_version == crate::session_files::CURRENT {
            "current"
        } else {
            "migration-required"
        };
        Ok(Some(serde_json::json!({
            "header": header,
            "formatStatus": format_status,
            "revision": revision,
            "sizeBytes": identity.len(),
            "location": { "kind": "jsonl", "path": path.to_string_lossy() },
        })))
    }

    /// `open(id, 'read')` then `read(from, count)` (ask 8): the stored
    /// header and the durable events whose `seq` is in `[from, from+count)`.
    /// A live writer's buffered tail is not included; flush first.
    pub fn read_events(
        &self,
        id: &str,
        from: u64,
        count: u64,
    ) -> Result<(Value, Vec<Value>), String> {
        crate::debug_assert_host_thread!();
        let wire = WireText::from(id);
        let header = self
            .store
            .header_for_id(&wire)?
            .ok_or_else(|| format!("session \"{id}\" was not found"))?;
        let snapshot = self.store.read_history(&header)?;
        let end = from.saturating_add(count);
        let mut events = Vec::new();
        for row in snapshot.stored_range(0, snapshot.event_count())? {
            let event: Value = serde_json::from_str(&row).map_err(|error| error.to_string())?;
            match event.get("seq").and_then(Value::as_u64) {
                Some(seq) if seq >= from && seq < end => events.push(event),
                _ => {}
            }
        }
        let header = serde_json::to_value(&header).map_err(|error| error.to_string())?;
        Ok((header, events))
    }

    pub async fn dispose(&self, session: &Arc<BufferedSessionEvents>) -> Result<(), String> {
        crate::debug_assert_host_thread!();
        self.live.dispose(session).await
    }

    /// Close the exact writer but keep it bound: listeners of
    /// `agent/disposed` still read its final log. Pair with [`Self::release`].
    pub async fn close_writer(&self, session: &Arc<BufferedSessionEvents>) -> Result<(), String> {
        crate::debug_assert_host_thread!();
        self.live.close_writer(session).await
    }

    /// Unbind the exact writer (`session/disposed`) after [`Self::close_writer`].
    pub fn release(&self, session: &Arc<BufferedSessionEvents>) {
        crate::debug_assert_host_thread!();
        self.live.release(session)
    }

    /// `ctx.sessions.get(id) !== undefined`: whether a live writer is bound
    /// under `id` (a Session an Agent holds, until `session/disposed`).
    pub fn is_live(&self, id: &str) -> bool {
        crate::debug_assert_host_thread!();
        self.live.bound(&WireText::from(id)).is_some()
    }
}

struct Opaque;
impl ServiceBridge for Opaque {}

fn apply(ctx: &Context, config: Value) -> Result<(), String> {
    let root = config
        .get("root")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .unwrap_or_else(|| ctx.facts().home.join("sessions"));
    let encoding = match config.get("compression").and_then(Value::as_str) {
        None | Some("zstd") => Encoding::Zstd,
        Some("none") => Encoding::Plain,
        Some(other) => {
            return Err(format!(
                "compression must be \"zstd\" or \"none\", not {other:?}"
            ))
        }
    };
    let store = Arc::new(SessionStore {
        root,
        encoding,
        cache: None,
    });
    let live = Arc::new(LiveSqliteSessions::new(store.clone()));
    provide(ctx, Arc::new(SessionPersistence::new(store, live)))
}

/// Provide `persistence` as this package's `sessionPersistence` service:
/// its writers close with the providing plugin. The desktop's plugin-host
/// root provides the store its Host already reads (`desktop_root`), so the
/// process keeps one live writer registry (ask 26).
pub fn provide(ctx: &Context, persistence: Arc<SessionPersistence>) -> Result<(), String> {
    ctx.provide(
        "sessionPersistence",
        persistence.clone(),
        Some(Arc::new(Opaque)),
    )?;
    // Writers close with the plugin: their final generation is published on
    // close, and root disposal joins the close.
    ctx.effect_async(move || {
        Box::pin(async move {
            let mut holds = persistence.holds.subscribe();
            let _ = holds.wait_for(|count| *count == 0).await;
            if let Err(error) = persistence.live.close().await {
                eprintln!("dsh: session persistence: {error}");
            }
        })
    })?;
    Ok(())
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-session-persistence-jsonl").then(|| {
        Arc::new(FnPlugin {
            name: "@deepseek-ai/dsh-session-persistence-jsonl",
            inject: &[],
            apply,
        }) as Arc<dyn Plugin>
    })
}
