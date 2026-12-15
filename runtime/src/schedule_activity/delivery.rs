use super::{
    decode_task,
    destination::{outstanding, ResolvedDelivery},
    field, DeliveryCandidate, DeliveryKind, Fields, ScheduleActivity, ScheduleInstant,
    ScheduleTargets, ViewReply,
};
use crate::{
    js_text,
    live_agents::LiveAgent,
    schedule_time::Destination,
    wire::WireText,
    wire_records::port_types_dc26c652f488::{
        N_24_T_ScheduleNotFoundResult_f_code, N_32_T_ScheduleExecutionPendingResult_f_code,
        T_ScheduleCatalogEntry, T_ScheduleExecutionPendingResult, T_ScheduleId,
        T_ScheduleNotFoundResult, T_ScheduleRunRequest, T_ScheduleViewRequest,
    },
};
use serde::Serialize;
use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Weak},
};

#[derive(Serialize)]
#[serde(untagged)]
pub enum RunReply {
    Entry(T_ScheduleCatalogEntry),
    Miss(T_ScheduleNotFoundResult),
    Pending(T_ScheduleExecutionPendingResult),
}

#[derive(Debug)]
pub enum RunError {
    Storage(String),
    Archived(WireText),
    TargetUnavailable(&'static str),
}

/// What keeps a held delivery busy.
pub(super) enum Holder {
    /// A `LiveAgent`: busy while it is not idle or still holds the reminder.
    Live(Weak<LiveAgent>),
    /// The writer of a Session whose spine Agent the schedule wakes: busy
    /// while that Agent runs, a turn is open on the writer (an Agent reports
    /// idle before its turn has settled), or the reminder is still queued.
    Spine(Weak<crate::sqlite_sessions::BufferedSessionEvents>),
}

struct Held {
    holder: Holder,
    session: WireText,
    message: WireText,
}

#[derive(Default)]
pub(super) struct Executions(HashMap<WireText, Held>);

impl Executions {
    pub(super) fn currently_held<'a>(
        &mut self,
        tasks: impl IntoIterator<Item = &'a super::TaskTiming>,
        targets: &ScheduleTargets,
    ) -> Result<(HashSet<WireText>, bool), RunError> {
        let previous = self.0.len();
        let mut held = HashSet::new();
        for task in tasks {
            if self.busy(&task.id, targets)? {
                held.insert(task.id.clone());
            }
        }
        self.0.retain(|id, _| held.contains(id));
        Ok((held, previous != self.0.len()))
    }

    pub(super) fn busy(
        &mut self,
        id: &WireText,
        targets: &ScheduleTargets,
    ) -> Result<bool, RunError> {
        if let Some(held) = self.0.get(id) {
            match &held.holder {
                Holder::Live(agent) => {
                    let current = targets
                        .agents
                        .as_ref()
                        .and_then(|agents| agents.schedule_agent(&held.session));
                    if let (Some(agent), Some(current)) = (agent.upgrade(), current) {
                        if Arc::ptr_eq(&agent, &current)
                            && (!agent.is_idle()
                                || agent
                                    .has_reminder(&held.message)
                                    .map_err(RunError::Storage)?)
                        {
                            return Ok(true);
                        }
                    }
                }
                Holder::Spine(writer) => {
                    let current = targets
                        .writers
                        .as_ref()
                        .and_then(|writers| writers.bound(&held.session));
                    if let (Some(writer), Some(current)) = (writer.upgrade(), current) {
                        if Arc::ptr_eq(&writer, &current)
                            && (targets.running.as_ref().is_some_and(|running| running(&held.session))
                                || writer.has_open_turn().map_err(RunError::Storage)?
                                || super::destination::has_message(
                                    &writer.inbox().map_err(RunError::Storage)?,
                                    &held.message,
                                ))
                        {
                            return Ok(true);
                        }
                    }
                }
            }
        }
        self.0.remove(id);
        Ok(false)
    }

    pub(super) fn hold(
        &mut self,
        id: WireText,
        session: WireText,
        message: WireText,
        holder: Holder,
    ) {
        self.0.insert(
            id,
            Held {
                holder,
                session,
                message,
            },
        );
    }
}

pub(super) fn now() -> Result<ScheduleInstant, RunError> {
    ScheduleInstant::from_epoch_millis(chrono::Utc::now().timestamp_millis()).ok_or_else(|| {
        RunError::Storage("Schedule delivery clock is outside the durable date range".into())
    })
}

