# schedule (dsh-schedule + dsh-tool-schedule on plugin_host)

## 2026-12-14 (new Mac) — `schedule` service and tool-schedule

Worker: core runtime (schedule). Check crate `~/factory/dsh-rust-port-checks/core-schedule` (runtime/ real copy of shared, re-synced from shared at the end except my files; tools/ real copy; desktop-core/ real copy, desktop/node_modules/package*.json symlinks). Builds: `~/dsh-build/core-schedule` (runtime target), `~/dsh-build/core-schedule/desktop-core` (desktop-core target), binary `~/dsh-build/core-schedule/dsh-final` (final code; replay `schedule-a` ran on an earlier build with the same tool registration).
Deliverable: `integrator/schedule.patch` (13 files, `git apply --check -p1` clean on shared, includes the plugins/mod.rs registration lines).

### What was ported
- `runtime/src/plugins/schedule/mod.rs` — `@deepseek-ai/dsh-schedule`: `ScheduleService` (`create`, `list`, `view`, `edit`, `deliveryLimits`, `activity()`) over the existing `ScheduleActivity` (no second store). Adds the original's acting-Session bookkeeping (`involvedSessionIds` = previous ∪ actor ∪ target), `[SCHEDULE CHANGE]` notices to involved live Agents except the actor (inject; flush only when idle), `schedule/changed` (`ScheduleChanged` event) and `requestDrive()` after every committed write, `signal` checked before the write. `SchedulePlugin` (non-desktop roots): injects `agents` + `sessionPersistence`, opens the JSON domain at `<home>/storages/schedule.json`, provides `schedule`, keeps live-Agent depth/running snapshots (agent/created, agent/status, agent/disposed) for the off-thread destination checks, and runs `ScheduleDriver` only in a child that injects `sessionController` (the original delivers only through the Session activation provider). `provide_shared` lets the desktop provide the service over its own activity/targets/driver.
- `runtime/src/plugins/schedule/tool.rs` — `@deepseek-ai/dsh-tool-schedule` (`name` tool-schedule, inject tools+systemPrompt; tools register in a child that injects `schedule`): four tools with the original's parameters, descriptions (target help with the configured spacing), output schemas (`ToolHandler::output_schema`, projected as the original), presentCall cards and isConcurrencySafe (list/view) both guarded by argument validity, runForCaller (delegation depth > 0 → `subagent_session`, declared codes kept, else `internal_error`), targetFor (cwd from the header, `agentPresets.composedPreset(agent.ctx)` through `AgentPresetsComposition`), modelTask (+ `scheduledAtLocal`, id first), and one `tool:schedule` section (TOOL_SCHEDULE 2500, MANAGEMENT_AUTHORIZATION, no retirement text in the original, so plain `section`) rendering while the viewing scope's registrations resolve a create/edit handler of any mount.
- `runtime/src/plugins/schedule/local_time.rs` — `formatScheduleLocalTime` (Temporal format, offset rounded to minutes).
- `schedule_activity`: `create_as`/`update_as` (actor), `delete_returning`, `with_clock` (management clock; tests), `ScheduleTargets::with_live_depth`, `ScheduleDriver::requester`.
- Bug fix in shared code: `Target` (internally tagged serde enum) could never decode a stored target because `WireText` decodes from `RawValue`, which serde's buffered content cannot yield (`invalid type: newtype struct`). Every stored task failed in catalog/update/delivery (the schedule_activity tests that exercise it are `ignore`d off Windows, so it was not seen). Now a hand-written `Deserialize`. The schedule_activity test modules use text round trips instead of `from_value`/`to_value` for the same reason; with that, 9 of 10 schedule_activity tests pass with `--include-ignored` on macOS (before: 4).
- `desktop-core/src/backend.rs` `start_schedule_driver`: after the Host's driver starts, the Host's activity, targets and driver (`requester()`) are provided as `schedule` into the usable plugin root (`provide_shared`). `@deepseek-ai/dsh-schedule` stays shell-served: one owner.

### Tests
`cargo-q.sh test --offline --lib -- plugins::schedule schedule_activity` → 31 passed, 8 ignored (28 schedule tests + a stored-Target decode test: tool-schedule.spec.ts cases, change notices, live child refusal, the package on a plugin-host root, recorded schemas/cards/local times, a recorded 20-step tool sequence compared on model text). desktop-core `test --lib` → 16 passed, 5 ignored. `check --lib --tests` clean in my files.
Recorders (pinned original, vitest): `core-schedule/record/{tools,results}.record.ts` with `record/vitest.record.config.ts` (run from original-841f76d: `./node_modules/.bin/vitest run --config ../core-schedule/record/vitest.record.config.ts`).
Mutations (`core-schedule/mutations/mutate.py`, each restored byte for byte): 19/20 caught (incl. notice drain and duplicate-key refusal added after review); output-schema validation survived (defensive; the service cannot produce an invalid value). Note: restoring with `shutil.move` kept an older mtime, so cargo reused the last mutant's build until the files were touched; the script now touches restored files.

