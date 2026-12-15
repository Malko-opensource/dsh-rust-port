use super::{
    catalog_row, decode_task, field, insert, revised_at, revision_matches, CreateSpec,
    DeliveryHistory, DeliveryMetadata, Fields, ScheduleActivity, ScheduleInstant, Status, Target,
    UpdateError, UpdateReply,
};
use crate::{
    live_agents::LiveAgents,
    schedule_rules::{create_record, update_record, InputError, RecordError},
    schedule_time::Destination,
    session_files::SessionReader,
    sqlite_sessions::LiveSqliteSessions,
    wire::{MaybeMissing, WireText},
    wire_records::port_types_dc26c652f488::{
        N_21_T_ScheduleEditRequest_V0, N_24_T_ScheduleConflictResult_f_code,
        N_24_T_ScheduleNotFoundResult_f_code, T_ScheduleCatalogEntry, T_ScheduleConflictResult,
        T_ScheduleCreateRequest, T_ScheduleNotFoundResult, T_SchedulePatch, T_ScheduleRecord,
        T_ScheduleSessionCreateSpec, T_ScheduleTargetRequest,
    },
    workspaces::{session_is_archived, WorkspaceFile},
};
use serde_json::value::RawValue;
use std::{collections::HashSet, sync::Arc};
use uuid::Uuid;

#[derive(Clone)]
pub struct ScheduleTargets {
    pub(super) workspaces: Option<WorkspaceFile>,
    pub(super) sessions: Result<Arc<dyn SessionReader>, String>,
    pub(super) agents: Option<Arc<LiveAgents>>,
    pub(super) can_create: bool,
    pub(super) writers: Option<Arc<LiveSqliteSessions>>,
    pub(super) title_max_bytes: Option<usize>,
    /// Wakes the live Agent of a Session a reminder was written to through
    /// its writer (the desktop's spine Agents, which are not `LiveAgents`).
    pub(super) wake: Option<Arc<dyn Fn(&crate::wire::WireText) + Send + Sync>>,
    /// Whether the live Agent of a Session written through its writer is
    /// running (the busy check `LiveAgent::is_idle` gives `LiveAgents`).
    pub(super) running: Option<Arc<dyn Fn(&crate::wire::WireText) -> bool + Send + Sync>>,
    /// The delegation depth of a Session's live plugin-host Agent
    /// (`delegationDepthOf(agent)`), `None` when no Agent is live; read off
    /// the runtime thread from a snapshot its owner keeps.
    pub(super) live_depth: Option<LiveDepth>,
}

/// See [`ScheduleTargets::with_live_depth`].
pub type LiveDepth = Arc<dyn Fn(&WireText) -> Option<u64> + Send + Sync>;

impl ScheduleTargets {
    pub fn new(
        workspaces: Option<WorkspaceFile>,
        sessions: Result<Arc<dyn SessionReader>, String>,
        agents: Option<Arc<LiveAgents>>,
        can_create: bool,
    ) -> Self {
        Self {
            workspaces,
            sessions,
            agents,
            can_create,
            writers: None,
            title_max_bytes: None,
            wake: None,
            running: None,
            live_depth: None,
        }
    }

    /// Answer the delegation depth of live plugin-host Agents: a live Agent
    /// whose depth is above 0 is refused as a target, as a stored child is.
    pub fn with_live_depth(mut self, depth: Option<LiveDepth>) -> Self {
        self.live_depth = depth;
        self
    }

    /// Wake the Agent of a Session whose reminder went through its writer.
    pub fn with_wake(mut self, wake: Option<Arc<dyn Fn(&crate::wire::WireText) + Send + Sync>>) -> Self {
        self.wake = wake;
        self
    }

    /// Report whether the Agent of a Session whose reminder went through its
    /// writer is running; a delivery to it is held until it is idle and the
    /// reminder has left its inbox.
    pub fn with_running(mut self, running: Option<Arc<dyn Fn(&crate::wire::WireText) -> bool + Send + Sync>>) -> Self {
        self.running = running;
        self
    }

    pub fn with_session_writers(mut self, writers: Option<Arc<LiveSqliteSessions>>) -> Self {
        self.writers = writers;
        self
    }

    pub fn with_title_max_bytes(mut self, maximum: Option<usize>) -> Self {
        self.title_max_bytes = maximum;
        self
    }

    fn require_creation(&self) -> Result<(), UpdateError> {
        if self.can_create {
            Ok(())
        } else {
            Err(invalid(
                "This Host cannot create Sessions; choose an existing Session target.",
            ))
        }
    }

