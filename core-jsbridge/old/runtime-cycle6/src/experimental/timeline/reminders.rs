//! Port of `src/reminders.ts`: the stale-plan reminder and the debounced P0 notice.
//!
//! The host counts main-agent iterations per turn (`agent/request`), resets the count after a
//! successful `timeline_tasks` result, asks [`maintenance_context`] at request admission
//! (`timeline:maintenance`, order 121), and on `timeline/priority` injects [`priority_notice`]
//! into a running owner agent after [`PRIORITY_DEBOUNCE_MS`], replacing its previous notice.

use super::json::stringify;
use super::policy::fixed_text;
use super::records::to_value;
use super::tasks::PrioritizedTask;

/// Quick P0 edits coalesce before one notice is admitted.
pub const PRIORITY_DEBOUNCE_MS: u64 = 750;
/// Message source kind of the P0 notice.
pub const PRIORITY_SOURCE_KIND: &str = "timeline-priority";

pub const CHECKPOINT_REMINDER: &str = "Task progress checkpoint: Save changes to the current goal’s tree, or start one if this multi-step goal has none. Use timeline_pull when choosing the next task.";

/// Iterations without a task update, per agent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StaleCounter {
    pub turn: Option<u64>,
    pub step: Option<u64>,
    pub stale: f64,
}

impl StaleCounter {
    /// `agent/request` for a manager this installation owns (not aborted, not disposed).
    pub fn request(&mut self, turn: u64, step: u64) {
        if self.turn != Some(turn) {
            *self = StaleCounter {
                turn: Some(turn),
                step: None,
                stale: 0.0,
            };
        }
        if self.step == Some(step) {
            return;
        }
        self.step = Some(step);
        self.stale += 1.0;
    }

    /// A successful `timeline_tasks` result.
    pub fn task_update(&mut self) {
        self.stale = 0.0;
    }
}

/// The `timeline:maintenance` context.
pub fn maintenance_context(
    counter: Option<&StaleCounter>,
    reminder_iterations: f64,
) -> &'static str {
    match counter {
        Some(c) if c.stale >= reminder_iterations => CHECKPOINT_REMINDER,
        _ => "",
    }
}

/// The P0 notice: `(summary, text)`.
pub fn priority_notice(
    language: &str,
    ui_language: &str,
    prioritized: &[PrioritizedTask],
) -> (String, String) {
    (
        fixed_text(language, ui_language).priority.into(),
        format!(
            "Timeline priority update: P0 changed. At the next safe checkpoint, prefer the highest-priority eligible work within the current goal.\nEligible prioritized tasks: {}",
            stringify(&to_value(&prioritized))
        ),
    )
}
