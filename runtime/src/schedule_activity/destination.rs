//! Resolve delivery destinations without creating a second writer for a Session.
use super::{
    field, insert, management::effective_target, DeliveryCandidate, Fields, PendingDelivery,
    RunError, ScheduleActivity, ScheduleTargets, Target,
};
use super::delivery::Holder;
use crate::{
    live_agents::{LiveAgent, QueuedReminder},
    schedule_calendar::{canonical_zone, load_zone, project_local},
    schedule_rrule::RRule,
    schedule_time::ScheduleInstant,
    session_files::{absolute, Header, SessionReader},
    session_inbox::{Inbox, InboxTarget},
    session_sql::SQLITE_SESSION_FORMAT_VERSION,
    session_title::normalize_title,
    sqlite_sessions::{BufferedSessionEvents, LiveSqliteSessions},
    wire::WireText,
    workspaces::{attach_session_at, path_units, session_is_archived, WorkspaceFile},
};
use std::sync::Arc;
use uuid::Uuid;
use Sink::{Agent, Binding};

enum Sink {
    Agent(Arc<LiveAgent>),
    Binding {
        writer: Arc<BufferedSessionEvents>,
        owned: Option<Arc<LiveSqliteSessions>>,
    },
}

pub(super) struct ResolvedDelivery {
    pub session: WireText,
    sink: Sink,
    workspace: Option<WorkspaceJoin>,
    wake: Option<Arc<dyn Fn(&WireText) + Send + Sync>>,
}

struct WorkspaceJoin {
    registry: WorkspaceFile,
    sessions: Arc<dyn SessionReader>,
    directory: WireText,
}

impl ResolvedDelivery {
    pub fn agent(&self) -> Option<&Arc<LiveAgent>> {
        match &self.sink {
            Agent(agent) => Some(agent),
            Binding { .. } => None,
        }
    }

    /// Who keeps a delivery to this destination busy: its `LiveAgent`, or
    /// the writer of a Session whose (spine) Agent the schedule wakes.
    pub(super) fn holder(&self) -> Option<Holder> {
        match &self.sink {
            Agent(agent) => Some(Holder::Live(Arc::downgrade(agent))),
            // A writer the schedule opened itself is released after the
            // delivery; only a Session's own (bound) writer is held.
            Binding { writer, owned: None } => self.wake.is_some().then(|| Holder::Spine(Arc::downgrade(writer))),
            Binding { owned: Some(_), .. } => None,
        }
    }

    pub fn queue(&self, text: &WireText) -> Result<QueuedReminder, RunError> {
        match &self.sink {
            Agent(agent) => agent.queue_schedule_reminder(text),
            Binding { writer, .. } => QueuedReminder::enqueue(writer.clone(), text),
        }
        .map_err(RunError::Storage)
    }

    /// After the reminder is durable: a Session written through its
    /// writer wakes its live (spine) Agent, as `flushInbox` runs a
    /// `LiveAgents` one.
    pub fn delivered(&self) {
        if let (Binding { .. }, Some(wake)) = (&self.sink, &self.wake) {
            wake(&self.session);
        }
    }

    fn name(&self, title: WireText) -> Result<(), String> {
        match &self.sink {
            Agent(agent) => agent.name_if_untitled(title),
            Binding { writer, .. } => writer.name_if_untitled(title),
        }
    }

    /// Newly reserved SQLite headers materialize with the first durable
    /// write. Publish workspace membership only after that write.
    pub async fn join_workspace(&self) {
        let Some(WorkspaceJoin {
            registry,
            sessions,
            directory,
        }) = &self.workspace
        else {
            return;
        };
        let (registry, sessions, directory, id) = (
            registry.clone(),
            sessions.clone(),
            directory.clone(),
            self.session.clone(),
        );
        let result = tokio::task::spawn_blocking(move || {
            let (header, _) = sessions
                .workspace_file_session(&id, false)?
                .ok_or("The durable Session header could not be read")?;
            attach_session_at(&registry, &directory, header.cwd.as_ref(), &id)
        })
        .await;
        match result {
            Ok(Ok(())) => {}
            Ok(Err(error)) => eprintln!("Schedule Session workspace attachment failed: {error}"),
            Err(error) => eprintln!("Schedule Session workspace attachment failed: {error}"),
        }
    }

    pub async fn finish(self) {
        if let Binding {
            writer,
            owned: Some(owners),
        } = self.sink
        {
            if let Err(error) = owners.dispose(&writer).await {
                eprintln!("Schedule Session writer cleanup failed: {error}");
            }
        }
    }
}

