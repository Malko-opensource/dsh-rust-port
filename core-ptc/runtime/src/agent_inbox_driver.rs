//! Turn and step ownership over the durable inbox.
use crate::{
    assistant_attempt::AttemptFailure,
    deepseek_messages::ProviderFailure,
    session_inbox::{InboxMessage, InboxTarget},
    sqlite_sessions::{BufferedSessionEvents, SessionEventInput},
};
use serde::Serialize;
use std::future::{pending, Future};
use tokio::sync::watch;

pub struct ClaimedStep {
    pub turn: u64,
    pub step: u64,
    pub messages: Vec<InboxMessage>,
}

pub enum StepAdmission {
    Enter {
        messages: Vec<InboxMessage>,
        system_prompt: Option<crate::system_prompt::Presentation>,
    },
    Blocked,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum StepProgress {
    Completed,
    MaxTokens,
    Continue,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
enum TurnReason {
    Completed,
    Blocked,
    MaxTokens,
    Aborted { reason: CancelCause },
    Error { error: serde_json::Value },
}

/// Why admitted work was canceled (`AgentCancelCause`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum CancelCause {
    User,
    Parent,
    Hook { reason: String },
    Disposed,
}

/// The cause recorded by whoever fires the caller signal; `user` when unset.
pub(crate) type CancelReason = std::sync::Arc<std::sync::Mutex<Option<CancelCause>>>;

struct StopSignals {
    shutdown: watch::Receiver<bool>,
    caller: Option<watch::Receiver<bool>>,
    reason: Option<CancelReason>,
}

impl StopSignals {
    /// The activity's abort reason: the first recorded cause wins (an
    /// earlier parent or hook cause survives a later disposal).
    fn cause(&self) -> Option<CancelCause> {
        let recorded = || {
            self.reason
                .as_ref()
                .and_then(|reason| reason.lock().unwrap().clone())
        };
        if self.caller.as_ref().is_some_and(|signal| *signal.borrow()) {
            Some(recorded().unwrap_or(CancelCause::User))
        } else if *self.shutdown.borrow() {
            Some(recorded().unwrap_or(CancelCause::Disposed))
        } else {
            None
        }
    }

    async fn wait(&mut self) {
        async fn signal(signal: Option<&mut watch::Receiver<bool>>) {
            if let Some(signal) = signal {
                if signal.wait_for(|value| *value).await.is_ok() {
                    return;
                }
            }
            pending::<()>().await;
        }
        tokio::select! {
            _ = signal(Some(&mut self.shutdown)) => {},
            _ = signal(self.caller.as_mut()) => {},
        }
    }