pub(super) fn render_reminder(
    id: &WireText,
    prompt: &WireText,
    occurrence: ScheduleInstant,
) -> Result<WireText, RunError> {
    let encode = |value: &WireText| {
        js_text::to_json(&value.0).map_err(|error| RunError::Storage(error.to_string()))
    };
    let id = encode(id)?;
    let prompt = encode(prompt)?;
    Ok(WireText::from(format!(
        "[SCHEDULE REMINDER]\nThis is a scheduled message from the user\nschedule_id_json: {}\noccurrence_at: {}\nreminder_prompt_json: {}",
        id.get(), occurrence.to_iso_string(), prompt.get(),
    ).as_str()))
}

pub(super) fn reminder_prompt(candidate: &DeliveryCandidate) -> Result<WireText, RunError> {
    let fields: Fields = serde_json::from_str(candidate.raw.get())
        .map_err(|error| RunError::Storage(error.to_string()))?;
    let record: Fields = field(&fields, "record")
        .map_err(RunError::Storage)?
        .ok_or_else(|| RunError::Storage("Schedule record missing".into()))?;
    field(&record, "prompt")
        .map_err(RunError::Storage)?
        .ok_or_else(|| RunError::Storage("Schedule prompt missing".into()))
}

fn pending(id: T_ScheduleId) -> RunReply {
    RunReply::Pending(T_ScheduleExecutionPendingResult {
        f_id: id,
        f_code: N_32_T_ScheduleExecutionPendingResult_f_code::V0,
    })
}

fn missing(id: T_ScheduleId) -> RunReply {
    RunReply::Miss(T_ScheduleNotFoundResult {
        f_id: id,
        f_code: N_24_T_ScheduleNotFoundResult_f_code::V0,
    })
}

impl ScheduleActivity {
    pub(super) async fn recover_pending(
        &self,
        candidate: &DeliveryCandidate,
        targets: &ScheduleTargets,
    ) -> Result<bool, RunError> {
        let timing = candidate.timing();
        if timing.destination == Destination::New || timing.last_delivery.is_none() {
            return Ok(false);
        }
        let (_, metadata) =
            decode_task(&candidate.key, &candidate.raw).map_err(RunError::Storage)?;
        let Some(receipt) = metadata.last else {
            return Ok(false);
        };
        let Some(previous) = receipt.target_session_id else {
            return Ok(false);
        };
        let (waiting, holder) = outstanding(
            targets.clone(),
            previous.clone(),
            receipt.message_id.clone(),
        )
        .await?;
        if waiting {
            if let Some(holder) = holder {
                self.deliveries.lock().await.hold(
                    timing.id.clone(),
                    previous,
                    receipt.message_id,
                    holder,
                );
            }
        }
        Ok(waiting)
    }

    /// Manual delivery leaves the committed occurrence in place. The Session
    /// writer is the acknowledgment boundary, even for an inactive task.
    pub async fn run(
        &self,
        request: T_ScheduleRunRequest,
        targets: ScheduleTargets,
    ) -> Result<RunReply, RunError> {
        let _transaction = self.mutations.lock().await;
        let id = request.f_id;
        let Ok(key) = String::from_utf16(&id.value().0) else {
            return Ok(missing(id));
        };
        let Some(mut candidate) = self
            .delivery_candidate(key)
            .await
            .map_err(RunError::Storage)?
        else {
            return Ok(missing(id));
        };
        let timing = candidate.timing();
        if self.deliveries.lock().await.busy(id.value(), &targets)?
            || timing
                .next_admission(self.config.new_session_interval_ms)
                .is_some_and(|admission| admission > chrono::Utc::now().timestamp_millis())
        {
            return Ok(pending(id));
        }
        if self.recover_pending(&candidate, &targets).await? {
            return Ok(pending(id));
        }
        let target = self.resolve_delivery(&mut candidate, targets).await?;
        let result = self.publish_manual(candidate, &target).await;
        target.finish().await;
        result?;
        match self.view(T_ScheduleViewRequest { f_id: id }).await {
            Ok(ViewReply::Entry(entry)) => Ok(RunReply::Entry(entry)),
            Ok(ViewReply::Miss(miss)) => Ok(RunReply::Miss(miss)),
            Err(error) => Err(RunError::Storage(format!("{error:?}"))),
        }
    }
    async fn publish_manual(
        &self,
        candidate: DeliveryCandidate,
        target: &ResolvedDelivery,
    ) -> Result<(), RunError> {
        let timing = candidate.timing();
        let occurrence = now()?;
        let text = render_reminder(&timing.id, &reminder_prompt(&candidate)?, occurrence)?;
        let queued = target.queue(&text)?;
        if timing.destination != Destination::New {
            if let Some(holder) = target.holder() {
                self.deliveries.lock().await.hold(
                    timing.id.clone(),
                    target.session.clone(),
                    queued.message_id().clone(),
                    holder,
                );
            }
        }
        let acknowledged = queued.flush().await.map_err(RunError::Storage)?;
        target.join_workspace().await;
        target.delivered();
        self.commit_delivery(candidate, &acknowledged, DeliveryKind::Manual(occurrence))
            .await
            .map_err(RunError::Storage)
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
        desktop_tasks::AgentView,
        live_agents::LiveAgents,
        projection_cache::DomainStorage,
        session_files::{Encoding, Header, SessionReader, SessionStore},
        session_inbox::InboxTarget,
        session_sql::SQLITE_SESSION_FORMAT_VERSION,
        sqlite_sessions::{LiveSqliteSessions, SqliteSessions},
    };
    use serde_json::json;