fn id_from_target(target: Target) -> (Option<WireText>, Option<super::CreateSpec>) {
    match target {
        Target::Session { session_id } => (Some(session_id), None),
        Target::NewOnce { session_id, create } => (session_id, Some(create)),
        Target::New { create } => (None, Some(create)),
    }
}

fn archived(targets: &ScheduleTargets, id: &WireText) -> Result<bool, RunError> {
    targets
        .workspaces
        .as_ref()
        .map(|file| session_is_archived(file, id))
        .transpose()
        .map(|archived| archived.unwrap_or(false))
        .map_err(RunError::Storage)
}

/// What [`binding`] needs from storage, read off the host thread: the
/// stored header of the destination (`None` when it has none).
struct StoredDestination {
    header: Result<Option<Header>, RunError>,
}

/// The storage reads of a destination (real I/O, off the host thread): an
/// archived Session refuses delivery; the stored header is kept for the host
/// stage, whose live checks come first.
fn stored_destination(targets: &ScheduleTargets, id: &WireText) -> Result<StoredDestination, RunError> {
    if archived(targets, id)? {
        return Err(RunError::Archived(id.clone()));
    }
    let header = targets
        .sessions
        .as_ref()
        .map_err(|error| RunError::Storage(error.clone()))
        .and_then(|sessions| sessions.workspace_file_session(id, false).map_err(RunError::Storage))
        .map(|stored| stored.map(|(header, _)| header));
    Ok(StoredDestination { header })
}

/// Resolve the destination's sink on the host thread: a live Agent, the
/// Session's bound writer, or a writer opened or created here (host state:
/// the live writer table).
fn binding(
    targets: &ScheduleTargets,
    id: WireText,
    create: Option<super::CreateSpec>,
    stored: StoredDestination,
) -> Result<ResolvedDelivery, RunError> {
    crate::debug_assert_host_thread!();
    if let Some(agent) = targets
        .agents
        .as_ref()
        .and_then(|agents| agents.schedule_agent(&id))
    {
        if targets
            .agents
            .as_ref()
            .and_then(|agents| agents.delegation_depth(&id))
            .is_some_and(|depth| depth != 0)
        {
            return Err(RunError::TargetUnavailable(
                "The target Session belongs to subagent routing.",
            ));
        }
        return Ok(ResolvedDelivery {
            session: id,
            sink: Agent(agent),
            workspace: None,
            wake: None,
        });
    }
    if targets
        .live_depth
        .as_ref()
        .and_then(|depth| depth(&id))
        .is_some_and(|depth| depth != 0)
    {
        return Err(RunError::TargetUnavailable(
            "The target Session belongs to subagent routing.",
        ));
    }
    let writers = targets.writers.as_ref().ok_or(RunError::TargetUnavailable(
        "The target Session has no writable native persistence provider.",
    ))?;
    if let Some(writer) = writers.bound(&id) {
        return Ok(ResolvedDelivery {
            session: id,
            sink: Binding {
                writer,
                owned: None,
            },
            workspace: None,
            wake: targets.wake.clone(),
        });
    }
    let header = stored.header?;
    let opened = match (header, create) {
        (Some(header), _) if header.delegation_depth != 0 => {
            return Err(RunError::TargetUnavailable(
                "The target Session belongs to subagent routing.",
            ));
        }
        (Some(header), _) => writers.open(&header),
        (None, Some(spec)) if targets.can_create => {
            writers.create(&new_header(id.clone(), spec)?, None)
        }
        (None, _) => {
            return Err(RunError::TargetUnavailable(
                "The target Session is unavailable.",
            ))
        }
    };
    let sink = match opened {
        Ok(Some(writer)) => Binding {
            writer,
            owned: Some(writers.clone()),
        },
        Ok(None) => {
            return Err(RunError::TargetUnavailable(
                "The target Session has no writable native binding.",
            ))
        }
        Err(error) => {
            // An interactive activation may have acquired the same writer
            // after the initial lookup. Borrow it without closing it.
            if let Some(writer) = writers.bound(&id) {
                Binding {
                    writer,
                    owned: None,
                }
            } else {
                return Err(RunError::Storage(error));
            }
        }
    };
    Ok(ResolvedDelivery {
        session: id,
        sink,
        workspace: None,
        wake: targets.wake.clone(),
    })
}

