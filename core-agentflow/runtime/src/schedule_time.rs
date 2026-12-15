//! Wall-clock wakeups and fixed-rate decisions used by Schedule delivery.
use crate::wire::WireText;
use chrono::{DateTime, Datelike, SecondsFormat, Utc};
use std::{
    collections::{HashMap, HashSet},
    future::Future,
    panic::{catch_unwind, AssertUnwindSafe},
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::{
    runtime::Handle,
    sync::{watch, Notify},
    task::AbortHandle,
    time::Instant,
};

const MAX_DELAY_MS: i64 =
    crate::scalar_declarations::port_time_source_dde61db91d08::C_MAX_TIMER_DELAY_MS as i64;

#[derive(Default)]
struct State {
    timer: Option<(u64, AbortHandle)>,
    generation: u64,
    closing: bool,
    running: bool,
    accepted: bool,
    requested: bool,
}

impl State {
    fn cancel_timer(&mut self) {
        if let Some((_, task)) = self.timer.take() {
            task.abort();
        }
    }

    fn request(&mut self) {
        if self.running {
            self.requested = true;
        } else {
            self.running = true;
            self.accepted = true;
        }
    }
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    wake: Notify,
    finished: watch::Sender<bool>,
}

pub struct TimeSource {
    shared: Arc<Shared>,
    runtime: Handle,
}

impl TimeSource {
    pub fn new<F, Fut, ErrorReporter>(
        on_time: F,
        report_failure: ErrorReporter,
    ) -> Result<Self, String>
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), String>> + Send + 'static,
        ErrorReporter: Fn(String) + Send + 'static,
    {
        let runtime = Handle::try_current().map_err(|error| error.to_string())?;
        let shared = Arc::new(Shared::default());
        runtime.spawn(dispatch(shared.clone(), Arc::new(on_time), report_failure));
        Ok(Self { shared, runtime })
    }

    pub fn request(&self) {
        let mut state = self.shared.state.lock().unwrap();
        if !state.closing {
            state.cancel_timer();
            state.request();
            self.shared.wake.notify_one();
        }
    }

    pub fn arm(&self, next: Option<i64>) {
        let mut state = self.shared.state.lock().unwrap();
        if state.closing {
            return;
        }
        state.cancel_timer();
        let Some(next) = next else { return };
        state.generation = state.generation.wrapping_add(1);
        let generation = state.generation;
        let delay = delay_ms(next, Utc::now().timestamp_millis());
        let deadline = Instant::now() + Duration::from_millis(delay);
        let shared = Arc::downgrade(&self.shared);
        let timer = self.runtime.spawn(async move {
            tokio::time::sleep_until(deadline).await;
            let Some(shared) = shared.upgrade() else {
                return;
            };
            let mut state = shared.state.lock().unwrap();
            if state.closing
                || !state
                    .timer
                    .as_ref()
                    .is_some_and(|(current, _)| *current == generation)
            {
                return;
            }
            state.timer.take();
            state.request();
            shared.wake.notify_one();
        });
        state.timer = Some((generation, timer.abort_handle()));
    }

    fn stop(&self) {
        let mut state = self.shared.state.lock().unwrap();
        state.closing = true;
        state.requested = false;
        state.cancel_timer();
        self.shared.wake.notify_one();
    }

    pub async fn dispose(&self) {
        let mut finished = self.shared.finished.subscribe();
        self.stop();
        let _ = finished.wait_for(|finished| *finished).await;
    }
}

impl Drop for TimeSource {
    fn drop(&mut self) {
        self.stop();
    }
}

fn delay_ms(next: i64, now: i64) -> u64 {
    next.saturating_sub(now).clamp(1, MAX_DELAY_MS) as u64
}

