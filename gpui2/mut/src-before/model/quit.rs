//! The quit sequence (desktop/src/quit.rs `request` / `begin_stop`, and the
//! GPUI finding in integrator/handoff/gpui.md): inspect the task roster,
//! confirm where the original confirms (Windows only), hide the windows,
//! close the Backend off the UI thread, and only then quit the app. GPUI
//! gives `on_app_quit` futures 200 ms, too short for the Backend's teardown,
//! and a teardown that blocks the UI thread waits for UI tasks that hold Host
//! admissions, so the order is the shell's own. Toolkit-free.

/// Where the quit sequence is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phase {
    #[default]
    Idle,
    /// The task roster is being inspected (and, on Windows, confirmed).
    Inspecting,
    /// Accepted: the Backend is closing.
    Closing,
    /// The Backend is closed; the app quits.
    Done,
}

/// What the shell does next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Nothing (a quit is already under way, or the answer is stale).
    Nothing,
    /// Inspect the task roster (`desktop_core::quit::inspection`).
    Inspect,
    /// Ask the user; `detail` is the warning line of the quit dialog row.
    Confirm { detail: &'static str },
    /// Hide the windows and close the Backend (off the UI thread).
    CloseBackend,
    /// Back to idle (the user declined).
    Restore,
    /// Call `cx.quit()`.
    QuitApp,
}

/// English quit dialog details by decision row (`quit_copy::WINDOWS` "en":
/// 0 no Host, 1 unavailable, then 2 + active + 2 * scheduled).
pub const DETAILS: [Option<&str>; 6] = [
    None,
    Some("Running tasks will be interrupted."),
    None,
    Some("Running tasks will be interrupted."),
    Some("Scheduled tasks will not run while the app is closed."),
    Some("Running tasks will be interrupted, and scheduled tasks will not run while the app is closed."),
];

/// How a Backend close ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CloseOutcome {
    Closed,
    /// The teardown ran and reported a failure (the Host is stopped as far
    /// as it could be).
    Failed(String),
    /// The close never ran (its thread or runtime could not start).
    NotStarted(String),
}

#[derive(Debug, Default)]
pub struct QuitFlow {
    pub phase: Phase,
    /// The platform confirms quitting with running or scheduled tasks
    /// (the original does on Windows; macOS and Linux quit at once).
    pub confirms: bool,
    /// The failure a close that ran reported (the quit went ahead).
    pub close_failure: Option<String>,
}

impl QuitFlow {
    pub fn new(confirms: bool) -> Self {
        Self { phase: Phase::Idle, confirms, close_failure: None }
    }

    /// A quit request (menu, shortcut, last window closed).
    pub fn request(&mut self) -> Step {
        if self.phase != Phase::Idle {
            return Step::Nothing;
        }
        self.phase = Phase::Inspecting;
        Step::Inspect
    }

    /// The roster inspection answered with its decision row.
    pub fn inspected(&mut self, row: usize) -> Step {
        if self.phase != Phase::Inspecting {
            return Step::Nothing;
        }
        match DETAILS.get(row).copied().flatten() {
            Some(detail) if self.confirms => Step::Confirm { detail },
            _ => self.accept(),
        }
    }

    /// The user answered the confirmation.
    pub fn confirmed(&mut self, accepted: bool) -> Step {
        if self.phase != Phase::Inspecting {
            return Step::Nothing;
        }
        if accepted {
            self.accept()
        } else {
            self.phase = Phase::Idle;
            Step::Restore
        }
    }

    fn accept(&mut self) -> Step {
        self.phase = Phase::Closing;
        Step::CloseBackend
    }

    /// The close finished. A close that ran and failed still quits, as the
    /// Tauri shell does (desktop/src/quit.rs logs the cleanup failure, then
    /// exits): the teardown has stopped the Host, and keeping a windowless
    /// app alive would not bring it back. A close that never ran does not.
    pub fn close_finished(&mut self, outcome: CloseOutcome) -> Step {
        match outcome {
            CloseOutcome::Closed => self.backend_closed(),
            CloseOutcome::Failed(error) => {
                let step = self.backend_closed();
                if step == Step::QuitApp {
                    self.close_failure = Some(error);
                }
                step
            }
            CloseOutcome::NotStarted(_) => self.close_failed(),
        }
    }

    /// The Backend could not be closed (its cleanup did not even start):
    /// the app does not quit with the Backend open; back to idle, so the
    /// shell restores its window and a later request tries again.
    pub fn close_failed(&mut self) -> Step {
        if self.phase != Phase::Closing {
            return Step::Nothing;
        }
        self.phase = Phase::Idle;
        Step::Restore
    }

    /// The Backend finished closing (a teardown that reported a failure has
    /// still stopped the Host: the app quits).
    pub fn backend_closed(&mut self) -> Step {
        if self.phase != Phase::Closing {
            return Step::Nothing;
        }
        self.phase = Phase::Done;
        Step::QuitApp
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_backend_closes_before_the_app_quits() {
        let mut flow = QuitFlow::new(false);
        assert_eq!(flow.request(), Step::Inspect);
        assert_eq!(flow.request(), Step::Nothing, "a repeated request shares the one in flight");
        assert_eq!(flow.backend_closed(), Step::Nothing, "no quit before the Backend closes");
        assert_eq!(flow.inspected(3), Step::CloseBackend, "macOS and Linux do not confirm");
        assert_eq!(flow.request(), Step::Nothing);
        assert_eq!(flow.backend_closed(), Step::QuitApp);
        assert_eq!(flow.phase, Phase::Done);
    }

    #[test]
    fn a_close_that_ran_and_failed_quits_and_records_why() {
        let mut flow = QuitFlow::new(false);
        flow.request();
        flow.inspected(2);
        assert_eq!(flow.close_finished(CloseOutcome::Failed("teardown: x".into())), Step::QuitApp);
        assert_eq!(flow.close_failure.as_deref(), Some("teardown: x"));
        let mut flow = QuitFlow::new(false);
        flow.request();
        flow.inspected(2);
        assert_eq!(flow.close_finished(CloseOutcome::NotStarted("no thread".into())), Step::Restore);
        assert_eq!(flow.close_failure, None);
    }

    #[test]
    fn a_close_that_cannot_start_does_not_quit() {
        let mut flow = QuitFlow::new(false);
        flow.request();
        assert_eq!(flow.inspected(2), Step::CloseBackend);
        assert_eq!(flow.close_failed(), Step::Restore);
        assert_eq!(flow.backend_closed(), Step::Nothing, "no quit after a failed close");
        assert_eq!(flow.request(), Step::Inspect, "a later request starts over");
    }

    #[test]
    fn windows_confirms_running_and_scheduled_tasks() {
        let mut flow = QuitFlow::new(true);
        flow.request();
        assert_eq!(flow.inspected(2), Step::CloseBackend, "nothing running: no dialog");
        let mut flow = QuitFlow::new(true);
        flow.request();
        assert_eq!(flow.inspected(5), Step::Confirm { detail: DETAILS[5].unwrap() });
        assert_eq!(flow.confirmed(false), Step::Restore);
        assert_eq!(flow.phase, Phase::Idle);
        flow.request();
        // A failed inspection (row 1) warns as for active tasks.
        assert_eq!(flow.inspected(1), Step::Confirm { detail: "Running tasks will be interrupted." });
        assert_eq!(flow.confirmed(true), Step::CloseBackend);
        assert_eq!(flow.confirmed(true), Step::Nothing);
    }
}
