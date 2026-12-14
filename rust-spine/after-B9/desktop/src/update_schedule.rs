use std::{sync::Mutex, time::Duration};
use tauri::AppHandle;
use tokio::{sync::watch, task::AbortHandle, time::Instant};

#[path = "update_schedule_contract.rs"]
mod source;

struct Configuration {
    interval: u64,
    backoff: u64,
    jitter: f64,
}

fn js_number(text: &str) -> Option<f64> {
    let text = text.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}');
    if text.is_empty() {
        return Some(0.0);
    }
    for (prefix, radix) in [("0x", 16), ("0o", 8), ("0b", 2)] {
        if text
            .get(..2)
            .is_some_and(|s| s.eq_ignore_ascii_case(prefix))
            && text.len() > 2
        {
            return text[2..].chars().try_fold(0.0, |value, digit| {
                Some(value * f64::from(radix) + f64::from(digit.to_digit(radix)?))
            });
        }
    }
    text.parse::<f64>().ok()
}

pub(crate) fn duration_setting(
    get: impl FnOnce(&str) -> Option<String>,
    name: &str,
    fallback: u64,
) -> Result<u64, String> {
    let value = get(name).map_or(Some(fallback as f64), |input| js_number(&input));
    match value {
        Some(ms)
            if ms.fract() == 0.0
                && (source::MIN_DURATION as f64..=source::MAX_DURATION as f64).contains(&ms) =>
        {
            Ok(ms as u64)
        }
        _ => Err(format!(
            "{name} must be an integer from {} through {}",
            source::MIN_DURATION,
            source::MAX_DURATION
        )),
    }
}

impl Configuration {
    fn read(env: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let interval = duration_setting(&env, source::INTERVAL_ENV, source::DEFAULT_INTERVAL)?;
        let backoff = duration_setting(
            &env,
            source::BACKOFF_ENV,
            source::DEFAULT_BACKOFF.max(interval),
        )?;
        let jitter = env(source::JITTER_ENV)
            .map(|value| js_number(&value))
            .unwrap_or(Some(source::DEFAULT_JITTER))
            .filter(|value| (0.0..=1.0).contains(value));
        match jitter {
            Some(jitter) if backoff >= interval => Ok(Self { interval, backoff, jitter }),
            _ => Err("desktop update: check jitter must be in [0, 1] and max backoff must cover the check interval".into()),
        }
    }
}

struct Flight {
    manual: bool,
    completion: watch::Sender<()>,
}

struct Schedule {
    config: Configuration,
    delay: u64,
    deadline: Option<Instant>,
    timer: Option<AbortHandle>,
    pending: Option<Flight>,
}

#[derive(Default)]
pub(super) struct Poller(Mutex<Option<Schedule>>);

pub(super) enum Request {
    Start,
    Join(watch::Receiver<()>),
    Skip,
}

impl Poller {
    pub(super) fn initialize(&self) -> Result<(), String> {
        let config = Configuration::read(|name| std::env::var(name).ok())?;
        *self.0.lock().unwrap() = Some(Schedule {
            delay: config.interval,
            config,
            deadline: None,
            timer: None,
            pending: None,
        });
        Ok(())
    }

    /// Whether this platform runs the update feed at all.
    pub(super) fn active(&self) -> bool {
        self.0.lock().unwrap().is_some()
    }

    pub(super) fn start(&self, manual: bool, force: bool, timer: Option<Instant>) -> Request {
        let mut owner = self.0.lock().unwrap();
        let Some(poll) = owner.as_mut() else {
            return Request::Skip;
        };
        if timer.is_some() && timer != poll.deadline {
            return Request::Skip;
        }
        if let Some(flight) = &mut poll.pending {
            flight.manual |= manual;
            return Request::Join(flight.completion.subscribe());
        }
        if !force && poll.deadline.is_some_and(|at| Instant::now() < at) {
            return Request::Skip;
        }
        if let Some(old) = poll.timer.take() {
            old.abort();
        }
        poll.deadline = None;
        let (completion, _) = watch::channel(());
        poll.pending = Some(Flight { manual, completion });
        Request::Start
    }