    fn check(&self) -> Result<(), AttemptFailure> {
        if self.cause().is_some() {
            Err(aborted())
        } else {
            Ok(())
        }
    }
}

fn aborted() -> AttemptFailure {
    AttemptFailure::Provider(ProviderFailure::new("ABORTED", "Agent turn canceled"))
}

fn error_reason(error: &AttemptFailure, cancellation: Option<CancelCause>) -> TurnReason {
    if let Some(reason) = cancellation {
        return TurnReason::Aborted { reason };
    }
    let error = match error {
        AttemptFailure::Provider(failure) => serde_json::json!(failure),
        _ => serde_json::json!({"code":"UNKNOWN","message":error.to_string()}),
    };
    TurnReason::Error { error }
}

fn close_turn(
    session: &BufferedSessionEvents,
    turn: u64,
    reason: TurnReason,
) -> Result<(), AttemptFailure> {
    #[derive(Serialize)]
    struct Payload {
        turn: u64,
        reason: TurnReason,
    }
    let input = SessionEventInput::from_payload("turn/end".into(), &Payload { turn, reason })
        .map_err(AttemptFailure::Settlement)?;
    session
        .close_turn(turn, input)
        .map_err(AttemptFailure::Settlement)?;
    Ok(())
}

pub(crate) async fn drive<Prepare, Preparation, Run, Execution>(
    session: &BufferedSessionEvents,
    shutdown: watch::Receiver<bool>,
    caller: Option<watch::Receiver<bool>>,
    prepare: Prepare,
    run: Run,
) -> Result<(), AttemptFailure>
where
    Prepare: FnMut(ClaimedStep) -> Preparation,
    Preparation: Future<Output = Result<StepAdmission, AttemptFailure>>,
    Run: FnMut(u64, u64) -> Execution,
    Execution: Future<Output = Result<StepProgress, AttemptFailure>>,
{
    drive_with_stopping(session, shutdown, caller, None, prepare, run, |_| {
        std::future::ready(Ok(()))
    })
    .await
}

/// [`drive`] with an `agent/turn-stopping` hook (packages/core/agent-loop
/// agent.ts `turn`): when a step ends the turn and `next-step` is empty,
/// `stopping(turn)` runs after `step/end`; cancellation is checked, and the
/// inbox is read again, so a hook that queued a continuation gets its step in
/// the same turn. Rejected and empty proposals end the turn without it. A
/// hook failure ends the turn with an error reason.
pub(crate) async fn drive_with_stopping<Prepare, Preparation, Run, Execution, Stopping, Stopped>(
    session: &BufferedSessionEvents,
    shutdown: watch::Receiver<bool>,
    caller: Option<watch::Receiver<bool>>,
    reason: Option<CancelReason>,
    mut prepare: Prepare,
    mut run: Run,
    mut stopping: Stopping,
) -> Result<(), AttemptFailure>
where
    Prepare: FnMut(ClaimedStep) -> Preparation,
    Preparation: Future<Output = Result<StepAdmission, AttemptFailure>>,
    Run: FnMut(u64, u64) -> Execution,
    Execution: Future<Output = Result<StepProgress, AttemptFailure>>,
    Stopping: FnMut(u64) -> Stopped,
    Stopped: Future<Output = Result<(), AttemptFailure>>,
{
    let mut stop = StopSignals {
        shutdown,
        caller,
        reason,
    };
    stop.check()?;
    session
        .recover_interrupted_turn()
        .map_err(AttemptFailure::Settlement)?;
    if !session
        .inbox()
        .map_err(AttemptFailure::Settlement)?
        .has_pending()
    {
        return Ok(());
    }
    loop {
        stop.check()?;
        let turn = session.open_turn().map_err(AttemptFailure::Settlement)?;
        let continue_driver = match drive_turn(
            session,
            &mut stop,
            turn,
            &mut prepare,
            &mut run,
            &mut stopping,
        )
        .await
        {
            Ok((reason, continue_driver)) => {
                close_turn(session, turn, reason)?;
                continue_driver
            }
            Err(error) => {
                let mut settlement = session.return_inbox_claims(false);
                if settlement.is_ok() {
                    settlement = close_turn(session, turn, error_reason(&error, stop.cause()))
                        .map_err(|error| error.to_string());
                }
                if let Err(settlement) = settlement {
                    return Err(match error {
                        AttemptFailure::Provider(provider) => {
                            AttemptFailure::ProviderAndSettlement {
                                provider,
                                settlement,
                            }
                        }
                        error => AttemptFailure::Settlement(format!("{error}\n{settlement}")),
                    });
                }
                session
                    .flush(None)
                    .await
                    .map_err(AttemptFailure::Settlement)?;
                return Err(error);
            }
        };
        session
            .flush(None)
            .await
            .map_err(AttemptFailure::Settlement)?;
        if !continue_driver
            || !session
                .inbox()
                .map_err(AttemptFailure::Settlement)?
                .has_pending()
        {
            return Ok(());
        }
    }
}

async fn drive_turn<Prepare, Preparation, Run, Execution, Stopping, Stopped>(
    session: &BufferedSessionEvents,
    stop: &mut StopSignals,
    turn: u64,
    prepare: &mut Prepare,
    run: &mut Run,
    stopping: &mut Stopping,
) -> Result<(TurnReason, bool), AttemptFailure>
where
    Prepare: FnMut(ClaimedStep) -> Preparation,
    Preparation: Future<Output = Result<StepAdmission, AttemptFailure>>,
    Run: FnMut(u64, u64) -> Execution,
    Execution: Future<Output = Result<StepProgress, AttemptFailure>>,
    Stopping: FnMut(u64) -> Stopped,
    Stopped: Future<Output = Result<(), AttemptFailure>>,
{
    let mut step = 1;
    let mut previous = StepProgress::Continue;
    loop {
        stop.check()?;
        let target = if step == 1 {
            InboxTarget::NextTurn
        } else {
            InboxTarget::NextStep
        };
        let messages = session
            .claim_inbox(target)
            .map_err(AttemptFailure::Settlement)?;
        // The dispatched pre-step callback is awaited to its end (it
        // observes the signal itself), then cancellation is checked.
        let decision = prepare(ClaimedStep {
            turn,
            step,
            messages,
        })
        .await;
        stop.check()?;
        let decision = decision?;
        let StepAdmission::Enter {
            messages,
            system_prompt,
        } = decision
        else {
            return Ok((TurnReason::Blocked, false));
        };
        if messages.is_empty() && (step == 1 || previous != StepProgress::Continue) {
            return Ok((finish(previous), step != 1));
        }
        stop.check()?;
        session
            .open_step(turn, step, system_prompt, messages)
            .map_err(AttemptFailure::Settlement)?;

        // An admitted step owns its final response and tool settlement. Its
        // callback observes cancellation and finishes before we close it.
        let progress = match (run(turn, step).await, session.close_step(turn, step)) {
            (Ok(progress), Ok(false)) => progress,
            (Ok(_), Ok(true)) => {
                return Err(AttemptFailure::Settlement(
                    "Step ended with unanswered tool calls".into(),
                ))
            }
            (Err(error), Ok(_)) => return Err(error),
            (Ok(_), Err(error)) => return Err(AttemptFailure::Settlement(error)),
            (Err(AttemptFailure::Provider(provider)), Err(settlement)) => {
                return Err(AttemptFailure::ProviderAndSettlement {
                    provider,
                    settlement,
                });
            }
            (Err(error), Err(settlement)) => {
                return Err(AttemptFailure::Settlement(format!("{error}\n{settlement}")))
            }
        };
        if previous != StepProgress::MaxTokens {
            previous = progress;
        }
        stop.check()?;
        let next_step_empty = |session: &BufferedSessionEvents| {
            session
                .inbox()
                .map(|inbox| inbox.queue(InboxTarget::NextStep).is_empty())
                .map_err(AttemptFailure::Settlement)
        };
        if previous != StepProgress::Continue && next_step_empty(session)? {
            // The hook receives the turn's signal and settles before the
            // cancellation check, as `dispatch.serial` does.
            stopping(turn).await?;
            stop.check()?;
            if next_step_empty(session)? {
                return Ok((finish(previous), true));
            }
        }
        step += 1;
    }
}

fn finish(progress: StepProgress) -> TurnReason {
    if progress == StepProgress::MaxTokens {
        TurnReason::MaxTokens
    } else {
        TurnReason::Completed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        session_files::{Encoding, Header, SessionStore, CURRENT},
        sqlite_sessions::LiveSqliteSessions,
        wire::WireText,
        workspaces::path_units,
    };
    use serde_json::Value;
    use std::sync::Arc;

    #[tokio::test]
    #[cfg_attr(not(windows), ignore = "Inbox durability is verified on Windows")]
    async fn recovers_the_unopened_claim_and_admits_it_once() {
        let root = tempfile::tempdir().unwrap();
        let store = Arc::new(SessionStore {
            root: root.path().join("sessions"),
            encoding: Encoding::Plain,
            cache: None,
        });
        let sessions = LiveSqliteSessions::new(store);
        let header = Header {
            version: CURRENT,
            stored_version: CURRENT,
            id: WireText::from("queue"),
            created_at: 1,
            cwd: Some(WireText(path_units(root.path()).unwrap())),
            parent: None,
            seeded: false,
            origin: None,
            delegation_depth: 0,
            agent_preset: None,
        };
        let session = sessions.create(&header, None).unwrap().unwrap();
        let message = InboxMessage::schedule_reminder(&WireText::from("Recover once")).unwrap();
        session
            .append_inbox(InboxTarget::NextStep, message.clone())
            .unwrap();
        assert_eq!(session.open_turn().unwrap(), 1);
        let claims = session.claim_inbox(InboxTarget::NextTurn).unwrap();
        assert_eq!(claims[0].id(), message.id());
        let (_stop, signal) = watch::channel(false);
        drive(
            &session,
            signal,
            None,
            |step| async move {
                assert_eq!((step.turn, step.step), (2, 1));
                Ok(StepAdmission::Enter {
                    messages: step.messages,
                    system_prompt: None,
                })
            },
            |turn, step| async move {
                assert_eq!((turn, step), (2, 1));
                Ok(StepProgress::Completed)
            },
        )
        .await
        .unwrap();
        let events = session.logical_events().unwrap();
        let events: Vec<Value> = events
            .iter()
            .map(|row| serde_json::from_str(row).unwrap())
            .collect();
        let turns: Vec<_> = events
            .iter()
            .filter(|event| event["type"] == "turn/end")
            .collect();
        assert_eq!(turns[0]["data"]["reason"]["kind"], "interrupted");
        assert_eq!(turns[1]["data"]["reason"]["kind"], "completed");
        assert_eq!(
            events
                .iter()
                .filter(|event| event["type"] == "user/message")
                .count(),
            1
        );
        assert!(!session.inbox().unwrap().has_pending());
        sessions.dispose(&session).await.unwrap();
    }
}