    fn resolve(
        &self,
        request: MaybeMissing<T_ScheduleTargetRequest>,
    ) -> Result<Target, UpdateError> {
        match request {
            MaybeMissing::Present(T_ScheduleTargetRequest::V0(request)) => {
                let target = Target::Session {
                    session_id: request.f_sessionId.value().clone(),
                };
                self.validate(&target)?;
                Ok(target)
            }
            MaybeMissing::Present(T_ScheduleTargetRequest::V2(request)) => {
                self.require_creation()?;
                Ok(Target::New {
                    create: creation_spec(request.f_create)?,
                })
            }
            MaybeMissing::Present(T_ScheduleTargetRequest::V1(request)) => {
                self.new_once(request.f_create)
            }
            MaybeMissing::Missing => self.new_once(MaybeMissing::Missing),
        }
    }

    fn new_once(
        &self,
        spec: MaybeMissing<T_ScheduleSessionCreateSpec>,
    ) -> Result<Target, UpdateError> {
        self.require_creation()?;
        Ok(Target::NewOnce {
            session_id: Some(WireText::from(
                format!("session-{}", Uuid::new_v4()).as_str(),
            )),
            create: creation_spec(spec)?,
        })
    }

    fn validate(&self, target: &Target) -> Result<(), UpdateError> {
        let Some(id) = bound_session(target) else {
            return self.require_creation();
        };
        let name = String::from_utf16_lossy(&id.0);
        if let Some(workspaces) = &self.workspaces {
            if session_is_archived(workspaces, id).map_err(UpdateError::Storage)? {
                return Err(invalid(format!("target Session \"{name}\" is archived.")));
            }
        }
        let loaded_depth = self
            .agents
            .as_ref()
            .and_then(|agents| agents.delegation_depth(id))
            .or_else(|| self.live_depth.as_ref().and_then(|depth| depth(id)));
        let depth = match loaded_depth {
            Some(depth) => Some(depth),
            None => self
                .sessions
                .as_ref()
                .map_err(|_| ())
                .and_then(|store| store.workspace_file_session(id, false).map_err(|_| ()))
                .map_err(|_| {
                    invalid(format!(
                        "target Session \"{name}\" does not exist or cannot be inspected."
                    ))
                })?
                .map(|(header, _)| header.delegation_depth),
        };
        match depth {
            Some(0) => Ok(()),
            Some(_) => Err(UpdateError::Input(InputError {
                code: "subagent_session",
                message: "This Session belongs to subagent routing, which never receives reminder delivery.".into(),
            })),
            None if matches!(target, Target::NewOnce { .. }) => self.require_creation(),
            None => Err(invalid(format!("target Session \"{name}\" does not exist."))),
        }
    }
}

fn invalid(message: impl Into<String>) -> UpdateError {
    UpdateError::Input(InputError {
        code: "invalid_rule",
        message: message.into(),
    })
}

fn rule_error(error: RecordError) -> UpdateError {
    match error {
        RecordError::Input(error) => UpdateError::Input(error),
        RecordError::Storage(error) => UpdateError::Storage(error),
    }
}

fn optional<T>(field: MaybeMissing<T>) -> Option<T> {
    match field {
        MaybeMissing::Missing => None,
        MaybeMissing::Present(value) => Some(value),
    }
}

fn creation_spec(
    request: MaybeMissing<T_ScheduleSessionCreateSpec>,
) -> Result<CreateSpec, UpdateError> {
    let spec = optional(request).map_or_else(CreateSpec::default, |request| CreateSpec {
        cwd: optional(request.f_cwd),
        agent_preset: optional(request.f_agentPreset),
    });
    spec.validate().map_err(|_| {
        invalid("target create cwd and agentPreset must be non-empty when present.")
    })?;
    Ok(spec)
}

fn bound_session(target: &Target) -> Option<&WireText> {
    match target {
        Target::Session { session_id } => Some(session_id),
        Target::NewOnce { session_id, .. } => session_id.as_ref(),
        Target::New { .. } => None,
    }
}

pub(super) fn effective_target(task: &Fields, destination: &Destination) -> Result<Target, String> {
    let saved = field::<Target>(task, "target")?;
    let create = match saved {
        Some(Target::New { create } | Target::NewOnce { create, .. }) => create,
        _ => CreateSpec::default(),
    };
    Ok(match destination {
        Destination::Session(session_id) => Target::Session {
            session_id: session_id.clone(),
        },
        Destination::NewOnce(session_id) => Target::NewOnce {
            session_id: Some(session_id.clone()),
            create,
        },
        Destination::New => Target::New { create },
    })
}