    pub(super) fn complete(&self, app: &AppHandle, failed: bool, apply: impl FnOnce(bool)) {
        let mut owner = self.0.lock().unwrap();
        let Some(poll) = owner.as_mut() else { return };
        let Some(flight) = poll.pending.take() else {
            return;
        };
        apply(flight.manual);
        let random = uuid::Uuid::new_v4().into_bytes();
        let word = u64::from_be_bytes(random[8..].try_into().expect("UUID tail is eight bytes"));
        // UUID's leading bits in this half encode its variant. Retain the random 53 bits.
        let sample = ((word >> 9) & ((1 << 53) - 1)) as f64 / (1_u64 << 53) as f64;
        let (delay, wait) = source::next_delay(
            poll.delay,
            failed,
            poll.config.interval,
            poll.config.backoff,
            poll.config.jitter,
            sample,
        );
        poll.delay = delay;
        let deadline = Instant::now() + Duration::from_millis(wait);
        poll.deadline = Some(deadline);
        let app = app.clone();
        poll.timer = Some(
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep_until(deadline).await;
                // The check may retire its timer. Run it in a separate task.
                crate::update_feed::wake(&app, Some(deadline));
            })
            .inner()
            .abort_handle(),
        );
        drop(flight);
    }

    pub(super) fn dispose(&self) {
        if let Some(poll) = self.0.lock().unwrap().take() {
            if let Some(timer) = poll.timer {
                timer.abort();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schedule_reads_original_environment_ranges() {
        let config = Configuration::read(|name| match name {
            source::INTERVAL_ENV => Some(" 0x1000 ".into()),
            source::JITTER_ENV => Some("0.25".into()),
            _ => None,
        })
        .unwrap();
        assert_eq!(
            (config.interval, config.backoff, config.jitter),
            (4096, 3_600_000, 0.25)
        );
        assert!(Configuration::read(|_| Some(String::new())).is_err());
    }

    #[test]
    fn manual_check_joins_the_current_flight_and_disposal_settles_waiters() {
        let poller = Poller::default();
        poller.initialize().unwrap();
        assert!(matches!(poller.start(false, false, None), Request::Start));
        let Request::Join(joined) = poller.start(true, true, None) else {
            panic!("manual check must join current work");
        };
        assert!(
            poller
                .0
                .lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .pending
                .as_ref()
                .unwrap()
                .manual
        );
        poller.dispose();
        assert!(joined.has_changed().is_err());
        assert!(matches!(poller.start(true, true, None), Request::Skip));
    }

    #[test]
    fn forced_policy_check_bypasses_the_deadline_without_marking_the_check_manual() {
        let poller = Poller::default();
        poller.initialize().unwrap();
        let due = Instant::now() + Duration::from_secs(60);
        poller.0.lock().unwrap().as_mut().unwrap().deadline = Some(due);
        assert!(matches!(poller.start(false, false, None), Request::Skip));
        assert!(matches!(poller.start(false, true, None), Request::Start));
        let owner = poller.0.lock().unwrap();
        let check = owner.as_ref().unwrap().pending.as_ref().unwrap();
        assert!(!check.manual);
    }

    #[test]
    fn schedule_backs_off_from_completion_and_resets_after_success() {
        let interval = 10_000;
        let backoff = 25_000;
        assert_eq!(
            source::next_delay(interval, true, interval, backoff, 0.2, 0.5),
            (20_000, 20_000)
        );
        assert_eq!(
            source::next_delay(20_000, true, interval, backoff, 0.2, 0.5),
            (25_000, 22_500)
        );
        assert_eq!(
            source::next_delay(25_000, false, interval, backoff, 0.2, 0.5),
            (10_000, 10_000)
        );
    }
}
