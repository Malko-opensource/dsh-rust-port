# Core worker: session-controller HOST endpoints

Read core-common.md first; its rules apply. Your area is `session_host`. Your check crate is /Volumes/Backup/dsh-rust-port-checks/core-session-host/.

## Goal
Port the HOST half of packages/api/session-controller/src (everything except src/client), as far as the client needs it. The client half is being ported in parallel by the experimental UI worker into app/src/session-controller/. It calls these endpoints over the host stream.

## Contract
The wire contract is app/src/gateway/remotes/owners/dsh-api-session-controller.js: generated zod schemas, one per endpoint. Also read packages/api/session-controller/src/{index,list,control,history,history/*,state/*,assistant-stream,session-resource,remote-events,commands,continuation,catalog,agent}.ts.

## Missing today
The desktop (desktop/src, Tauri) and runtime/src/host_stream/mod.rs serve only $events, workspace/follow, tool results and account watch. These are missing:
- a. session/list({}): visible SessionSummary[] ordered by activity. The nearest existing piece is Tauri list_workspace_sessions(workspaceId), which is per workspace and has a different shape.
- b. session/control(): a stream. It sends one complete baseline `{type:'baseline', value:{projections:{[sessionId]:{asOfSeq, values}}, …}}`, then replacement frames.
- c. session/follow({sessionId, cursor?}): a stream. It sends the opening snapshot (page, projections and the assistantStream baseline), then gap-free durable event frames and cursorless assistant-stream frames. The nearest existing piece is the lease API: open_session_history, session_history_page, session_output_next, session_history_tail, session_turn_outline, close_session_history.
- d. session/page({sessionId, beforeSeq?, throughSeq?, window}): one cold-safe, message-aligned page with an inclusive cursor. The same logic already sits behind session_history_page (runtime/src/session_history.rs).
- e. session/projections(request): a sequenced baseline, or cached hints when migration is deferred, or null.
- f. session/search, session/rename and session/attachment. Attachment is close to Tauri read_session_image.
- g. The events api-session/added(summary), removed(sessionId), status(sessionId, running), activity(sessionId, updatedAt) and error(sessionId, message). They are listed in runtime/src/host_stream/contract.rs EMIT_EVENTS, but nothing emits them yet.
- h. commands/execute(agentId, line, attachments), subagents/prompt(request) and subagents/interruptByUser(childSessionId), from the dsh-commands and dsh-subagent owners.

## Existing pieces to reuse (grep first)
- runtime/src/session_history.rs and session_history/*
- session_files.rs, workspaces.rs, session_fork.rs, session_inbox.rs, sqlite_sessions/*
- live_agents/* (session_output.rs, owner_prompt.rs), assistant_attempt.rs
- host_stream/*, desktop/src/native_session.rs and main.rs

tools/adapter-map.json shows which original files already map to these, and with what partial scope. Grep it for "session-controller".

## Constraints
- The desktop crate (desktop/src) is shared. You MAY add Tauri commands or host-stream routes there, but:
  - prepare IPC contract and capability changes (tools/desktop-ipc-contract.mjs output, tauri.conf.json, build.rs) as patches under /Volumes/Backup/dsh-rust-port-checks/core-session-host/patches/ for the integrator;
  - don't edit tools/ or the generated contract files yourself.
- Coordinate with the spine worker through the integrator. The spine is adding a session read API on AgentRef (snapshotEvents, eventAt, turnBoundaryOf, status, agent/error, agent/disposed, inbox events) and sessionProjections with an append observer. Use those for live sessions once they exist. For cold sessions, use the existing sqlite and session_history readers.

## Plan first
Before writing much code, send the integrator a short plan:
- the original files to port, with their sizes;
- which existing Rust module each endpoint builds on;
- the order of work (suggested: a, d, c, g first, since the client needs them before it can switch over; then b, e, f, h);
- what you need from the spine.

## Verification
- Port the original's host specs for session-controller (packages/api/session-controller/tests/*, excluding the client specs). Use the original's recorded values.
- End to end, where the SDK recordings exercise these endpoints.
