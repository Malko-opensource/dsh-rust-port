//! Desktop quit inspection reads live services owned by the current host.
use crate::wire::WireText;
use std::{
    future::Future,
    pin::Pin,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

#[path = "desktop_task_contract.rs"]
mod contract;
pub use contract::DEADLINE_MS;

#[derive(Clone, serde::Deserialize)]
pub struct AgentView {
    pub id: WireText,
    pub status: String,
    #[serde(default)]
    pub delegation_depth: u64,
    pub next_turn: u64,
    pub next_step: u64,
}

pub trait AgentRoster: Send + Sync {
    fn list(&self) -> Result<Vec<AgentView>, String>;
}
pub trait JobRoster: Send + Sync {
    fn list_statuses(&self, caller: Option<&WireText>) -> Result<Vec<String>, String>;
}
pub type ActivityResult<'a> =
    Pin<Box<dyn Future<Output = Result<Vec<String>, String>> + Send + 'a>>;
/// The owning host's workspace/session-activity waterfall. Its final handler returns an empty list.
pub trait SessionActivities: Send + Sync {
    fn kinds<'a>(&'a self, session: &'a WireText) -> ActivityResult<'a>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Inspection {
    pub active_tasks: bool,
    pub scheduled_tasks: bool,
}

#[derive(Default)]
pub struct DesktopTasks {
    stopped: AtomicBool,
    pub agents: Option<Arc<dyn AgentRoster>>,
    pub jobs: Option<Arc<dyn JobRoster>>,
    pub activity: Option<Arc<dyn SessionActivities>>,
    schedule_configured: bool,
}
impl DesktopTasks {
    pub fn new(
        agents: Option<Arc<dyn AgentRoster>>,
        jobs: Option<Arc<dyn JobRoster>>,
        schedule_configured: bool,
    ) -> Self {
        Self { agents, jobs, schedule_configured, ..Self::default() }
    }

    pub fn dispose(&self) {
        self.stopped.store(true, Ordering::Release);
    }
    pub fn active_for_update(&self) -> Result<bool, String> {
        use crate::update_admission::{TASKS_STOPPING, TASKS_UNAVAILABLE};
        if self.stopped.load(Ordering::Acquire) {
            return Err(TASKS_STOPPING.into());
        }
        let agents = self.agents.as_ref().ok_or(TASKS_UNAVAILABLE)?;
        let jobs = self.jobs.as_ref().ok_or(TASKS_UNAVAILABLE)?;
        has_active_tasks(&agents.list()?, jobs.as_ref())
    }

    pub async fn inspect(&self) -> Result<Inspection, String> {
        if self.stopped.load(Ordering::Acquire) {
            return Err("desktop quit: Host is stopping".into());
        }
        let unavailable = "desktop quit: task services are unavailable";
        let agents = self.agents.as_ref().ok_or(unavailable)?;
        let jobs = self.jobs.as_ref().ok_or(unavailable)?;
        let live = agents.list()?;
        let active_tasks = has_active_tasks(&live, jobs.as_ref())?;
        if self.schedule_configured && self.activity.is_none() && !live.is_empty() {
            return Err("desktop quit: scheduled task service is unavailable".into());
        }
        let mut scheduled_tasks = false;
        if let Some(activity) = &self.activity {
            for agent in &live {
                if activity
                    .kinds(&agent.id)
                    .await?
                    .iter()
                    .any(|kind| contract::scheduled_activity(kind))
                {
                    scheduled_tasks = true;
                    break;
                }
            }
        }
        Ok(Inspection {
            active_tasks,
            scheduled_tasks,
        })
    }
}

fn has_active_tasks(live: &[AgentView], jobs: &dyn JobRoster) -> Result<bool, String> {
    if live.iter().any(contract::active_agent) {
        return Ok(true);
    }
    // A job may be visible only from its owning agent, or from the unowned roster.
    for owner in std::iter::once(None).chain(live.iter().map(|agent| Some(&agent.id))) {
        if jobs.list_statuses(owner)?.iter().any(|status| contract::active_job(status)) {
            return Ok(true);
        }
    }
    Ok(false)
}
