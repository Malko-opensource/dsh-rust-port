**agentflow port: final report**

All 13 packages are ported under `/Volumes/Backup/dsh-rust-port/runtime/src/plugins/agentflow/`, about 7,300 lines. The shared crate does not compile this module yet because `plugins/mod.rs` has no `mod agentflow` line, so no other worker is affected. In the check crate (`/Volumes/Backup/dsh-rust-port-checks/core-agentflow`) everything compiles with no agentflow warnings, and all 26 agentflow tests pass. The integrator still needs to add registration and run the e2e replays.

### Ported (package → file, plugin name)
- goal/goal → `goal.rs`: `@deepseek-ai/dsh-goal`, provides `goals`
- goal/tool-goal → `tool_goal.rs`: `@deepseek-ai/dsh-tool-goal` (get_goal, create_goal, update_goal, section `tool:goal`)
- goal/command-goal → `command_goal.rs`: `@deepseek-ai/dsh-command-goal` (`/goal`)
- goal/goal-round-driver → `goal_round_driver.rs`: `@deepseek-ai/dsh-goal-round-driver`
- plan/plan-mode → `plan_mode.rs`: `@deepseek-ai/dsh-plan-mode`
  - Provides `planMode`, `/plan`, and sections plan:policy and plan:status.
  - `exit_plan_mode` is not registered, as you asked.
- todo/tool-todo → `todo.rs`: `@deepseek-ai/dsh-tool-todo` (todo_write plus the reminder)
- compaction/compaction → `compaction.rs`: the error/result types, checkpoint source, tool-pairing balance and the `compaction/summary-error` waterfall
- compaction/compaction-basic → `compaction_basic.rs`: `@deepseek-ai/dsh-compaction-basic`
  - Provides `compaction`.
  - Covers config, range selection, the full transaction, the LLM summarizer, the answered-route projection, step-pressure and model-switch compaction, and `compactNow`.
- compaction/command-compact → `command_compact.rs`: `@deepseek-ai/dsh-command-compact` (`/compact`)
- compaction/compaction-tool-result-pruner → `tool_result_pruner.rs`: `@deepseek-ai/dsh-compaction-tool-result-pruner`, provides `toolResultPruner`
- compaction/compaction-image-offload → `image_offload.rs`: `@deepseek-ai/dsh-compaction-image-offload`
- guard/repeat-tool-reminder → `repeat_tool_reminder.rs`: `@deepseek-ai/dsh-repeat-tool-reminder`
- llm/token-meter → `token_meter.rs`: `@deepseek-ai/dsh-token-meter`, provides `tokenMeter`
- Shared code:
  - `mod.rs` holds the plugin chain and helpers, including ports of `validateJsonSchemaValue` and `parseArguments`.
  - `interim_host.rs` holds every interim seam, as you asked.
  - `tests.rs` holds the tests.

### Tests
- **Command:**
  ```
  cd /Volumes/Backup/dsh-rust-port-checks/core-agentflow/runtime && CARGO_TARGET_DIR=/Volumes/Backup/dsh-rust-port-checks/core-agentflow/target /Volumes/Backup/dsh-rust-port-checks/integrator/cargo-q.sh test --offline --lib --no-run
  ```
  then run `target/debug/deps/ported_runtime-* agentflow`.
- **Result:** 26 passed, 0 failed.
- **19 data tests.** Expected values come from running the original TypeScript under tsx. The scripts and JSON are in `core-agentflow/expected/`. They cover:
  - goal fold, decode errors and transition errors
  - plan projection and config errors
  - compaction config, target policy, compact spec, framing and the instruction text
  - pruner output and config errors
  - token estimates
  - todo reminder truncation
  - repeat-tool texts, canonicalisation, thresholds and wildcard
  - `/goal` parse and render, and the goal round prompt
  - tool-pairing balance
  - argument validation
- **7 tests on a real host** (real agents and Session logs). They cover:
  - todo_write cases taken from tool-todo.spec.ts
  - GoalService create/pause/resume, with fold equality and a stale-ref rejection
  - `compactNow` on an empty session
  - `pruneSession` replacing a tool/result on the surface
- **Mutation check:** five mutations were applied to a copy of the module (todo truncation, retain floor, pruner marker, tool/result balance delta, goal round counter). Each was caught by its target test (5 of 5). The sources were never touched; the script is `core-agentflow/mutate.sh`.
- The host tests found one real bug, now fixed: tool arguments arrive as the raw JSON string. All tools, and the post-execute seam, now run `parseArguments` (core/tools batch.ts:99).

### Registration (for you to apply)
- In `plugins/mod.rs`: add `pub mod agentflow;`.
- In `native()`, before the interim and captured lookups: add `if let Some(plugin) = agentflow::plugin(name) { return Some(plugin); }`.
- This replaces:
  - the captured `@deepseek-ai/dsh-tool-goal` and `@deepseek-ai/dsh-tool-todo` entries (captured.rs lines ~81-83, ~88 and ~189/192)
  - whatever interim the SDK profile currently uses for plan-mode, goal, command-goal, goal-round-driver, the compaction packages, token-meter and repeat-tool-reminder

