# Core worker: subagents (packages/subagent/*)

Read core-common.md first; its rules apply. Your area is `subagent`. Your check crate is /Volumes/Backup/dsh-rust-port-checks/core-subagent/. Your files go under runtime/src/plugins/subagent/.

## Why
No Rust port of the subagent family exists yet. The session-host worker reported that subagents/prompt and subagents/interruptByUser are blocked on it.

## Scope (original at /Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/subagent, pinned 841f76d)
Phase 1, in this order:
- subagent/subagent (~5.5k lines, 36 spec files): the core service.
- subagent/subagent-fork-in-process and subagent/subagent-spawn-in-process (small).
- subagent/tool-subagent (~0.9k lines, 9 specs) and subagent/tool-subagent-control (~0.4k lines, 5 specs).
- subagent/subagent-dsh-sdk (~0.6k lines, 4 specs).

Phase 2, only after phase 1 is reviewed: subagent-acp, subagent-claude-code and subagent-codex. These are external-agent adapters that spawn processes; reuse the shell worker's process code where possible.

Out of scope: the client UI packages (ui-subagent, ui-settings-subagent) and experimental/subagent-oar.

## How
1. Read the packages and their specs first. Grep runtime/src for existing pieces: session_fork.rs, remote_details.rs, host_faces.rs, plugin_config_catalog.rs and session_files.rs mention subagents.
2. Read plugin_host/ (Context, Fiber, events) and plugins/agent_loop.rs. The spine's API:
   - Agents::list() returns live agents in registration order.
   - agent/created is `Fn(AgentRef)`. The start source (Startup/Resume/Clear/Compact) comes from `AgentHandle::start_source()`.
   - The "workingDirectory" service trait is WorkingDirectoryRead (get/ensure/set).
   - The spine may still be landing some of these. Ask the integrator rather than guess.
3. Send the integrator a short plan before writing code: package → files, which host APIs you need that don't exist yet (exact signatures), and which specs you will replay.
4. Port each package's spec cases as Rust tests, using Node-recorded expected values where outcomes are data. Mutation-check the key tests.
5. Report the registration lines, the adapter-map entries, the SDK specs expected to move (packages/sdk/server/tests/*subagent*), known differences and anything blocked.
