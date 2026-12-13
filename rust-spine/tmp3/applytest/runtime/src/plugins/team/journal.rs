//! Serialized Team transactions over the exact live Lead Session log
//! (packages/team/agent-team/src/journal.ts).
//!
//! `transact` chains each Lead's operations in call order, as the
//! original's promise tail does: a [`Ticket`] is taken synchronously when
//! the operation is requested, and its operation starts after every
//! earlier ticket of the same Lead settled (or was dropped).
use super::error::{TeamError, TeamFailure};
use super::host::{append, flush};
use super::projection::TeamProjectionState;
use super::types::TaskSnapshot;
use crate::plugins::subagent::interim_host::AgentRc;
use serde_json::json;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::oneshot;

#[derive(Default)]
pub struct Journal {
    /// Lead Session id → the latest ticket's id and its completion.
    tails: Arc<Mutex<HashMap<String, (u64, oneshot::Receiver<()>)>>>,
    next: Mutex<u64>,
}

/// One queued operation's place in its Lead's order.
pub struct Ticket {
    root_id: String,
    id: u64,
    prior: Option<oneshot::Receiver<()>>,
    done: Option<oneshot::Sender<()>>,
    tails: Arc<Mutex<HashMap<String, (u64, oneshot::Receiver<()>)>>>,
}

impl Ticket {
    /// Wait for every earlier operation of this Lead to settle.
    pub async fn turn(&mut self) {
        if let Some(prior) = self.prior.take() {
            // A dropped sender (a settled or abandoned operation) also releases.
            let _ = prior.await;
        }
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        drop(self.done.take());
        let mut tails = self.tails.lock().unwrap();
        if tails.get(&self.root_id).is_some_and(|(id, _)| *id == self.id) {
            tails.remove(&self.root_id);
        }
    }
}

impl Journal {
    /// `transact(rootId, operation)`'s enqueue: taken when the operation is
    /// requested, before any of it runs.
    pub fn enqueue(&self, root_id: &str) -> Ticket {
        let id = {
            let mut next = self.next.lock().unwrap();
            *next += 1;
            *next
        };
        let (done, completion) = oneshot::channel();
        let prior = self.tails.lock().unwrap().insert(root_id.to_owned(), (id, completion)).map(|(_, prior)| prior);
        Ticket { root_id: root_id.to_owned(), id, prior, done: Some(done), tails: self.tails.clone() }
    }

    /// Number of Leads with a pending transaction tail (tests).
    pub fn pending_leads(&self) -> usize {
        self.tails.lock().unwrap().len()
    }
}

/// `state(root)`: the authoritative state of one exact live Lead; a failed
/// Team projection is `TEAM_STATE_CORRUPT`.
pub fn checked_state(state: TeamProjectionState) -> Result<TeamProjectionState, TeamError> {
    match &state.failure {
        Some(failure) => Err(TeamError::new(failure.clone(), "TEAM_STATE_CORRUPT")),
        None => Ok(state),
    }
}

/// `appendAndFlush(root, task)`: the revision is visible once appended; a
/// failed flush, or one no durability listener took part in, is
/// `TEAM_TASK_PERSISTENCE_UNCONFIRMED`.
pub async fn append_and_flush(
    root: &AgentRc,
    task: &TaskSnapshot,
    owner_last: bool,
) -> Result<(), TeamFailure> {
    append(root, "team/task", json!({ "version": 2, "teamId": root.id(), "task": task.to_json(owner_last) }))?;
    let cause = match flush(root).await {
        Ok(true) => return Ok(()),
        Ok(false) => "No session durability listener participated".to_owned(),
        Err(error) => error.message(),
    };
    Err(TeamError::new(
        format!(
            "task \"{}\" revision {} is visible, but persistence was not confirmed; read the task before retrying",
            task.id, task.revision
        ),
        "TEAM_TASK_PERSISTENCE_UNCONFIRMED",
    )
    .with_cause(cause)
    .into())
}
