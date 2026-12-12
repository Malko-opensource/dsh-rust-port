# Spine step (a): landed in the shared tree, 2026-12-12 (Codex spine2 pending)
- Agents::list() -> Vec<AgentRef>; Agents::dispose(id); Agents::dispose_agent(&Arc<Agent>), identity-safe (17)
- Agent::seq() (18); Agent::cancel(CancelCause, keep_inbox) (35); Agent::publishing_on_current_thread() (43; only same-thread appends refused)
- agent_inbox_driver::CancelCause {User, Parent, Hook{reason}, Disposed}; reaches turn/end
- AgentHandle::start_source(), inherited_event_count(); SessionProjections init gets the real inherited count (32)
- Fiber::stop / stop_and_settle; Context::effect_async. Agent dispose awaits the scope's cleanups before closing the writer (3)
- Receiver-scoped dispatch through an agent child fiber (receiver = id); agent.context() is that scope (1)
- agents.rs: AgentRequestError waterfall + RequestErrorAction::Retry; a failed attempt records assistant/attempt (9/12); events::waterfall helper
- system_prompt Text::Fallible
- DeepseekApiExtensions::{register, prepare -> PreparedExtensions{fields, accept()}, register_header, headers}
- registries::working_directory::{WorkingDirectoryRead, working_directory(ctx)}
- plugin_host::remote_error::RemoteError {code: String, message, details: Value} (G)
- Fixed: 15, 16, 27, 28, 31 (resume re-queues interrupted claims through a committed agent/inbox/spliced), 5, 6, 7
Placement of the rest: 26 → (b), next; 34 → (e); 36 → (h); 30 → (d); 33 → (c).

## Test hosts must mount agent-loop
Agents::create/resume refuse without an installed agent-loop row. That matches the original: core/agent/src/index.ts:220 throws `no agent factory registered (load an agent-loop plugin)`, and the Rust error now uses the same text (spine2 rework). Test hosts that create agents mount `@deepseek-ai/dsh-session-persistence-jsonl`, `@deepseek-ai/dsh-llm`, `@deepseek-ai/dsh-agent` and `@deepseek-ai/dsh-agent-loop`.