    /// A delivery written through a spine Session's writer stays busy while
    /// the reminder is in the inbox or the Agent runs (`with_running`).
    #[tokio::test]
    async fn a_spine_delivery_is_busy_while_queued_or_running() {
        let root = tempfile::tempdir().unwrap();
        let store: Arc<dyn SessionReader> = Arc::new(
            SqliteSessions::new(
                SessionStore { root: root.path().into(), encoding: Encoding::Zstd, cache: None },
                &json!({"coldAfterDays":0}),
            )
            .unwrap(),
        );
        let header = Header {
            version: SQLITE_SESSION_FORMAT_VERSION,
            stored_version: SQLITE_SESSION_FORMAT_VERSION,
            id: WireText::from("spine-busy"),
            created_at: 1,
            cwd: None,
            parent: None,
            seeded: false,
            origin: None,
            delegation_depth: 0,
            agent_preset: None,
        };
        let writing = Arc::new(LiveSqliteSessions::new(store.clone()));
        let binding = writing.create(&header, None).unwrap().unwrap();
        let queued = crate::live_agents::QueuedReminder::enqueue(binding.clone(), &WireText::from("ping")).unwrap();
        let running = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = running.clone();
        let targets = ScheduleTargets::new(None, Ok(store), None, true)
            .with_session_writers(Some(writing.clone()))
            .with_running(Some(Arc::new(move |_: &WireText| flag.load(std::sync::atomic::Ordering::SeqCst))));
        let task = WireText::from("task");
        let mut executions = Executions::default();
        let hold = |executions: &mut Executions| {
            executions.hold(task.clone(), header.id.clone(), queued.message_id().clone(), Holder::Spine(Arc::downgrade(&binding)))
        };
        hold(&mut executions);
        assert!(executions.busy(&task, &targets).unwrap(), "the reminder is still queued");
        binding.claim_inbox(InboxTarget::NextTurn).unwrap();
        running.store(true, std::sync::atomic::Ordering::SeqCst);
        assert!(executions.busy(&task, &targets).unwrap(), "its turn runs");
        running.store(false, std::sync::atomic::Ordering::SeqCst);
        let turn = binding.open_turn().unwrap();
        assert!(executions.busy(&task, &targets).unwrap(), "idle, but its turn has not ended");
        binding
            .close_turn(turn, crate::sqlite_sessions::SessionEventInput::from_payload("turn/end".into(), &json!({"turn": turn, "reason": {"kind": "completed"}})).unwrap())
            .unwrap();
        assert!(!executions.busy(&task, &targets).unwrap());
        assert!(!executions.busy(&task, &targets).unwrap(), "released");
        hold(&mut executions);
        running.store(true, std::sync::atomic::Ordering::SeqCst);
        let unwatched = ScheduleTargets::new(None, Err("no store".into()), None, true);
        assert!(!executions.busy(&task, &unwatched).unwrap(), "another writer set does not hold it");
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "Schedule delivery is verified on Windows")]
    fn single_reminder_preserves_utf16_and_escapes_dynamic_fields() {
        let at = ScheduleInstant::parse("2026-12-01T00:00:00.000Z").unwrap();
        let prompt = WireText(vec![b'a' as u16, b'\n' as u16, 0xd800]);
        let rendered = render_reminder(&WireText::from("a\"b"), &prompt, at).unwrap();
        let expected = concat!(
            "[SCHEDULE REMINDER]\nThis is a scheduled message from the user\n",
            "schedule_id_json: \"a\\\"b\"\noccurrence_at: 2026-12-01T00:00:00.000Z\n",
            "reminder_prompt_json: \"a\\n\\ud800\"",
        );
        assert_eq!(rendered, WireText::from(expected));
    }

    #[tokio::test]
    #[cfg_attr(not(windows), ignore = "Schedule delivery is verified on Windows")]
    async fn manual_run_keeps_a_paused_occurrence_and_the_timer_batches_due_work() {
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
        let header = Header {
            version: SQLITE_SESSION_FORMAT_VERSION,
            stored_version: SQLITE_SESSION_FORMAT_VERSION,
            id: WireText::from("schedule-fixture"),
            created_at: 1,
            cwd: None,
            parent: None,
            seeded: false,
            origin: None,
            delegation_depth: 0,
            agent_preset: None,
        };
        let writing = Arc::new(LiveSqliteSessions::new(store.clone()));
        let binding = writing.create(&header, None).unwrap().unwrap();
        let agents = Arc::new(LiveAgents::new(Some(writing.clone())));
        let view = AgentView {
            id: header.id.clone(),
            status: "idle".into(),
            delegation_depth: 0,
            next_turn: 0,
            next_step: 0,
        };
        agents
            .enter(&header.id, view, None, Some(binding.clone()))
            .unwrap();
        let targets = ScheduleTargets::new(None, Ok(store.clone()), Some(agents.clone()), true);
        let schedule = ScheduleActivity::from_storage(
            DomainStorage::Json(root.path().join("schedule")),
            Default::default(),
        )
        .unwrap();
        let request = from_value(json!({
            "title":"Test title","prompt":"Original body","timing":{"kind":"after","after_seconds":3600},
            "target":{"kind":"session","sessionId":"schedule-fixture"},
        })).unwrap();
        let entry =
            to_value(schedule.create(request, targets.clone()).await.unwrap()).unwrap();
        let patch = from_value(
            json!({"id":entry["id"],"action":"update","patch":{"active":false}}),
        )
        .unwrap();
        schedule.update(patch, targets.clone()).await.unwrap();
        let request = || from_value(json!({"id":entry["id"]})).unwrap();
        let RunReply::Entry(delivered) = schedule.run(request(), targets.clone()).await.unwrap()
        else {
            panic!("manual delivery reply expected");
        };
        let delivered = to_value(delivered).unwrap();
        assert_eq!(delivered["status"], "paused");
        assert_eq!(delivered["scheduledAt"], entry["scheduledAt"]);
        let inbox = binding.inbox().unwrap();
        let queue = inbox.queue(InboxTarget::NextTurn);
        assert_eq!(queue.len(), 1);
        assert_eq!(
            delivered["lastDelivery"]["messageId"],
            to_value(queue[0].id()).unwrap()
        );
        assert!(store
            .workspace_file_session(&header.id, false)
            .unwrap()
            .is_some());
        assert!(matches!(
            schedule.run(request(), targets.clone()).await.unwrap(),
            RunReply::Pending(_)
        ));
        assert_eq!(
            binding.inbox().unwrap().queue(InboxTarget::NextTurn).len(),
            1
        );
        let original = ScheduleInstant::from_epoch_millis(now().unwrap().epoch_millis() - 120_000)
            .unwrap()
            .to_iso_string();
        for id in ["first-due", "second-due"] {
            let row = serde_json::value::to_raw_value(&json!({
                "record":{"kind":"every","id":id,"title":"Timer","prompt":id,
                    "everySeconds":3600,"scheduledAt":original},
                "target":{"kind":"session","sessionId":"schedule-fixture"},
                "status":"active",
            }))
            .unwrap();
            assert!(schedule.backend.insert_new(id, &row).unwrap());
        }
        let schedule = Arc::new(schedule);
        let changes = Arc::new(tokio::sync::Notify::new());
        let notifier = changes.clone();
        let driver = super::super::ScheduleDriver::start(schedule.clone(), targets, move || {
            notifier.notify_one();
        })
        .unwrap();
        tokio::time::timeout(std::time::Duration::from_secs(15), changes.notified())
            .await
            .expect("automatic reminder did not complete");
        driver.dispose().await;
        let inbox = binding.inbox().unwrap();
        let queue = inbox.queue(InboxTarget::NextTurn);
        assert_eq!(queue.len(), 2);
        let batch = queue[1].json().get();
        assert!(
            batch.contains("[SCHEDULE REMINDER BATCH]")
                && batch.contains("first-due")
                && batch.contains("second-due")
        );
        let message_id = to_value(queue[1].id()).unwrap();
        for id in ["first-due", "second-due"] {
            let reply = schedule
                .view(T_ScheduleViewRequest {
                    f_id: WireText::from(id).into(),
                })
                .await
                .unwrap();
            let ViewReply::Entry(entry) = reply else {
                panic!("timed catalog entry missing")
            };
            let entry = to_value(entry).unwrap();
            assert_eq!(entry["lastDelivery"]["messageId"], message_id);
            assert!(entry["scheduledAt"].as_str().unwrap() > original.as_str());
        }
        agents.close().await.unwrap();
        writing.close().await.unwrap();
        schedule.close().unwrap();
    }
}