fn revised_task(
    task: &mut Fields,
    patch: &T_SchedulePatch,
    now: i64,
    previous: &Target,
    target: &Target,
    actor: Option<&WireText>,
    metadata: DeliveryMetadata,
) -> Result<(), UpdateError> {
    let record: T_ScheduleRecord = field(task, "record")
        .map_err(UpdateError::Storage)?
        .ok_or_else(|| UpdateError::Storage("Schedule task is missing its record".into()))?;
    let edited = update_record(&record, patch, now).map_err(rule_error)?;
    let stamp = revised_at(task, now).map_err(UpdateError::Storage)?;
    let mut involved = field::<Vec<WireText>>(task, "involvedSessionIds")
        .map_err(UpdateError::Storage)?
        .unwrap_or_else(|| bound_session(previous).into_iter().cloned().collect());
    involved.extend(actor.cloned());
    involved.extend(bound_session(target).cloned());
    let mut unique = HashSet::new();
    involved.retain(|id| unique.insert(id.clone()));
    let current = field::<Status>(task, "status")
        .map_err(UpdateError::Storage)?
        .unwrap_or_default();
    let status = match patch.f_active {
        MaybeMissing::Present(false) => "paused",
        MaybeMissing::Present(true) => "active",
        MaybeMissing::Missing
            if edited.changed_timing && matches!(current, Status::Ended | Status::Inactive) =>
        {
            "active"
        }
        MaybeMissing::Missing => current.wire_value(),
    };
    task.shift_remove("sessionId");
    if edited.changed_timing || target != previous {
        task.shift_remove("pendingDelivery");
    }
    insert(task, "record", &edited.record).map_err(UpdateError::Storage)?;
    insert(task, "target", target).map_err(UpdateError::Storage)?;
    insert(task, "involvedSessionIds", &involved).map_err(UpdateError::Storage)?;
    insert(task, "status", &status).map_err(UpdateError::Storage)?;
    insert(task, "updatedAt", &stamp.to_iso_string()).map_err(UpdateError::Storage)?;
    insert(task, "deliveryHistory", &metadata.history).map_err(UpdateError::Storage)?;
    if let Some(last) = metadata.last {
        insert(task, "lastDelivery", &last).map_err(UpdateError::Storage)?;
    }
    Ok(())
}

fn raw(task: &Fields) -> Result<Box<RawValue>, UpdateError> {
    serde_json::value::to_raw_value(task).map_err(|error| UpdateError::Storage(error.to_string()))
}

impl ScheduleActivity {
    pub async fn create(
        &self,
        request: T_ScheduleCreateRequest,
        targets: ScheduleTargets,
    ) -> Result<T_ScheduleCatalogEntry, UpdateError> {
        self.create_as(request, targets, None, None).await
    }

    /// [`Self::create`] for an acting Agent: its Session (`actorSessionId`)
    /// is recorded as involved before the target's.
    pub async fn create_as(
        &self,
        request: T_ScheduleCreateRequest,
        targets: ScheduleTargets,
        actor: Option<WireText>,
        cancelled: Option<&tokio::sync::watch::Receiver<bool>>,
    ) -> Result<T_ScheduleCatalogEntry, UpdateError> {
        let _transaction = self.mutations.lock().await;
        // Cancellation is checked after the FIFO wait, before the write.
        if cancelled.is_some_and(|signal| *signal.borrow()) {
            return Err(UpdateError::Storage("This operation was aborted".into()));
        }
        let backend = self.backend.clone();
        let interval = self.config.new_session_interval_ms;
        let now = self.now_ms();
        let signal = cancelled.cloned();
        tokio::task::spawn_blocking(move || {
            let key = format!("schedule-{}", Uuid::new_v4());
            let record = create_record(
                WireText::from(key.as_str()).into(),
                request.f_title,
                request.f_prompt,
                &request.f_timing,
                now,
            )
            .map_err(rule_error)?;
            let target = targets.resolve(request.f_target)?;
            targets.validate(&target)?;
            let stamp = ScheduleInstant::from_epoch_millis(now).ok_or_else(|| {
                UpdateError::Storage(
                    "Schedule creation clock is outside the durable date range".into(),
                )
            })?;
            let stamp = stamp.to_iso_string();
            let mut involved: Vec<_> = actor.into_iter().collect();
            involved.extend(bound_session(&target).cloned().filter(|id| !involved.contains(id)));
            let history = DeliveryHistory {
                records: Vec::new(),
                earlier_records_unavailable: false,
                earlier_records_pruned: false,
            };
            let mut task = Fields::new();
            insert(&mut task, "record", &record).map_err(UpdateError::Storage)?;
            insert(&mut task, "target", &target).map_err(UpdateError::Storage)?;
            insert(&mut task, "involvedSessionIds", &involved).map_err(UpdateError::Storage)?;
            insert(&mut task, "status", &"active").map_err(UpdateError::Storage)?;
            insert(&mut task, "createdAt", &stamp).map_err(UpdateError::Storage)?;
            insert(&mut task, "updatedAt", &stamp).map_err(UpdateError::Storage)?;
            insert(&mut task, "deliveryHistory", &history).map_err(UpdateError::Storage)?;
            let raw = raw(&task)?;
            let entry = catalog_row(&key, &raw, now, interval)
                .map_err(UpdateError::Storage)?
                .entry;
            // Checked again after target validation, before the write.
            if signal.as_ref().is_some_and(|signal| *signal.borrow()) {
                return Err(UpdateError::Storage("This operation was aborted".into()));
            }
            if !backend
                .insert_new(&key, &raw)
                .map_err(UpdateError::Storage)?
            {
                return Err(UpdateError::Storage(
                    "Generated Schedule identity was already stored".into(),
                ));
            }
            Ok(entry)
        })
        .await
        .map_err(|error| UpdateError::Storage(error.to_string()))?
    }

