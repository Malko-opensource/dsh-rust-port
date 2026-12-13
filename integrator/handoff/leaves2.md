# leaves2 — core runtime worker (leaf packages)

## 2026-12-13 (new Mac) — first round: eight leaf packages, one stopped

Assignment: the unowned desktop-scope leaves of `integrator/coverage-audit/summary.md`:
util/chunked-list, session/session-stats, session/session-checkpoint-policy,
session/session-title-llm, session/session-title-first-prompt-llm,
deliverables/deliverable-file-references, deliverables/tool-present,
deliverables/workspace-changes, session/tool-session-control; judge util/lazy-require.

### Where things are
- Check crate: `~/factory/dsh-rust-port-checks/core-leaves2/runtime` (real-file copy of the shared
  `runtime/`, target -> `~/dsh-build/core-leaves2`). `core-leaves2/tools` is a real copy of the shared
  `tools/` (build.rs and `include_str!` need real files there); `node_modules` and `package-lock.json`
  are links to the shared tree.
- New code: `runtime/src/plugins/leaves2/` (only). Check-crate-only edits to shared files:
  `src/plugins/mod.rs` gains `pub mod leaves2;` and `pub mod session;` (see "Registration").
- Recording rig against the original: `core-leaves2/node/` (`vitest.config.ts` rooted at
  original-841f76d, `rec.sh`, `ft.spec.ts` recorded the packed-run first-token times).
- Mutation rig: `core-leaves2/mut/` (`mutate.sh`, `list.txt`, `results.txt`).

### Packages -> files
| package | file | state |
|---|---|---|
| util/chunked-list | leaves2/chunked_list.rs | full (library) |
| session/session-stats | leaves2/session_stats.rs | full fold + plugin; wire view not served (host) |
| session/session-checkpoint-policy | leaves2/checkpoint_policy.rs | full; request rejection is a finish chunk (KD) |
| session/session-title-llm | leaves2/title_llm.rs | full (library) |
| session/session-title-first-prompt-llm | leaves2/title_first_prompt_llm.rs | full; needs plugins::session |
| deliverables/deliverable-file-references | leaves2/deliverable_file_references.rs | full; no retirement text (ask 10) |
| deliverables/tool-present | leaves2/tool_present.rs | full |
| session/tool-session-control | leaves2/tool_session_control.rs | full against a local `sessionController` contract; no provider exists |
| deliverables/workspace-changes | — | STOPPED (host gaps below) |
| util/lazy-require | — | NOT-NEEDED |

### Host gaps (ask list for the spine)
1. `sessionProjections` client delivery: `wire.view`, `snapshot(session)`, `onChanged`, summary
   exclusion. session-stats registers its unit, but nothing serves `sessionStats` to a client.
2. `llm/stream` middleware failure channel: `ChunkStream` cannot throw, so the checkpoint policy's
   rejected request checkpoint ends the stream with a `finish{kind:error, failure{code:UNKNOWN}}`
   chunk instead of throwing out of the stream (adapter still not dispatched).
3. `systemPrompt` section `retirement` (existing ask 10) for deliverable-file-references.
4. Tool `presentCall` slot on `ToolDefinition` (session_send_message card).
5. A `sessionController` provider (`resolveAgent(id)`: live or restored Agent, `RemoteError`
   `session/not-found` / `session/agent-busy`). tool_session_control.rs defines the narrow contract
   `SessionControllerService(Arc<dyn SessionController>)`; until a provider publishes it, the plugin
   stays pending (inject), as in a composition without the Web Session controller.
6. workspace-changes (stopped):
   - `fs/write-intent`, `fs/edit-intent`, `fs/delete-intent` listeners are synchronous in the port
     (`IntentListener`); the original awaits `recorder.settled()` (the pending turn-start git snapshot)
     and the whole-file capture inside the intent chain. Needs async intent waterfalls (or a documented
     sync capture contract).
   - `session/disposed` (port has `agent/disposed`; confirm it is the same lifetime).
   - jsdiff `structuredPatch` with `timeout` and hunk headers (oldStart/oldLines/newStart/newLines):
     `plugins/fs/diff.rs::structured_patch_lines` returns lines only and has no timeout.
   - No Rust consumer of the `workspaceChanges` service (only client/ui-deliverables reads it).
   Size: 1,320 source lines + 1,450 spec lines (git runner, numstat, recorder, captures, paths).

### Known differences (each also in the module docs)
- checkpoint-policy: gap 2; the original injects `sessions`, the port's live-Session registry is
  `agents` (inject list `llm, sessionPersistence, agents, tools`).
- session-title-llm: port signals carry no reason, so a caller abort fails with
  `This operation was aborted`; `prepareCall` does not pin the adapter generation (the port's
  `Llm::stream` looks the route up at dispatch).
- deliverable-file-references: gap 3.
- tool-present: the open-turn check folds `TurnBoundary` from the caller's committed events (what
  `agents.turnBoundaryOf` serves) instead of asking the agents service; same result.
- tool-session-control: gaps 4 and 5; cancellation message as above.
- session-stats: gap 1.

### Not ported tests (and why)
- session-stats: change-feed/snapshot assertions (`onChanged`, `asOfSeq`, key absence) need gap 1;
  key presence/removal is checked through the registry's key-sharing rule instead.
- tool-present: "file replaced by a directory after inspecting its final component" needs a mocked
  `fs.stat`; "requires an agent" (detached call) cannot happen through the port's tool registry (every
  `ToolInvocation` has an agent); the no-workspace agent case needs an agent without cwd.