async fn dispatch<F, Fut, ErrorReporter>(
    shared: Arc<Shared>,
    on_time: Arc<F>,
    report_failure: ErrorReporter,
) where
    F: Fn() -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<(), String>> + Send + 'static,
    ErrorReporter: Fn(String),
{
    loop {
        let accepted = {
            let mut state = shared.state.lock().unwrap();
            if state.closing && !state.accepted {
                break;
            }
            std::mem::take(&mut state.accepted)
        };
        if !accepted {
            shared.wake.notified().await;
            continue;
        }
        let on_time = on_time.clone();
        let failure = match tokio::spawn(async move { on_time().await }).await {
            Ok(Ok(())) => None,
            Ok(Err(error)) => Some(error),
            Err(error) => Some(error.to_string()),
        };
        if let Some(error) = failure {
            if catch_unwind(AssertUnwindSafe(|| report_failure(error))).is_err() {
                eprintln!("Schedule timer failure reporter panicked");
            }
        }
        let mut state = shared.state.lock().unwrap();
        if std::mem::take(&mut state.requested) && !state.closing {
            state.cancel_timer();
            state.accepted = true;
        } else {
            state.running = false;
        }
    }
    shared.finished.send_replace(true);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ScheduleInstant(i64);

impl ScheduleInstant {
    pub fn from_epoch_millis(epoch: i64) -> Option<Self> {
        let date = DateTime::<Utc>::from_timestamp_millis(epoch)?;
        (1..=9999).contains(&date.year()).then_some(Self(epoch))
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let malformed = || "Schedule occurrence must be a canonical UTC instant".to_owned();
        if text.len() != 24
            || !text.ends_with('Z')
            || text
                .as_bytes()
                .get(17)
                .is_none_or(|digit| !matches!(digit, b'0'..=b'5'))
        {
            return Err(malformed());
        }
        let date = DateTime::parse_from_rfc3339(text).map_err(|_| malformed())?;
        if date.to_rfc3339_opts(SecondsFormat::Millis, true) != text {
            return Err(malformed());
        }
        Self::from_epoch_millis(date.timestamp_millis()).ok_or_else(malformed)
    }

    pub fn epoch_millis(self) -> i64 {
        self.0
    }

    pub fn to_iso_string(self) -> String {
        DateTime::<Utc>::from_timestamp_millis(self.0)
            .expect("validated Schedule instant")
            .to_rfc3339_opts(SecondsFormat::Millis, true)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Occurrence {
    pub due: ScheduleInstant,
    pub next: Option<ScheduleInstant>,
}

pub fn every_occurrence(
    first: ScheduleInstant,
    interval_seconds: u64,
    accepted: ScheduleInstant,
) -> Result<Occurrence, String> {
    let interval = interval_seconds
        .checked_mul(1_000)
        .filter(|&millis| millis > 0 && millis <= 9_007_199_254_740_991)
        .ok_or("Schedule interval milliseconds must be a positive safe integer")?
        as i64;
    if accepted < first {
        return Err("Schedule dispatch cannot precede its occurrence".into());
    }
    let occurrence = accepted.0 - (accepted.0 - first.0) % interval;
    Ok(Occurrence {
        due: ScheduleInstant(occurrence),
        next: ScheduleInstant::from_epoch_millis(occurrence + interval),
    })
}

pub fn delivery_floor(
    next: ScheduleInstant,
    occurrence: ScheduleInstant,
    delivered: ScheduleInstant,
    interval_ms: i64,
) -> i64 {
    let anchor = if next.0 - occurrence.0 >= interval_ms {
        occurrence
    } else {
        delivered
    };
    anchor.0.saturating_add(interval_ms)
}

#[derive(Debug, PartialEq, Eq)]
pub enum Destination {
    Session(WireText),
    NewOnce(WireText),
    New,
}

impl Destination {
    pub fn session_id(&self) -> Option<&WireText> {
        match self {
            Self::Session(id) | Self::NewOnce(id) => Some(id),
            Self::New => None,
        }
    }
}

pub struct TaskTiming {
    pub id: WireText,
    pub active: bool,
    pub destination: Destination,
    pub recurring: bool,
    pub scheduled_at: ScheduleInstant,
    pub last_delivery: Option<(ScheduleInstant, ScheduleInstant)>,
}

impl TaskTiming {
    pub fn next_admission(&self, new_session_interval_ms: i64) -> Option<i64> {
        const DELIVERY_INTERVAL_MS: i64 =
            crate::scalar_declarations::port_domain_451bc2d21071::C_MIN_EVERY_INTERVAL_SECONDS
                as i64
                * 1000;
        let interval = if self.destination == Destination::New {
            new_session_interval_ms
        } else {
            DELIVERY_INTERVAL_MS
        };
        self.last_delivery.map(|(occurrence, delivered)| {
            delivery_floor(self.scheduled_at, occurrence, delivered, interval)
        })
    }
}

/// Returns due groups in storage order. A new or one-shot destination stays separate.
pub fn due_groups<'a>(
    tasks: impl IntoIterator<Item = &'a TaskTiming>,
    executing: &HashSet<WireText>,
    now: ScheduleInstant,
) -> Vec<Vec<&'a TaskTiming>> {
    let mut groups: Vec<Vec<&TaskTiming>> = Vec::new();
    let mut recurring = HashMap::new();
    for task in tasks
        .into_iter()
        .filter(|task| task.active && task.scheduled_at <= now && !executing.contains(&task.id))
    {
        if let Destination::Session(session) = &task.destination {
            if task.recurring {
                let index = recurring.entry(session).or_insert_with(|| {
                    groups.push(Vec::new());
                    groups.len() - 1
                });
                groups[*index].push(task);
                continue;
            }
        }
        groups.push(vec![task]);
    }
    groups
}

pub fn next_wakeup(
    tasks: &[TaskTiming],
    executing: &HashSet<WireText>,
    failed: &HashSet<WireText>,
    new_session_interval_ms: i64,
) -> Option<i64> {
    tasks
        .iter()
        .filter(|task| task.active && !executing.contains(&task.id) && !failed.contains(&task.id))
        .map(|task| {
            let target = task.scheduled_at.epoch_millis();
            task.next_admission(new_session_interval_ms)
                .map_or(target, |floor| target.max(floor))
        })
        .min()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(not(windows), ignore = "Schedule timing parity is verified on Windows")]
    fn fixed_rate_and_due_groups_keep_original_occurrence_boundaries() {
        let at = |epoch| ScheduleInstant::from_epoch_millis(epoch).unwrap();
        let max = ScheduleInstant::parse("9999-12-31T23:59:59.999Z").unwrap();
        assert_eq!(
            every_occurrence(at(0), 60, at(121_500)).unwrap(),
            Occurrence {
                due: at(120_000),
                next: Some(at(180_000))
            }
        );
        assert_eq!(every_occurrence(max, 60, max).unwrap().next, None);
        assert!(every_occurrence(at(1), 60, at(0)).is_err());
        assert_eq!(delay_ms(i64::MAX, -1), MAX_DELAY_MS as u64);
        assert_eq!(delay_ms(0, 0), 1);

        let task = |id: &str, destination, recurring| TaskTiming {
            id: id.into(),
            active: true,
            destination,
            recurring,
            scheduled_at: at(60_000),
            last_delivery: Some((at(0), at(500))),
        };
        let tasks = [
            task("a", Destination::Session("target".into()), true),
            task("b", Destination::NewOnce("target".into()), true),
            task("c", Destination::Session("target".into()), true),
            task("d", Destination::New, false),
        ];
        let names = due_groups(&tasks, &HashSet::new(), at(60_000))
            .into_iter()
            .map(|group| {
                group
                    .into_iter()
                    .map(|task| task.id.clone())
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        assert_eq!(
            names,
            [
                vec![WireText::from("a"), WireText::from("c")],
                vec![WireText::from("b")],
                vec![WireText::from("d")],
            ]
        );
        let excluded = HashSet::from(["a".into(), "b".into(), "c".into()]);
        assert_eq!(
            next_wakeup(&tasks, &excluded, &HashSet::new(), 120_000),
            Some(120_500)
        );
    }

    #[tokio::test]
    #[cfg_attr(
        not(windows),
        ignore = "Schedule timer execution is verified on Windows"
    )]
    async fn coalesces_requests_and_waits_for_the_accepted_callback() {
        use tokio::sync::{mpsc, Semaphore};
        let (started, mut calls) = mpsc::unbounded_channel();
        let release = Arc::new(Semaphore::new(0));
        let callback_release = release.clone();
        let timer = Arc::new(
            TimeSource::new(
                move || {
                    let callback_release = callback_release.clone();
                    started.send(()).unwrap();
                    async move {
                        callback_release.acquire().await.unwrap().forget();
                        Ok(())
                    }
                },
                |error| panic!("{error}"),
            )
            .unwrap(),
        );
        let timeout = Duration::from_secs(5);
        timer.request();
        tokio::time::timeout(timeout, calls.recv())
            .await
            .unwrap()
            .unwrap();
        for _ in 0..3 {
            timer.request();
        }
        release.add_permits(1);
        tokio::time::timeout(timeout, calls.recv())
            .await
            .unwrap()
            .unwrap();
        let stopping = tokio::spawn({
            let timer = timer.clone();
            async move { timer.dispose().await }
        });
        tokio::task::yield_now().await;
        assert!(!stopping.is_finished());
        release.add_permits(1);
        tokio::time::timeout(timeout, stopping)
            .await
            .unwrap()
            .unwrap();
        timer.request();
        assert!(calls.try_recv().is_err());
    }
}
