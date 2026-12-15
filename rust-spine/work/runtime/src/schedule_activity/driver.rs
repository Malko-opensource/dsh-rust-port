//! Host-owned time production and automatic Session inbox delivery.
use super::{
    delivery::{now, reminder_prompt, render_reminder, RunError},
    destination::ResolvedDelivery,
    DeliveryCandidate, DeliveryKind, ScheduleActivity, ScheduleTargets,
};
use crate::{
    schedule_time::{
        due_groups, next_wakeup, Destination, Occurrence, ScheduleInstant, TimeSource,
    },
    wire::WireText,
};
use serde::Serialize;
use std::{
    collections::{HashMap, HashSet},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, OnceLock,
    },
};
use tokio::task::JoinHandle;

pub struct ScheduleDriver {
    core: Arc<Driver>,
    watch_agents: Option<JoinHandle<()>>,
}

struct Driver {
    activity: Arc<ScheduleActivity>,
    targets: ScheduleTargets,
    changed: Box<dyn Fn() + Send + Sync>,
    stopping: AtomicBool,
    time: OnceLock<TimeSource>,
}

impl ScheduleDriver {
    pub fn start(
        activity: Arc<ScheduleActivity>,
        targets: ScheduleTargets,
        changed: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, String> {
        let mut updates = targets
            .agents
            .as_ref()
            .map(|agents| agents.subscribe_activity());
        let core = Arc::new(Driver {
            activity,
            targets,
            changed: Box::new(changed),
            stopping: AtomicBool::new(false),
            time: OnceLock::new(),
        });
        let weak = Arc::downgrade(&core);
        let time = TimeSource::new(
            move || {
                let weak = weak.clone();
                async move {
                    match weak.upgrade() {
                        Some(driver) => driver.drive().await.map_err(|error| format!("{error:?}")),
                        None => Ok(()),
                    }
                }
            },
            |error| eprintln!("Schedule time dispatch failed: {error}"),
        )?;
        let time = core.time.get_or_init(|| time);
        let weak = Arc::downgrade(&core);
        let watch_agents = updates.take().map(|mut updates| {
            tokio::spawn(async move {
                while updates.changed().await.is_ok() {
                    let Some(core) = weak.upgrade() else { return };
                    core.request();
                }
            })
        });
        time.request();
        Ok(Self { core, watch_agents })
    }

    pub fn request(&self) {
        self.core.request();
    }

    /// A handle that requests a drive while this driver lives
    /// ([`Self::request`]), for services that share the driver.
    pub fn requester(&self) -> Arc<dyn Fn() + Send + Sync> {
        let core = Arc::downgrade(&self.core);
        Arc::new(move || {
            if let Some(core) = core.upgrade() {
                core.request();
            }
        })
    }

    pub async fn dispose(&self) {
        self.core.stopping.store(true, Ordering::Release);
        if let Some(watch) = &self.watch_agents {
            watch.abort();
        }
        if let Some(time) = self.core.time.get() {
            time.dispose().await;
        }
    }
}

impl Drop for ScheduleDriver {
    fn drop(&mut self) {
        self.core.stopping.store(true, Ordering::Release);
        if let Some(watch) = &self.watch_agents {
            watch.abort();
        }
    }
}

struct Delivery {
    candidate: DeliveryCandidate,
    occurrence: Occurrence,
    prompt: WireText,
}

#[derive(Serialize)]
struct FramedReminder<'a> {
    schedule_id: &'a WireText,
    occurrence_at: String,
    reminder_prompt: &'a WireText,
}

fn batch_framing(deliveries: &[Delivery]) -> Result<WireText, RunError> {
    let payload: Vec<_> = deliveries
        .iter()
        .map(|entry| FramedReminder {
            schedule_id: &entry.candidate.timing().id,
            occurrence_at: entry.occurrence.due.to_iso_string(),
            reminder_prompt: &entry.prompt,
        })
        .collect();
    let json = serde_json::value::to_raw_value(&payload)
        .map_err(|error| RunError::Storage(error.to_string()))?;
    Ok(WireText::from(
        format!(
        "[SCHEDULE REMINDER BATCH]\nThis is a scheduled message from the user\nreminders_json: {}",
        json.get(),
    )
        .as_str(),
    ))
}

impl Driver {
    fn request(&self) {
        if !self.stopping.load(Ordering::Acquire) {
            if let Some(time) = self.time.get() {
                time.request();
            }
        }
    }