- first-prompt: the Loader-composition spec and the service-driven `refresh` cases (provider called
  directly instead; the service is plugins::session, not yet registered).
- checkpoint-policy: the Loader `unwrapExports` shape case (no Loader namespace in Rust); the
  crash-recovery e2e.
- tool-session-control: "cancellation after acceptance" (the registry converts a success under a
  fired signal to `tool call aborted`/ABORTED; covered by tools.rs, not re-tested here).

### util/lazy-require: NOT-NEEDED
`createLazyRequire(specifier, import.meta.url)` wraps Node's caller-relative `createRequire` and caches
only a successful module value, so a CommonJS Host dependency (node-pty, Windows ACL/process helpers,
the local attachment store's optional modules) is resolved from the caller's package on first use and a
broken install can be retried. Rust has no runtime module resolution: its six value consumers
(api/terminal-controller, attachment/attachment-local, sandbox/sandbox-windows-acl,
subprocess/subprocess-local, subprocess/win32-process, terminal/terminal-bash) link their dependencies
at build time, and deferred one-time initialisation is `std::sync::LazyLock`/`OnceLock` where a port
needs it. No observable behaviour remains to port.

### Tests and mutation checks
- `cd core-leaves2/runtime && ../../integrator/cargo-q.sh test --offline --lib leaves2`: all pass
  (count in the final report).
- `core-leaves2/mut/mutate.sh` (29 mutations over all eight modules, `mut/list.txt`): 29 caught,
  0 survived, every file restored byte for byte (cmp). `results.txt` labels them `COMPILE-ERROR`
  because the script's grep matched cargo's `error: test failed`; each line names the failing tests.
- A full `plugins::` run in the check crate showed failures only in other areas
  (agentflow::tests::host goal/activation cases, context::instructions baseline discovery,
  permissions::user_questions) and a hung agentflow host test; I stopped it. Not caused by leaves2
  (nothing there references it); not compared against a shared-tree baseline.

### GPT review (reviews/leaves2.out) and the fix round
- BLOCKER sessionStats has no client delivery: agreed it is a host gap (gap 1). Fixed by holding the
  registration: `leaves2::plugin` no longer serves `@deepseek-ai/dsh-session-stats`; the module stays.
- BLOCKER present append failure is swallowed: the original does the same — core/tools pipeline.ts:495
  logs `tool "<name>" (<callId>): tools/result observer failed: <message>` and keeps the result. The
  port's warning now uses that exact text.
- SHOULD-FIX title identity dropped at the provider seam: the seam (`plugins/session/session_title.rs`,
  `generate -> Result<Value, String>`) carries a message only; recorded as a known difference in
  title_first_prompt_llm.rs. Ask: an error type with `code` on the seam if the service needs it.
- SHOULD-FIX null config values: recorded from the original (node/sz.spec.ts): `maxFiles: null` takes
  the default 8 (port already did; a non-number now fails with `$.maxFiles expected number but got 3`);
  `provider: null` / `model: null` count as supplied (fixed; tests added).
- SHOULD-FIX cancellation drops the controller future: documented on `SessionController` — the
  controller owns and shares the restoration; the returned future only waits for it.
- Round 2 (reviews/leaves2.out, round 1 kept as reviews/leaves2.round1.out): all round-1 responses
  confirmed; one remaining BLOCKER — title error identity (code, timeoutMs) lost at the provider seam.
  Response: not observable in the original's shipped paths. The service's automatic generation logs a
  provider failure as `String(error)` (session-title index.ts:585: `Error: <message>`, no code), and
  `sessionTitle.refresh` has no non-test caller in the original packages; the message crosses the
  port's seam unchanged (new test `a_failure_crosses_the_seam_as_its_message`, NO_ADAPTER message
  recorded as `no adapter registered for provider "<p>"`, matching llm index.ts:1017). Carrying the
  code needs an error type on `plugins/session/session_title.rs` (session area), listed as an ask.
  Not re-reviewed after this response.

### Registration (integrator applies)
- Copied (undeclared, so the shared crate is unchanged): `dsh-rust-port/runtime/src/plugins/leaves2/`
  (identical to the check crate, `diff -r` clean).
- `runtime/src/plugins/mod.rs`: `pub mod leaves2;`. leaves2 also needs `pub mod session;` (title_llm.rs
  and title_first_prompt_llm.rs use `plugins::session::session_title`); it compiles in the check crate
  with both lines. Without registering `plugins::session`, drop `title_llm`/`title_first_prompt_llm`
  from leaves2/mod.rs (two `pub mod` lines and one match arm).
- `native()`: before `interim::plugin(name)`:
  `if let Some(plugin) = leaves2::plugin(name) { return Some(plugin); }`
  Serves: dsh-session-checkpoint-policy, dsh-deliverable-file-references, dsh-tool-present,
  dsh-session-title-first-prompt-llm, dsh-tool-session-control (held: dsh-session-stats).
  No interim or captured entry is replaced (none of these packages was served before).
- Expected SDK replay effect (snapshots/sdk): `present` schema in tool-schemas of background-wait-steer,
  command-attachments, cua-run-code, desktop-context, manual-compact, mcp-manager, plan-review,
  team-default-enabled; the `ui:deliverable-file-references` section in system-prompt of
  command-attachments, cua-run-code, desktop-context, desktop-ptc-context, desktop-ptc-context-scoped,
  manual-compact, mcp-manager, plan-review, team-default-enabled; session-title-after-turn composes
  the first-prompt provider (needs the real `sessionTitle` service from plugins::session).