### Replay (snapshots/sdk, binary dsh-a, report core-schedule/inventory/replay/schedule-a.json)
5/48, the same five as cycle13. Changed failures (the tool:schedule session diff is gone in all of them; the next stage now fails):
- command-identity, permission-switch, desktop-context: sessions match; header 1 fails only on missing `ask_user_question` and `cordis_inspect` (unported tool-ask-user, tool-cordis). The schedule tools in the header equal the original.
- desktop-ptc-context, desktop-ptc-context-scoped: sessions match; system prompt fails on the PTC SDK typing of other tools (unknown outputs, missing ask_user_question/cordis_inspect); the schedule_* typings equal the original.
- goal-rounds, manual-compact: still fail at sessions, without tool:schedule (goal completion flow; post-compact skill catalog).

### GPT review (reviews/schedule.out, -r2 … -r5)
- r1 BLOCKER notices not drained at teardown → fixed (`ScheduleService::drain`, awaited before the domain closes; provide_shared registers a drain effect). SF list items absent → fixed. SF `new_once` sessionId null and NIT isConcurrencySafe on invalid args → disputed (the old derive also refused null; recorded original returns false for invalid args).
- r2 SF cancellation after the FIFO wait → fixed (signal checked after the mutation lock and, r5, again after target validation before the write). SF delivery without hostMailbox → fixed (child fails to start). SF desktop provide failure only logged → disputed (same convention as the root's sessionController; loud, the Host's own schedule unaffected).
- r3 SF panicking schedule/changed listener → caught and warned; SF undecodable entry → warned instead of empty notices.
- r4 SF duplicate keys in a stored target → refused. SF notice ordering → recorded as a known difference.
- r5: the r2 desktop dispute repeated; the post-validation cancellation check was added. No BLOCKER open.

### Known differences
- No `storageDomain`/`sessions` services on plugin_host: SDK roots open the JSON domain at `<home>/storages` (base bundle default) and ignore storage-domain routes/backends; notices flush through `AgentHandle::flush`.
- `agentPresets.composedPreset`: no port provides it; tool-schedule reads `AgentPresetsComposition` under `agentPresets`, else omits agentPreset (the original's rosterless behaviour).
- A call without a caller Agent and an invalid runtime `subagentDepth` cannot occur in the port (`ToolInvocation.agent` is required, `subagent_depth: u64`); those spec cases are not ported.
- Not on the plugin-host service: `submit`, `catalog`, `history`, `run`, `deleteInactive`, the Remote forms, `schedule/resolve-agent`, `workspace/session-activity|session-stop` listeners (the desktop shell serves these natively). JS plugins cannot call `ctx.schedule` (opaque bridge).
- Notices are injected synchronously after the write, in commit order, on the runtime thread; only their flushes run as separate tasks (drained at teardown). The original runs inject+flush in one serial queue behind earlier notices.
- Timestamps beyond year 9999 (`ScheduleInstant` range) are not formatted.
- Pre-existing, not fixed: `destination.rs` `binding()` opens/creates writers (`LiveSqliteSessions`, host state) inside `spawn_blocking`; the debug host-thread assertion fires there (`schedule_activity::destination::tests::reuses_a_durable_reservation…`, ignored off Windows). Affects desktop and SDK delivery in debug builds.

### Host asks
1. A `storageDomain` service (dsh-storage-domain + storage-json) so dsh-schedule opens the configured domain.
2. `agentPresets.composedPreset(ctx)` from the preset roster port (or adopt `plugins::schedule::tool::AgentPresetsComposition`).
3. Thread-policy fix for schedule delivery writer resolution (above).

### Final replay (dsh-final, after re-syncing the other shared changes; core-schedule/inventory/replay/schedule-final.json)
8/48: the baseline five plus ptc-cancel, ptc-turn, ptc-turn-scoped. Those three come from the shared changes synced in at the end (`plugin_host/registries/tool_outputs.rs`, recorded output schemas), not from this patch. All other scenarios fail the same way as schedule-a.
Build dirs kept: `~/dsh-build/core-schedule` (dsh-final, runtime target, desktop-core target). Delete them after integration.