    pub async fn update(
        &self,
        request: N_21_T_ScheduleEditRequest_V0,
        targets: ScheduleTargets,
    ) -> Result<UpdateReply, UpdateError> {
        self.update_as(request, targets, None, None).await
    }

    /// [`Self::update`] for an acting Agent: its Session (`actorSessionId`)
    /// joins the involved Sessions before the new target's.
    pub async fn update_as(
        &self,
        mut request: N_21_T_ScheduleEditRequest_V0,
        targets: ScheduleTargets,
        actor: Option<WireText>,
        cancelled: Option<&tokio::sync::watch::Receiver<bool>>,
    ) -> Result<UpdateReply, UpdateError> {
        let _transaction = self.mutations.lock().await;
        if cancelled.is_some_and(|signal| *signal.borrow()) {
            return Err(UpdateError::Storage("This operation was aborted".into()));
        }
        let patch = &request.f_patch;
        if patch.f_title.is_missing()
            && patch.f_prompt.is_missing()
            && patch.f_active.is_missing()
            && patch.f_timing.is_missing()
            && patch.f_target.is_missing()
        {
            return Err(invalid("An update patch requires at least one field."));
        }
        let backend = self.backend.clone();
        let interval = self.config.new_session_interval_ms;
        let now = self.now_ms();
        let signal = cancelled.cloned();
        tokio::task::spawn_blocking(move || {
            let replacement = std::mem::take(&mut request.f_patch.f_target);
            let replacement = if replacement.is_missing() {
                None
            } else {
                Some(targets.resolve(replacement)?)
            };
            let patch = &request.f_patch;
            let validate = replacement.is_some()
                || !patch.f_timing.is_missing()
                || matches!(patch.f_active, MaybeMissing::Present(true));
            let id = request.f_id;
            if let Ok(key) = String::from_utf16(&id.value().0) {
                while let Some(stored) = backend
                    .load()
                    .map_err(UpdateError::Storage)?
                    .shift_remove(&key)
                {
                    let mut task: Fields = serde_json::from_str(stored.get())
                        .map_err(|error| UpdateError::Storage(error.to_string()))?;
                    if !revision_matches(&task, &request.f_expectedUpdatedAt)
                        .map_err(UpdateError::Storage)?
                    {
                        return Ok(UpdateReply::Conflict(T_ScheduleConflictResult {
                            f_id: id,
                            f_code: N_24_T_ScheduleConflictResult_f_code::V0,
                        }));
                    }
                    let (timing, metadata) =
                        decode_task(&key, &stored).map_err(UpdateError::Storage)?;
                    let previous = effective_target(&task, &timing.destination)
                        .map_err(UpdateError::Storage)?;
                    let target = replacement.as_ref().unwrap_or(&previous);
                    if validate {
                        targets.validate(target)?;
                        // Checked again after target validation, before the write.
                        if signal.as_ref().is_some_and(|signal| *signal.borrow()) {
                            return Err(UpdateError::Storage("This operation was aborted".into()));
                        }
                    }
                    revised_task(&mut task, patch, now, &previous, target, actor.as_ref(), metadata)?;
                    let revised = raw(&task)?;
                    let row =
                        catalog_row(&key, &revised, now, interval).map_err(UpdateError::Storage)?;
                    if backend
                        .replace_if(&key, &stored, &revised)
                        .map_err(UpdateError::Storage)?
                    {
                        return Ok(UpdateReply::Entry(row.entry));
                    }
                }
            }
            Ok(UpdateReply::Miss(T_ScheduleNotFoundResult {
                f_id: id,
                f_code: N_24_T_ScheduleNotFoundResult_f_code::V0,
            }))
        })
        .await
        .map_err(|error| UpdateError::Storage(error.to_string()))?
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
        session_files::{Header, Summary},
        session_history::Snapshot,
        sqlite_storage::{Database, JournalMode},
    };
    use serde_json::json;