### SDK specs and recordings expected to change
- Specs: goal-parity, plan-parity, compact-parity, and the todo specs.
- Recordings:
  - goal-rounds
  - manual-compact
  - minimal-image-compaction (only the summary-error path; request-error is inert)
  - persistent-tools
  - plan-review will still fail, because `exit_plan_mode` is missing.

### Known differences (each needs your OK)
1. **Initiator** is set only around agentflow's own tool bodies, to the tool call's agent (tool-goal authority.ts:52-53). The driver uses `withoutInitiator` (goal-round-driver index.ts:309).
2. **Goal round claim timing:** a round is claimed at pre-step, because `agent/inbox/claimed` does not exist (goal-round-driver index.ts:323).
3. **Competing human prompts:** `agent/inbox/inserted` is missing, so a queued human prompt never marks a goal attempt stale.
4. **Missing driver listeners:** `agent/error` and `agent/disposed` are not listened to.
5. **Host pause:** a host-initiated pause does not cancel the running turn, because `agent.cancel` does not exist (index.ts ~300-303).
6. **Not ported in the driver:** `subagents.waitForTreeWork` is skipped, and `startsRequestSeries` cannot be expressed (index.ts:451).
7. **No disarm at load:** goals on agents that already exist are not disarmed when the plugin loads, because there is no `agents.list`.
8. **deferContext** arrives as a next-step inject (tool-goal index.ts:302).
9. **repeat-tool-reminder context** also arrives as a next-step inject, not as `additionalContexts` in the result batch (repeat-tool-reminder index.ts:200-229).
10. **System prompt sections** have no retirement or replacement (tool-goal index.ts:193; plan-mode index.ts:204, 217-219).
11. **Commands** have no `input.hint` (command-goal index.ts:196; `/plan`).
12. **Tool errors:** the `error.info` name and code are not recorded in tool/result (core/tools batch.ts:259).
13. **Model switch:** a model-switch compaction failure comes back as a plain pre-step error string, without the `MODEL_SWITCH_COMPACTION_FAILED` code (compaction-basic index.ts:200-213).
14. **compaction-basic:**
    - Its `logResult` info logs are omitted.
    - Its summarizer request has no `toolHistory` (summarizer.ts:154).
15. **Overflow recovery is inert:**
    - Context-overflow recovery in compaction-basic and the image-offload request-error hook do nothing, because `agent/request-error` is missing (compaction-basic index.ts:240; image-offload index.ts:27).
    - With no overflow path, the `maxOverflowRetries` setting is validated but never used.
16. **compactNow** uses an idle check through `agent.status()` instead of `agent.runMaintenance` (index.ts:444). There is no admission lease.
17. **Token meter:**
    - No image or file route pricing.
    - The tokenUsage, contextPressure and contextBreakdown projections are not registered.
18. **Session projections:** the interim folds the whole log on every read. No wire views.
19. **Preview text:** `previewArguments` turns a split surrogate pair into U+FFFD where JS keeps the lone surrogate.

### Blocked
- The 16-item hook list you forwarded is still open, except as noted below.
- The spine's host API is changing while I work:
  - `AgentHandle::status()` now exists, and I switched the status seam to it.
  - `registries::projections::SessionProjections` now exists. It had a borrow error in one build, so I have not moved to it yet; the seam in `interim_host.rs` can be backed by it.
  - `AgentCreated` changed to `(AgentRef, SessionStartSource)` and back to one argument within an hour. My two closures (goal.rs:1176, goal_round_driver.rs:557) match the current one-argument form.

### Adapter-map entries (original path → port path)
- **Full:**
  - packages/goal/goal → agentflow/goal.rs
  - packages/goal/command-goal → agentflow/command_goal.rs
  - packages/todo/tool-todo → agentflow/todo.rs
  - packages/compaction/compaction → agentflow/compaction.rs
  - packages/compaction/command-compact → agentflow/command_compact.rs
  - packages/compaction/compaction-tool-result-pruner → agentflow/tool_result_pruner.rs
- **Partial:**
  - packages/goal/tool-goal → agentflow/tool_goal.rs (differences 1, 8, 10)
  - packages/goal/goal-round-driver → agentflow/goal_round_driver.rs (differences 1-7)
  - packages/plan/plan-mode → agentflow/plan_mode.rs (no exit_plan_mode, differences 10-11)
  - packages/compaction/compaction-basic → agentflow/compaction_basic.rs (differences 13-16)
  - packages/compaction/compaction-image-offload → agentflow/image_offload.rs (summary-error path only)
  - packages/guard/repeat-tool-reminder → agentflow/repeat_tool_reminder.rs (difference 9)
  - packages/llm/token-meter → agentflow/token_meter.rs (measure and estimate only, difference 17)

No commits were made. Temp files are only under `core-agentflow/`.