    async fn drive(&self) -> Result<(), RunError> {
        let _transaction = self.activity.mutations.lock().await;
        if self.stopping.load(Ordering::Acquire) {
            return Ok(());
        }
        let time = self
            .time
            .get()
            .expect("driver armed after mounting its time source");
        time.arm(None);
        let before = self
            .activity
            .delivery_candidates()
            .await
            .map_err(RunError::Storage)?;
        let timings = || before.iter().map(DeliveryCandidate::timing);
        let (executing, released) = self
            .activity
            .deliveries
            .lock()
            .await
            .currently_held(timings(), &self.targets)?;
        if released {
            (self.changed)();
        }
        let groups: Vec<_> = due_groups(timings(), &executing, now()?)
            .into_iter()
            .map(|group| {
                group
                    .into_iter()
                    .map(|task| task.id.clone())
                    .collect::<Vec<_>>()
            })
            .collect();
        let mut failed = HashSet::new();
        if !groups.is_empty() {
            let mut candidates: HashMap<_, _> = before
                .into_iter()
                .map(|candidate| (candidate.timing().id.clone(), candidate))
                .collect();
            for group in groups {
                if self.stopping.load(Ordering::Acquire) {
                    return Ok(());
                }
                let group: Vec<_> = group
                    .iter()
                    .filter_map(|id| candidates.remove(id))
                    .collect();
                if let Err(error) = self.deliver_group(group, &mut failed).await {
                    eprintln!("Schedule timed reminder was not acknowledged: {error:?}");
                }
            }
        }
        if !self.stopping.load(Ordering::Acquire) {
            let tasks = self
                .activity
                .timing_snapshot()
                .await
                .map_err(RunError::Storage)?;
            let (executing, released) = self
                .activity
                .deliveries
                .lock()
                .await
                .currently_held(&tasks, &self.targets)?;
            if released {
                (self.changed)();
            }
            time.arm(next_wakeup(
                &tasks,
                &executing,
                &failed,
                self.activity.config.new_session_interval_ms,
            ));
        }
        Ok(())
    }

    async fn deliver_group(
        &self,
        group: Vec<DeliveryCandidate>,
        failed: &mut HashSet<WireText>,
    ) -> Result<(), RunError> {
        let mut admitted = Vec::new();
        let interval = self.activity.config.new_session_interval_ms;
        let checked_at = now()?;
        let due: Vec<_> = group
            .into_iter()
            .filter(|candidate| {
                let task = candidate.timing();
                task.active
                    && task.scheduled_at <= checked_at
                    && task
                        .next_admission(interval)
                        .is_none_or(|floor| floor <= checked_at.epoch_millis())
            })
            .collect();
        failed.extend(due.iter().map(|candidate| candidate.timing().id.clone()));
        for candidate in due {
            if self
                .activity
                .recover_pending(&candidate, &self.targets)
                .await?
            {
                continue;
            }
            admitted.push(candidate);
        }
        let Some(first) = admitted.first_mut() else {
            return Ok(());
        };
        let timing = first.timing();
        let batch = timing.recurring && matches!(&timing.destination, Destination::Session(_));
        let target = self
            .activity
            .resolve_delivery(first, self.targets.clone())
            .await?;
        let result = self.publish_group(admitted, batch, &target, failed).await;
        target.finish().await;
        result
    }

    async fn publish_group(
        &self,
        admitted: Vec<DeliveryCandidate>,
        batch: bool,
        target: &ResolvedDelivery,
        failed: &mut HashSet<WireText>,
    ) -> Result<(), RunError> {
        if self.stopping.load(Ordering::Acquire) {
            return Ok(());
        }
        let accepted = now()?;
        let mut deliveries = Vec::new();
        for candidate in admitted {
            // Re-check the committed occurrence after resolving the Agent.
            if let Some(occurrence) = candidate.occurrence(accepted).map_err(RunError::Storage)? {
                let prompt = reminder_prompt(&candidate)?;
                deliveries.push(Delivery {
                    candidate,
                    occurrence,
                    prompt,
                });
            } else {
                failed.remove(&candidate.timing().id);
            }
        }
        let Some(first) = deliveries.first() else {
            return Ok(());
        };
        let text = if batch {
            batch_framing(&deliveries)?
        } else {
            render_reminder(
                &first.candidate.timing().id,
                &first.prompt,
                first.occurrence.due,
            )?
        };
        let queued = target.queue(&text)?;
        if target.holder().is_some() {
            let mut executions = self.activity.deliveries.lock().await;
            for entry in &deliveries {
                if let (true, Some(holder)) =
                    (entry.candidate.timing().destination != Destination::New, target.holder())
                {
                    executions.hold(
                        entry.candidate.timing().id.clone(),
                        target.session.clone(),
                        queued.message_id().clone(),
                        holder,
                    );
                }
            }
        }
        let ack = queued.flush().await.map_err(RunError::Storage)?;
        target.join_workspace().await;
        target.delivered();
        for entry in deliveries {
            let id = entry.candidate.timing().id.clone();
            self.activity
                .commit_delivery(entry.candidate, &ack, DeliveryKind::Timed(entry.occurrence))
                .await
                .map_err(RunError::Storage)?;
            failed.remove(&id);
            (self.changed)();
        }
        Ok(())
    }
}
