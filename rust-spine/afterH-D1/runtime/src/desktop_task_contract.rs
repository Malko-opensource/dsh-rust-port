// Generated from the pinned desktop host task predicates.
use super::AgentView;
pub const DEADLINE_MS: u64 = 2000;
pub fn active_agent(agent: &AgentView) -> bool { ((agent.status.as_str() == "running") || (agent.next_turn > 0u64)) || (agent.next_step > 0u64) }
pub fn active_job(status: &str) -> bool { (status == "running") || (status == "stopping") }
pub fn scheduled_activity(kind: &str) -> bool { kind == "schedule" }
