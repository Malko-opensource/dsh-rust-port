# Spine asks collected on the new Mac (2026-12-13)

Collected by the integrator from the worker reports of 2026-12-13 (handoff/*.md, integ-batch-1.md, integration-todo.md bottom). Earlier asks: briefs/spine-asks.md. Each line names who asked and who consumes it.

## Round A (spine worker, in this order)
1. **Ask 45 WireNumber**: shared wire serializes integral finite f64 as `9.0`; JS gives `9` (keep -0 → 0). Fixes the known failures in deepseek_messages::sse and assistant_attempt tests; changes outputs across areas, so run the full lib suite and the replay.
2. **Projection wire views + change feed** for `sessionProjections` (snapshot, onChanged, `wire.view`, summary exclusion) and delivery to clients through the session host / host stream. Consumers: team (`agentTeam` view, UI shared-task board empty today), leaves2 session-stats (held from native()), subagent catalog.
3. **Ask 10 prompt-section retirement / replacement**: route without breaking ~30 struct literals = `SystemPrompt::section_with(.., SectionLifecycle)` + `Commands::register_with_input` (handoff/spine.md). Consumers: team:policy, deliverable-file-references, ptc/workflow `tool:<name>` sections.
4. **Inbox edit API** on spine Agents (queue edit / remove / steer for queued items) and once-only delivery / busy checks for reminders written through a writer. Consumer: desktop_sessions (queue edits are refused today with QUEUE_UPDATE_UNSUPPORTED).
5. **LLM asks from llm_deepseek (handoff/llm.md A1–A8)**: A6 the agent loop puts reasoningEffort/maxTokens into GenerateOptions.body (desktop model effort does not reach requests today); A2 list_models errors as LlmFailure with code; A4 `agent/error` carries the failure code; A1 async resolve_model with signal; A5 AgentHandle::request_context(); A3 provider directory; A8 shared `llm/models-updated` event; A7 attachments bridge for request images. Plus an error channel for `llm/stream` middleware (leaves2 checkpoint-policy).

## Round B (after A)
6. hmr / LiveLoader: a reload after appReady logs "service already provided" (spill, subprocess, sessionPersistence, mcp) and "agent activation failed" in the desktop root mount test — restart order. hmr unload hangs if appReady never fired (desktop-spine2 SF).
7. `presentCall` slot on ToolDefinition; `sessionController` provider (`resolveAgent`) — tool-session-control.
8. Connection fetch registry (`connection.fetch.register`) — plugin-manager detail-file route; clientModules host — client_hmr.
9. subprocess `control: 'pipe'` channels + streaming stdout/stderr (ptc launches its own child until then).
10. tool-registry-ptc host APIs: tools.setRoot, nested tool pipeline (exec.parent / rootCallId, policy and approval per sub-call), ToolDefinition.output.schema (+ concurrency flag), ToolStep.declares and step-dependent sections, tools/ptc-dispatch-log waterfall and tool/ptc-dispatch(-start) events.
11. Async `fs/*-intent` waterfalls; confirm session/disposed ↔ agent/disposed; jsdiff structuredPatch — workspace-changes.
12. Team: listDescendants sessions source; SpineAgent::flush; gateway routing of agentTeams/setEnabled.
13. Ask 57 Fiber parent accessor (action cards ancestor stop); asks 36, 48/49 (see spine-asks.md).

## Separate (sdk/js bridge, not plugin_host core)
- `agent/created` (and other listeners) bridged to JavaScript plugins in sdk_cli/js_host.rs — command-identity replay times out until then; a plugin registering an unbridged listener is refused today.
- sessionTitle provider seam with error codes (session area).
