import sys
p = sys.argv[1]
s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, old[:90]
    s = s.replace(old, new)
rep('''//!   inbox; `cancel` is unavailable and reports an error.
//! - [`Publication`] — the pinned Session's `entry.appending` refusal of a
//!   nested append (core/session index.ts:659). Interim: marked on the
//!   publishing thread around agentflow appends' pumps and agentflow
//!   `session/event` listeners only.
''', '''//!   inbox; `cancel` maps the original reason to the host's `CancelCause`.
//! - [`publishing`] — the pinned Session's `entry.appending` refusal of a
//!   nested append (core/session index.ts:659). No longer interim: the
//!   host's `Agent::publishing_on_current_thread()` (spine ask 43).
''')
# append: host check, no pump marker
rep('''        let id = crate::plugin_host::registries::AgentHandle::id(&*self.0);
        if Publication::active(&id) {
            return Err(REENTRANT_APPEND.into());
        }
''', '''        if self.0.publishing_on_current_thread() {
            return Err(REENTRANT_APPEND.into());
        }
''')
rep('''        let _publishing = Publication::enter(&id);
        self.0.pump();''', '''        self.0.pump();''')
start = s.index("thread_local! {\n    static PUBLISHING")
end = s.index("/// `ctx.on('session/event', listener)` for agentflow listeners")
s = s[:start] + '''/// Whether this thread is publishing `agent`'s `session/event`: a goal
/// mutation or append here would reenter it (session index.ts:659).
pub fn publishing(agent: &AgentRef) -> bool {
    live_agent(agent).is_ok_and(|live| live.publishing_on_current_thread())
}

''' + s[end:]
rep('''/// `ctx.on('session/event', listener)` for agentflow listeners: the call
/// runs inside a [`Publication`] of the event's Session.''', '''/// `ctx.on('session/event', listener)` for agentflow listeners.''')
rep('''        move |agent: &AgentRef, event: &Value| {
            let _publishing = Publication::enter(&agent.id());
            listener(agent, event)
        },''', '''        move |agent: &AgentRef, event: &Value| listener(agent, event),''')
rep('''    /// `agent.cancel(reason, options)`: not exposed by the Rust agent yet.
    pub fn cancel(_agent: &AgentRef, _reason: &str, _keep_inbox: bool) -> Result<(), String> {
        Err("agent.cancel() is not available in this runtime yet".into())
    }''', '''    /// `agent.cancel(reason, { keepInbox })`.
    pub fn cancel(agent: &AgentRef, cause: CancelCause, keep_inbox: bool) -> Result<(), String> {
        live_agent(agent)?.cancel(cause, keep_inbox)
    }
    /// `agent.whenIdle()`.
    pub fn when_idle(agent: &AgentRef) -> Result<BoxFuture<'static, ()>, String> {
        let live = live_agent(agent)?;
        Ok(Box::pin(async move { live.when_idle().await }))
    }''')
rep('''use crate::plugin_host::registries::tools::Tools;''', '''pub use crate::agent_inbox_driver::CancelCause;
use crate::plugin_host::registries::tools::Tools;''')
open(p, 'w').write(s)
print("ok")