fn schedule_session_title(task: &Fields, fresh: bool, maximum: usize) -> Result<WireText, String> {
    let record: Fields = field(task, "record")?.ok_or("Schedule record missing")?;
    let mut title: WireText = field(&record, "title")?.ok_or("Schedule title missing")?;
    if fresh {
        let time_zone = if let Some(expression) = field::<String>(&record, "rrule")? {
            RRule::parse(&expression, false)
                .map_err(|error| format!("{error:?}"))?
                .time_zone
        } else {
            let zone = field::<String>(&record, "timeZone")?;
            canonical_zone(zone.as_deref().unwrap_or("UTC"))
                .map_err(|_| "Invalid Schedule title time zone")?
        };
        let zone = load_zone(time_zone).map_err(|_| "Unavailable Schedule title time zone")?;
        let now = ScheduleInstant::from_epoch_millis(chrono::Utc::now().timestamp_millis())
            .ok_or("Schedule title clock outside the durable date range")?;
        let local = project_local(now, &zone).ok_or("Schedule title time cannot be rendered")?;
        title
            .0
            .extend(format!(" · {}", local.format("%Y-%m-%d %H:%M")).encode_utf16());
    }
    let title = normalize_title(&title, maximum)?;
    if title.0.is_empty() {
        return Err("session title must contain visible characters".into());
    }
    Ok(title)
}

fn new_header(id: WireText, spec: super::CreateSpec) -> Result<Header, RunError> {
    let cwd = match spec.cwd {
        Some(cwd) if absolute(&cwd) => cwd,
        Some(_) => {
            return Err(RunError::TargetUnavailable(
                "The Session working directory must be absolute.",
            ))
        }
        None => {
            let path =
                std::env::current_dir().map_err(|error| RunError::Storage(error.to_string()))?;
            WireText(path_units(&path).map_err(RunError::Storage)?)
        }
    };
    Ok(Header {
        id,
        version: SQLITE_SESSION_FORMAT_VERSION,
        stored_version: SQLITE_SESSION_FORMAT_VERSION,
        created_at: chrono::Utc::now()
            .timestamp_millis()
            .try_into()
            .map_err(|_| RunError::Storage("Session creation clock is negative".into()))?,
        cwd: Some(cwd),
        parent: None,
        seeded: false,
        origin: None,
        delegation_depth: 0,
        agent_preset: spec.agent_preset,
    })
}

pub(super) fn has_message(inbox: &Inbox, id: &WireText) -> bool {
    [InboxTarget::NextTurn, InboxTarget::NextStep]
        .into_iter()
        .any(|target| inbox.queue(target).iter().any(|message| message.id() == id))
}

/// Check the previous destination without creating a Session or opening an
/// Agent. An offline SQLite Session can still hold its acknowledged reminder.
/// Storage work off the host thread (`offthread::blocking`); a panic fails
/// the delivery as a storage error carrying the panic message, as the joined
/// `spawn_blocking` task's `JoinError` did.
async fn off_host<T: Send + 'static>(
    job: impl FnOnce() -> Result<T, RunError> + Send + 'static,
) -> Result<T, RunError> {
    crate::offthread::blocking(move || {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(job)).unwrap_or_else(|panic| {
            let message = panic
                .downcast_ref::<&str>()
                .map(|text| (*text).to_owned())
                .or_else(|| panic.downcast_ref::<String>().cloned());
            Err(RunError::Storage(match message {
                Some(message) => format!("task panicked with message {message:?}"),
                None => "task panicked".into(),
            }))
        })
    })
    .await
}

pub(super) async fn outstanding(
    targets: ScheduleTargets,
    session: WireText,
    message: WireText,
) -> Result<(bool, Option<Holder>), RunError> {
    // The archive state is storage (off the host thread); the live Agent
    // and the bound writer are host state; an offline Session's stored
    // inbox is storage again.
    let archived_now = {
        let (targets, session) = (targets.clone(), session.clone());
        off_host(move || archived(&targets, &session)).await?
    };
    if archived_now {
        return Ok((false, None));
    }
    if let Some(agent) = targets
        .agents
        .as_ref()
        .and_then(|agents| agents.schedule_agent(&session))
    {
        let waiting = agent.has_reminder(&message).map_err(RunError::Storage)?;
        return Ok((waiting, Some(Holder::Live(Arc::downgrade(&agent)))));
    }
    if let Some(writer) = targets
        .writers
        .as_ref()
        .and_then(|writers| writers.bound(&session))
    {
        let inbox = writer.inbox().map_err(RunError::Storage)?;
        let holder = targets.wake.is_some().then(|| Holder::Spine(Arc::downgrade(&writer)));
        return Ok((has_message(&inbox, &message), holder));
    }
    let waiting = off_host(move || {
        let check = || -> Result<bool, String> {
            let store = targets.sessions.as_ref().map_err(Clone::clone)?;
            let Some((header, _)) = store.workspace_file_session(&session, false)? else {
                return Ok(false);
            };
            let history = store.read_history(&header)?;
            Ok(has_message(history.inbox()?, &message))
        };
        Ok(match check() {
            Ok(waiting) => waiting,
            Err(error) => {
                eprintln!("Schedule could not inspect the previous Session inbox: {error}");
                false
            }
        })
    })
    .await?;
    Ok((waiting, None))
}