    struct Fixtures;

    impl SessionReader for Fixtures {
        fn workspace_file_session(
            &self,
            id: &WireText,
            project_directory: bool,
        ) -> Result<Option<(Header, Option<WireText>)>, String> {
            assert!(!project_directory);
            let name = String::from_utf16_lossy(&id.0);
            if !matches!(name.as_str(), "existing" | "delegated" | "archived") {
                return Ok(None);
            }
            Ok(Some((
                Header {
                    version: 3,
                    stored_version: 3,
                    id: id.clone(),
                    created_at: 1,
                    cwd: None,
                    parent: None,
                    seeded: false,
                    origin: None,
                    delegation_depth: u64::from(name == "delegated"),
                    agent_preset: None,
                },
                None,
            )))
        }

        fn headers(&self) -> Result<Vec<Header>, String> {
            unreachable!("only the selected header should be read")
        }
        fn read_history(&self, _: &Header) -> Result<Snapshot, String> {
            unreachable!("target validation never reads history")
        }
        fn summarize(&self, _: Vec<Header>) -> Vec<Summary> {
            unreachable!("target validation never summarizes sessions")
        }
    }

    #[tokio::test]
    #[cfg_attr(not(windows), ignore = "Schedule management is verified on Windows")]
    async fn creates_and_retargets_on_both_stores_without_activating_sessions() {
        let root = tempfile::tempdir().unwrap();
        let workspace_path = root.path().join("workspace.json");
        std::fs::write(
            &workspace_path,
            serde_json::to_vec(&json!({
                "unit":{"name":"workspace","version":2},
                "global":{"initialized":true,"workspaceIds":[],"archivedSessionIds":["archived"]},
                "tables":{},
            }))
            .unwrap(),
        )
        .unwrap();
        let target_source = ScheduleTargets::new(
            Some(WorkspaceFile::Json(workspace_path)),
            Ok(Arc::new(Fixtures)),
            None,
            true,
        );
        let database = Database::open(
            root.path().join("schedule.sqlite"),
            JournalMode::parse("wal").unwrap(),
        )
        .unwrap();
        let storages = [
            DomainStorage::Json(root.path().join("new-storage")),
            DomainStorage::MountedSqlite(super::super::open_sqlite_unit(&database).unwrap()),
        ];
        for storage in storages {
            let schedule = ScheduleActivity::from_storage(storage, Default::default()).unwrap();
            let create = |target| {
                from_value(json!({
                "title":"Reminder","prompt":"Start later","timing":{"kind":"every","every_seconds":3600},
                "target":target,
            })).unwrap()
            };
            for (id, code) in [
                ("archived", "invalid_rule"),
                ("delegated", "subagent_session"),
                ("missing", "invalid_rule"),
            ] {
                let result = schedule
                    .create(
                        create(json!({"kind":"session","sessionId":id})),
                        target_source.clone(),
                    )
                    .await;
                assert!(matches!(result, Err(UpdateError::Input(error)) if error.code == code));
            }
            assert!(schedule.catalog().await.unwrap().is_empty());
            let created = schedule
                .create(create(json!({"kind":"new_once"})), target_source.clone())
                .await
                .unwrap();
            let created = to_value(created).unwrap();
            assert_eq!(created["target"]["kind"], "new_once");
            let reserved = created["target"]["sessionId"].as_str().unwrap();
            assert!(reserved.starts_with("session-"));
            let retarget = from_value(json!({
                "id":created["id"],"action":"update","expectedUpdatedAt":created["updatedAt"],
                "patch":{"target":{"kind":"session","sessionId":"existing"},"active":true},
            }))
            .unwrap();
            let result = schedule
                .update(retarget, target_source.clone())
                .await
                .unwrap();
            let UpdateReply::Entry(entry) = result else {
                panic!("updated entry expected");
            };
            let entry = to_value(entry).unwrap();
            assert_eq!(entry["status"], "active");
            assert_eq!(entry["target"]["sessionId"], "existing");
            assert_eq!(entry["involvedSessionIds"], json!([reserved, "existing"]));
            assert!(entry["updatedAt"].as_str().unwrap() > created["updatedAt"].as_str().unwrap());
            schedule.close().unwrap();
        }
    }
}
