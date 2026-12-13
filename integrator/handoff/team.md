# Handoff: team worker (packages/team/agent-team, packages/team/tool-agent-team)

## 2026-12-13 (new Mac) — first port of both Team packages

Check crate: `~/factory/dsh-rust-port-checks/core-team/runtime` (real-file copy of the shared runtime/, target → `~/dsh-build/core-team`).
Sibling files the build needs: `core-team/tools/` holds real copies of `raster-native.mjs` (a symlinked script resolves `root` to the shared tree and silently generates nothing) and the three `*-cases.json` test fixtures; `node_modules` and `package-lock.json` are symlinks to the shared tree. Build with `PATH=$HOME/.cargo/bin:/opt/homebrew/bin:$PATH` (the build script runs `node`).

### Files (all new, under runtime/src/plugins/team/)
| original | port |
|---|---|
| agent-team/src/index.ts (TeamService, Config, Remote setEnabled) | service.rs |
| agent-team/src/task-board.ts | task_board.rs |
| agent-team/src/journal.ts | journal.rs (per-Lead FIFO tickets taken at call time) |
| agent-team/src/projection.ts | projection.rs (zod schemas checked by hand) |
| agent-team/src/task-graph.ts | task_graph.rs |
| agent-team/src/task-view.ts | task_view.rs |
| agent-team/src/validation.ts | validation.rs |
| agent-team/src/types.ts, client.ts | types.rs |
| agent-team/src/error.ts | error.rs |
| (host seam: subagents.rootOf/namesOf/listDescendants/resolveName, session append/flush) | host.rs |
| tool-agent-team/src/index.ts | tool.rs |
| plugin entry | mod.rs |
Tests: testkit.rs (fake tree/agents), tests.rs (projection + service, 30), tests_tool.rs (tools, 9), tests_host.rs (real host mount, 2).
Expected data: `core-team/expected/record.mjs` → `pure.json` (copied to `plugins/team/fixtures/pure.json`, read with include_str!) (run with the original's tsx: `$ORIG/node_modules/.bin/tsx --tsconfig $ORIG/tsconfig.json record.mjs > pure.json`): 46 projection folds with every step's client view and final state, writeScope/requiredText/task-graph cases, the four tool declarations (parameters, output schemas, concurrency class), the team:policy text/retirement/order, and argument-validation messages.

Edits outside the module (check crate only; integrator applies):
- `plugins/mod.rs`: `pub mod team;` after `pub mod subagent;`, and in `native()` right after the subagent arm:
  `if let Some(plugin) = team::plugin(name) { return Some(plugin); }`
  (nothing is replaced: neither package was served by interim/ or captured.rs; the base bundle rows `agent-team` / `tool-agent-team` currently find no plugin).
- `plugins/subagent/tool_control.rs` identity_provider: reads `agentTeams.isEnabled(agent)` (via `team::service::team_enabled`) instead of the fixed `false`, so a teammate in Team mode is not told to report its result by send_message (tool-subagent-control index.ts:102). UNAUTHORIZED → false (namesOf reports the root-unavailable text), other failures propagate. Diff vs shared: 11 lines.

### Tests
`cargo-q.sh test --offline --lib plugins::team` → 45 passed.
`plugins::` run: all 71 subagent tests ok with the tool_control edit; unrelated failures seen in agentflow::tests::host, context::instructions baseline and permissions::user_questions concurrent (run in parallel with another worker's test binary; not touched by this work, not investigated).
Mutation: `core-team/mutate.sh A|B|C` (18 mutants; outputs mutate-ABC.out, mutate-B2.out) plus one for the review fix (mutate-D.log): 19/19 caught after one test was strengthened (deep_descendants: the diagnostic row now carries mode continuable so the kind filter is what rejects it). Every file restored and cmp-checked.

### Shared tree
`runtime/src/plugins/team/` (with fixtures/pure.json) is copied into the shared tree but inert until the mod line lands. The two outside edits are patches in core-team/: `team-mod.patch` (plugins/mod.rs) and `team-tool-control.patch` (subagent/tool_control.rs); not applied to shared.

### GPT review (reviews/team.out): "do not integrate"
- BLOCKER: the `agentTeam` view is not delivered to clients (host registry has no wire views) — known difference 8, a host gap shared by every ported projection (subagentCatalog, userQuestions…). Not fixable inside plugins/team without widening plugin_host; needs the spine ask below or an integrator decision to land with the gap recorded.
- SHOULD-FIX: sync_all pruned stale agents without disposing their tool registrations — fixed (disposed now; test + mutant added).
- SHOULD-FIX: no retirement text for team:policy — known difference 5, host ask 10.
The review found the board's error order, call-time queue, record shape/key order, mode append/flush, unconfirmed-persistence path, projection validation and the append/flush route matching.

### Known differences
1. No `sessions` service in the Rust host: the service injects agents, sessionPersistence, sessionProjections, subagents; Session append/flush go through the agent's own `AgentHandle` (falls back to the subagent HostAgent view in tests). The original's Team-without-storage rule holds (sessionPersistence required).
2. Cancellation rejects with the subagent `Failure::Aborted` ("This operation was aborted"), not the signal's reason value.
3. Config errors from the Schemastery part use the subagent port's message style; the constructor's messages (removed keys, `maxTasks must be a positive safe integer`) are exact.
4. `defaultEnabled` initialization runs without the creation signal (the host's agent/created listener gets none).
5. `team:policy` has no retirement text applied (host system prompt lacks section retirement, spine ask 10): after Team turns off or the plugin unloads the section is simply empty/absent.
6. AgentToolRegistry → the four tools are registered into each enabled Agent's own scope (ask 54). An Agent-less direct batch cannot exist in the Rust pipeline, so `ToolContextUnavailableError` is unreachable. The name-collision check runs once at apply against the global view (a global tool registered later is shadowed for Team agents instead of failing composition). Step-captured declarations are not modelled; a call after Team turns off answers UNKNOWN_TOOL as in the original.
7. `isConcurrencySafe` (list/get) is recorded by `tool::is_concurrency_safe` only; the host ToolDefinition has no such flag. Output values are not schema-validated by the host (built to match).
8. The `agentTeam` client view exists (`projection::team_projection_view`, exact JSON) but the host registry delivers no wire views/change feeds/checkpoints, so the UI's shared-task board stays empty until that lands; checkpoint-restore specs (versions 4–7) are not portable.
9. Remote `agentTeams/setEnabled` is implemented on the service's ServiceBridge (`call("setEnabled", [agentId, enabled])`, plus isEnabled/listTasks/getTask/createTask/updateTask for JS plugins); the desktop gateway must route the Remote to it. Remote cancellation is ignored.
10. In today's host, assignment to a descendant needs `subagents.listDescendants`, which fails (SUBAGENT_CONTROL_SESSION_STORE_UNAVAILABLE, no `sessions` in SpineHost); claims, root reassignment and everything else work. Children cannot be created by SpineHost yet either (subagent area).
11. `expected_revision` in the stale message is formatted with agentflow::js_number (exact for ordinary integers).

### Host asks (not widened here)
- Projection wire views + change feed for `agentTeam` (registry has `state_of` only).
- Gateway dispatch of the Remote `agentTeams/setEnabled` (wire agentId) to `ctx.bridge("agentTeams").call`.
- Section retirement (ask 10) for `team:policy`.
- Optional: ToolDefinition concurrency class and output-schema validation.
- Subagent area: `SpineAgent::flush` returns "unavailable" although `AgentHandle::flush` works (team bypasses it); `listDescendants` needs a sessions source.

### SDK specs
None expected to change: Team is off by default, so no Team tools, guidance or events appear for SDK roots.

### Adapter-map rows (track runtime)
- packages/team/agent-team/src/index.ts → runtime/src/plugins/team/service.rs, host.rs (full, except known differences 1–4, 8–10)
- packages/team/agent-team/src/task-board.ts → runtime/src/plugins/team/task_board.rs (full)
- packages/team/agent-team/src/journal.ts → runtime/src/plugins/team/journal.rs (full)
- packages/team/agent-team/src/projection.ts → runtime/src/plugins/team/projection.rs (full fold and view; no checkpoints/wire delivery)
- packages/team/agent-team/src/task-graph.ts → runtime/src/plugins/team/task_graph.rs (full)
- packages/team/agent-team/src/task-view.ts → runtime/src/plugins/team/task_view.rs (full)
- packages/team/agent-team/src/validation.ts → runtime/src/plugins/team/validation.rs (full)
- packages/team/agent-team/src/types.ts, client.ts, error.ts → runtime/src/plugins/team/types.rs, error.rs (full)
- packages/team/tool-agent-team/src/index.ts → runtime/src/plugins/team/tool.rs (full, except known differences 5–7)