impl ScheduleActivity {
    /// Reserve a fresh destination before opening its writer. This marker
    /// survives retries, including a Host restart before the receipt write.
    pub(super) async fn resolve_delivery(
        &self,
        candidate: &mut DeliveryCandidate,
        targets: ScheduleTargets,
    ) -> Result<ResolvedDelivery, RunError> {
        let mut task: Fields = serde_json::from_str(candidate.raw.get())
            .map_err(|error| RunError::Storage(error.to_string()))?;
        let target =
            effective_target(&task, &candidate.timing().destination).map_err(RunError::Storage)?;
        let fresh = matches!(&target, Target::New { .. });
        let (id, create) = id_from_target(target);
        let reserved = match id {
            Some(id) => id,
            None => {
                if let Some(pending) =
                    field::<PendingDelivery>(&task, "pendingDelivery").map_err(RunError::Storage)?
                {
                    pending.target_session_id
                } else {
                    let id = WireText::from(format!("session-{}", Uuid::new_v4()).as_str());
                    insert(
                        &mut task,
                        "pendingDelivery",
                        &PendingDelivery {
                            target_session_id: id.clone(),
                        },
                    )
                    .map_err(RunError::Storage)?;
                    let row = serde_json::value::to_raw_value(&task)
                        .map_err(|error| RunError::Storage(error.to_string()))?;
                    let storage = self.backend.clone();
                    let key = candidate.key.clone();
                    let old = candidate.raw.clone();
                    let update = row.clone();
                    let changed = tokio::task::spawn_blocking(move || {
                        storage.replace_if(&key, &old, &update)
                    })
                    .await
                    .map_err(|error| RunError::Storage(error.to_string()))?
                    .map_err(RunError::Storage)?;
                    if !changed {
                        return Err(RunError::Storage(
                            "Schedule task changed before its Session reservation".into(),
                        ));
                    }
                    candidate.raw = row;
                    id
                }
            }
        };
        let reserved_target = create.is_some();
        // Storage reads and the title (time zone data) off the host thread;
        // the writer is resolved on it.
        let (stored, title) = {
            let (targets, id) = (targets.clone(), reserved.clone());
            let maximum = targets.title_max_bytes.filter(|_| reserved_target);
            off_host(move || {
                let title = maximum.map(|maximum| schedule_session_title(&task, fresh, maximum));
                stored_destination(&targets, &id).map(|stored| (stored, title))
            })
            .await?
        };
        let workspace = create
            .as_ref()
            .and_then(|spec| spec.cwd.clone())
            .zip(targets.workspaces.clone())
            .zip(targets.sessions.as_ref().ok().cloned())
            .map(|((directory, registry), sessions)| WorkspaceJoin {
                registry,
                sessions,
                directory,
            });
        let mut target = binding(&targets, reserved, create, stored)?;
        target.workspace = workspace;
        if let Some(title) = title {
            if let Err(error) = title.and_then(|title| target.name(title)) {
                eprintln!("Schedule Session title could not be set: {error}");
            }
        }
        Ok(target)
    }
}

#[cfg(test)]
mod tests {
    /// `serde_json::from_value` through JSON text: a buffered value cannot
    /// yield the raw JSON a `WireText` decodes from.
    fn from_value<T: serde::de::DeserializeOwned>(value: serde_json::Value) -> serde_json::Result<T> {
        serde_json::from_str(&value.to_string())
    }

    /// `serde_json::to_value` through JSON text (`WireText` serializes raw JSON).
    fn to_value<T: serde::Serialize>(value: T) -> serde_json::Result<serde_json::Value> {
        serde_json::from_str(&serde_json::to_string(&value)?)
    }

    use super::*;
    use crate::{
        projection_cache::DomainStorage,
        schedule_activity::RunReply,
        session_files::{Encoding, SessionReader, SessionStore},
        sqlite_sessions::SqliteSessions,
    };
    use serde_json::json;

