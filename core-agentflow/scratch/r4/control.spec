<<<<
    /// `agent.steer(message)`: next-step input that wakes an idle agent.
    pub fn steer(agent: &AgentRef, message: &Value) -> Result<(), String> {
        let live = live_agent(agent)?;
        live.session()
            .append_inbox(InboxTarget::NextStep, inbox_message(message)?)?;
        live.pump();
        live.wake();
        Ok(())
    }
====
    /// `agent.steer(message)`: the host's steer, with its re-entry guard and
    /// its post-abort rule (agent.ts:168).
    pub fn steer(agent: &AgentRef, message: &Value) -> Result<(), String> {
        live_agent(agent)?.steer(message.clone())
    }
>>>>
<<<<
    pub fn inbox_remove(agent: &AgentRef, id: &str) -> Result<bool, String> {
        live_agent(agent)?.session().replace_inbox(&id.into(), None)
    }
====
    pub fn inbox_remove(agent: &AgentRef, id: &str) -> Result<bool, String> {
        let live = live_agent(agent)?;
        refuse_reentry(&live)?;
        live.session().replace_inbox(&id.into(), None)
    }
>>>>
<<<<
    pub fn inbox_prepend_next_step(agent: &AgentRef, message: &Value) -> Result<(), String> {
        let live = live_agent(agent)?;
        live.session()
====
    pub fn inbox_prepend_next_step(agent: &AgentRef, message: &Value) -> Result<(), String> {
        let live = live_agent(agent)?;
        refuse_reentry(&live)?;
        live.session()
>>>>
<<<<
/// The agent methods the packages call.
pub struct AgentControl;
====
/// The host's same-thread publication guard for the inbox writes the host
/// API does not expose yet (remove, prepend): an append while this thread
/// publishes the session's events is refused (session index.ts:659).
fn refuse_reentry(live: &Agent) -> Result<(), String> {
    if live.publishing_on_current_thread() {
        Err(REENTRANT_APPEND.into())
    } else {
        Ok(())
    }
}

/// The agent methods the packages call.
pub struct AgentControl;
>>>>