    #[tokio::test]
    #[cfg_attr(
        not(windows),
        ignore = "Schedule Session restoration is verified on Windows"
    )]
    async fn reuses_a_durable_reservation_and_reopens_a_dormant_session() {
        let root = tempfile::tempdir().unwrap();
        let store: Arc<dyn SessionReader> = Arc::new(
            SqliteSessions::new(
                SessionStore {
                    root: root.path().into(),
                    encoding: Encoding::Zstd,
                    cache: None,
                },
                &json!({"coldAfterDays":0}),
            )
            .unwrap(),
        );
        let writers = Arc::new(LiveSqliteSessions::new(store.clone()));
        let directory = root.path().join("workspace");
        std::fs::create_dir(&directory).unwrap();
        let cwd = WireText(path_units(&directory).unwrap());
        let workspace_file = WorkspaceFile::Json(root.path().join("workspaces.json"));
        crate::workspaces::create(&workspace_file, &cwd.0).unwrap();
        let unbound =
            ScheduleTargets::new(Some(workspace_file.clone()), Ok(store.clone()), None, true);
        let targets = unbound
            .clone()
            .with_session_writers(Some(writers.clone()))
            .with_title_max_bytes(Some(120));
        let schedule = ScheduleActivity::from_storage(
            DomainStorage::Json(root.path().join("schedule")),
            Default::default(),
        )
        .unwrap();
        let create = |target| {
            from_value(json!({
            "title":"Reminder","prompt":"Store this","timing":{"kind":"after","after_seconds":3600},"target":target,
        })).unwrap()
        };
        let fresh = to_value(
            schedule
                .create(
                    create(json!({"kind":"new","create":{"cwd":cwd}})),
                    targets.clone(),
                )
                .await
                .unwrap(),
        )
        .unwrap();
        let run =
            |entry: &serde_json::Value| from_value(json!({"id":entry["id"]})).unwrap();
        assert!(matches!(
            schedule.run(run(&fresh), unbound).await,
            Err(RunError::TargetUnavailable(_))
        ));

        let key = fresh["id"].as_str().unwrap();
        let row = schedule.backend.load().unwrap().shift_remove(key).unwrap();
        let row: serde_json::Value = serde_json::from_str(row.get()).unwrap();
        let reserved = WireText::from(row["pendingDelivery"]["targetSessionId"].as_str().unwrap());
        assert!(store
            .workspace_file_session(&reserved, false)
            .unwrap()
            .is_none());

        let RunReply::Entry(receipt) = schedule.run(run(&fresh), targets.clone()).await.unwrap()
        else {
            panic!("reserved Session should accept the retry");
        };
        let receipt = to_value(receipt).unwrap();
        assert_eq!(
            receipt["lastDelivery"]["targetSessionId"],
            to_value(&reserved).unwrap()
        );
        assert_eq!(receipt["target"]["kind"], "new");
        assert!(writers.bound(&reserved).is_none());
        let (header, _) = store
            .workspace_file_session(&reserved, false)
            .unwrap()
            .unwrap();
        let snapshot = store.read_history(&header).unwrap();
        assert!(snapshot.has_title());
        let page = snapshot.page(&Default::default()).unwrap();
        let first = to_value(&page.records[0]).unwrap();
        let first = &first["event"];
        assert_eq!(first["type"], "session/title");
        assert_eq!(first["data"]["source"]["kind"], "user");
        assert!(first["data"]["title"]
            .as_str()
            .unwrap()
            .starts_with("Reminder · "));
        assert_eq!(
            crate::workspaces::list(&workspace_file).unwrap()[0].session_ids,
            [reserved.clone()]
        );
        assert_eq!(
            store
                .read_history(&header)
                .unwrap()
                .inbox()
                .unwrap()
                .queue(InboxTarget::NextTurn)
                .len(),
            1
        );
        let row = schedule.backend.load().unwrap().shift_remove(key).unwrap();
        let row: serde_json::Value = serde_json::from_str(row.get()).unwrap();
        assert!(row.get("pendingDelivery").is_none());

        let existing = to_value(
            schedule
                .create(
                    create(json!({"kind":"session","sessionId":reserved})),
                    targets.clone(),
                )
                .await
                .unwrap(),
        )
        .unwrap();
        assert!(matches!(
            schedule.run(run(&existing), targets).await.unwrap(),
            RunReply::Entry(_)
        ));
        assert!(writers.bound(&reserved).is_none());
        assert_eq!(
            store
                .read_history(&header)
                .unwrap()
                .inbox()
                .unwrap()
                .queue(InboxTarget::NextTurn)
                .len(),
            2
        );
        writers.close().await.unwrap();
        schedule.close().unwrap();
    }
}
