# Core integration batch 1 (farm `integ/`, 2026-12-13)

Prepared by the integration worker. Nothing was landed in the shared tree. Farm: `dsh-rust-port-checks/integ/`.

- `integ/runtime` is a real-file copy of `dsh-rust-port/runtime` without `target`. Its `target` links to `~/dsh-build/integ`.
- `node_modules`, `package*.json`, `desktop` and `tools/*` are links into the shared tree.
- `tools/raster-native.mjs` and `tools/thread-policy.mjs` are real copies. The thread-policy baseline is copied into `integ/inventory/`.
- `integ/replay.mjs` runs the shared replay tool but writes its reports to `integ/inventory/replay/`, not the shared tree.

## One-step landing
- **Everything at once:** `cd dsh-rust-port && git apply -p1 ../dsh-rust-port-checks/integrator/integ-batch-1.patch`. I checked it with `git apply --check` against shared at 14:50 and it applies cleanly. The patch covers exactly the 36 files listed at the end.
- **Or copy the files** from `integ/runtime` and delete the 2 removed files.
- **After copying, `touch` the copied `.rs` files.** `cp -p` keeps the old mtimes, so cargo treats the files as fresh and skips the rebuild. This hit me in the farm.
- **Afterwards**, `Cargo.lock` gains about 30 packages. All of them are in the offline cache, and cargo resolved them offline.

### Shared-tree snapshot (for merging later shared changes)
`integrator/integ-baseline/` holds:
- `shared-runtime.sha256` and `shared-runtime.mtimes`: all 4,639 runtime files at 13:18 (shared HEAD d881e1d1, plus uncommitted terminal/mod.rs and terminal/tests.rs).
- `resync-1.sha256`: the 13:30 re-sync of `plugins/shell/` (18 files, with tool_persistent) and `plugins/recommendations/creation_kind/tests.rs`.
- `resync-2.sha256`: the 13:47 re-sync of the spine files: plugin_host/{context,events,fiber,loader,mod}.rs, plugin_host/registries/llm.rs and plugins/{agent_loop,session_persistence_jsonl,llm_replay}.rs, plugins/hmr/live.rs.
- **Spine files:** I edited none of them, so there was nothing to merge. Shared's versions were taken as they are.
- **Re-list what the batch changed:** `python3 -I integ/mychanges.py` compares the farm with the last-synced hashes. Output is saved in `integ/logs/mychanges.txt`.
- At 14:50 every shared file outside this batch's own edits equals the synced hashes.

## Applied, per area (in this order; `cargo-q.sh check --offline --lib --tests` after each, all rc=0)
Logs are in `integ/logs/check-*.log`.
- **Baseline farm:** 338 warnings.
- **Final:** 344 warnings. Five are new dead-code warnings from modules that are declared but not served, plus one in plugin_manager/profile.rs:97.

### plugins/mod.rs
Exact diff in the patch. The module declarations:
`action_cards, agentflow, attachments, client_hmr, context, fs, hmr, mcp, credentials, permissions, plugin_inventory, plugin_manager, recommendations, shell, skill, spill, subagent, subprocess_terminal, terminal, terminal_controller, terminal_sessions, web`

The `native()` chain:

`core → agent_loop → session_persistence_jsonl → llm_replay → attachments → fs → agentflow (except dsh-plan-mode) → subagent → web → hmr → client_hmr → plugin_manager → plugin_inventory → action_cards → permissions → spill → context (only dsh-time-context | dsh-agent-instructions) → terminal_sessions → shell → interim → credentials → mcp → captured`

### 1. permissions (+ windows_acl, sandbox_local, user_questions)
- **Copied from core-permissions:** `plugins/permissions/{windows_acl,sandbox_local,user_questions}/` (19 files) and its `permissions/mod.rs`. That mod.rs adds 3 `pub mod` lines and the `sandbox_local::PACKAGE` / `user_questions::PACKAGE` arms. All other core-permissions files are identical to shared.
- **Chain:** `pub mod permissions;` and `permissions::plugin` before `interim`. The interim dsh-sandbox-policy, user-approval and permission-presets arms are now unreachable. I left them in interim/permissions.rs because they are dead but harmless; delete them later.
- **Runner dispatch:** added as the first statement of `runtime/src/bin/dsh.rs` main:
  `if let Some(code) = ported_runtime::plugins::permissions::windows_acl::runner::dispatch() { std::process::exit(code); }`
- **NOT applied (outside the farm), still yours:** the same line in `desktop/src/bin/dsh.rs` (first line of main) and in `desktop/src/main.rs:690` (before `operation_report_job::worker_mode`).
- **Also still yours:** the packaging of landlock-run.

### 2. shell
- **Chain:** `pub mod shell;` and `shell::plugin` before interim.
- **Re-synced** from shared (18 files, `pub mod tool_persistent;`).
- **Removed:**
  - `plugins/interim/tool_bash.rs`, its mod line, its `.or_else` arm and its `tool_handler` arm. `tool_handler` now always returns None.
  - captured.rs `dsh-tool-bash` and `dsh-tool-jobs` from both `contributions` and the static list.
- **New glue file `plugins/terminal_sessions.rs`.** It serves `@deepseek-ai/dsh-terminal` and provides `terminals` (TerminalSessionService). Its OwnerHooks run over `agents`: `live` is `agents.get(id)` with the same Arc, and `on_dispose` is the owner's `effect_async`. A `dispose_all` teardown effect runs on the plugin context. It mirrors TerminalsHost in shell/tool_persistent_tests.rs. **Please review it:** it is the only new code in this batch.

### 3. spill + context + skill (ctx1 decision)
- **Served:** `pub mod spill;` with `spill::plugin` (dsh-spill-local only, because spill-policy is held inside spill itself), and `pub mod context;` with a name filter that lets only dsh-time-context and dsh-agent-instructions through.
- **`pub mod skill;`** is declared but not chained.
- **Held, unchanged:**
  - dsh-file-reference-local (ask 40).
  - dsh-skill, dsh-skill-filesystem and dsh-tool-skill (ask 38) stay on core.rs, interim/tool_skill.rs and CapturedSkills. The core.rs, captured.rs and interim removals from the core-context report are NOT done.
  - dsh-spill-policy (ask 20).
- **Those asks look landed by the spine.** Spine (d) landed 5/20/21 and (e) landed 7/24. Ask context whether 20 and 40 can be served now.
- **Cargo:** `notify = "8"` under `[target.'cfg(unix)'.dependencies]`. The lock gains notify 8.2.2, notify-types, inotify(-sys), kqueue(-sys) and objc2-core-{foundation,services} 0.3.2, matching core-fs.
- The core-context check crate has `context/session_reference/` only there (WIP, not in the todo). I did not take it.

### 4. fs + attachments (+ read_tool overlay)
- **Chain:** `pub mod fs; pub mod attachments;` with attachments and then fs, before interim.
- **Copied:** `core-fs/overlay/read_tool/native.rs` → `runtime/src/read_tool/native.rs`. The other overlay files (fs_patch/cases.json, read_image/mod.rs) are already identical to shared.
- **Removed:** captured.rs `dsh-tool-fs` and `dsh-tool-fs-search` (contributions and the static list).
- **Dedupe:** `subagent/mod.rs` `#[path="../fs/paths.rs"] mod host_paths` became `use crate::plugins::fs::paths as host_paths;`.

### 5. agentflow
- **Chain:** `pub mod agentflow;` and `agentflow::plugin` before interim.
- **Removed:** captured.rs `dsh-tool-goal` and `dsh-tool-todo`, which agentflow serves. `dsh-tool-workflow` stays captured.
- **HELD: `@deepseek-ai/dsh-plan-mode`** (name filter in native()). With it served, every request header gains the `exit_plan_mode` tool. The recorded SDK headers don't list it, so text-turn, multi-turn, bash-tool and max-tokens-continue failed (replay 1/48). **Owner: agentflow.** The original probably registers it only in plan mode, or hides it from the header.
- **Not done:** the userQuestions adapter (`interim_host::user_questions` → permissions::user_questions now exists) and compactNow → run_maintenance. Both are code changes for agentflow.

### 6. mcp + credentials
- **Chain:** `pub mod mcp; pub mod credentials;` with credentials and then mcp, right before captured.
- **Not deduped:** `mcp/args.rs` vs `fs/schema.rs`. They are no longer verbatim copies: mcp's has the ask-4 ToolErrorInfo, fs's doesn't, and fs's has the FsError conversion. Deduping is a code change, so it stays with mcp/fs. `plugin_manager/args.rs` is the same story.

### 7. subagent
- **Chain:** `pub mod subagent;` and `subagent::plugin` before interim and captured. It covers dsh-subagent, the fork/spawn-in-process providers, dsh-tool-subagent and dsh-tool-subagent-control.
- **Removed from captured.rs:** the `dsh-tool-subagent` and `dsh-tool-subagent-control` contributions, the static `subagent:identity` context, and the now-unused `context_order` / `PromptContext` imports.
- **Not done:** session_host_binding (session_host is held).

### 8. web (+ html5ever)
- **Chain:** `pub mod web;` and `web::plugin` before interim.
- **Removed:** captured.rs `dsh-tool-web`, so its `config` parameter became `_config`. Only dsh-tool-workflow is left there.
- **Dedupe:** deleted `web/tool_args.rs`; `tool_web/mod.rs` now uses `crate::plugins::fs::schema`.
- **Cargo:** `html5ever = "=0.40.1"` and `encoding_rs = "0.8.44"`. The lock gains markup5ever, tendril, string_cache, phf*, web_atoms, core_detect, multiversion_no_op, simdutf8 and others.
- **Not done:** readiness listening to credentials events.

### 9. terminal family
- **Declared:** `pub mod subprocess_terminal; pub mod terminal; pub mod terminal_controller;` (plus `terminal_sessions` above).
- **`experimental/mod.rs`:** `pub mod terminal_panel; pub mod tool_terminal;`.
- **Cargo:** windows-sys gains `Win32_System_Console`.
- None of these have Plugin entries.
- **Still yours:** the desktop route wiring (TerminalRoutes, TerminalOwner, TerminalController::dispose), `terminals` as TerminalSessionService (done via terminal_sessions), terminal-bash register_backend + BashExecution, sandbox_mode_fence in the sandbox/mode veto, and the child_env/signal_name/js_trim/ENCODING_PREAMBLE dedupe (code changes).

### 10. plugin_manager + plugin_inventory + action_cards + recommendations
- **Chain:** 4 `pub mod`; plugin_manager, plugin_inventory and action_cards before interim.
- **HELD: `recommendations::plugin`** (declared, not chained). It requires pluginManager, actionCards, subagents and profileContext. The SDK profile lists their skills through CapturedSkills, and the 2026-12-12 incident showed that dropping those skills broke the replay. I did not re-test it separately after finding the plan-mode cause.
- **Not done (code):** the plugin_manager `hmr` seam → `plugins::hmr` adapter, the Creator adapter, the detail-file route, and agentPresets.
- **Not taken:** core-plugin-manager's bundle_detail.rs and yaml_nodes.rs differ from shared. Its worker was running pm2 mutations, so these are likely applied mutants.

### 11. hmr / client_hmr
- **Chain:** `pub mod hmr; pub mod client_hmr;`, both before plugin_manager.
- **Inert:** hmr requires `profileRecomposer` and client_hmr requires `clientModules`, and neither is provided.
- **LiveRecomposer launcher line NOT applied.** It needs a launcher that projects profileContext `{dir, patchPath, home, overlayPaths, startedBundles}`. sdk_cli projects only `{name, cwd, home}`, and the desktop has no plugin_host root. It belongs to desktop-on-plugin_host.

### 12. Cargo extras
tokio gains `"net", "signal"` (expA and sdk).

## Tests (`cargo-q.sh test --offline --lib`)
- **Environment:** `DSH_FS_TEST_TMP=<checks>/integ` and `DSH_TEST_RG=<original>/…/ripgrep-darwin-arm64/bin/rg`.
- **Run 1 hung.** `plugins::agentflow::tests::host::external_change_is_never_stranded_on_release` spun for more than 13 minutes and I killed it (log `logs/test-lib-full-run1-hung.log`). It appends from a `std::thread` while the host thread busy-loops, which conflicts with the thread policy. **Owner: agentflow.**
- **Run 2** (`--skip external_change_is_never_stranded_on_release`, after the spine and shell re-syncs): **1919 passed, 25 failed, 78 ignored** (`logs/test-lib-run2.log`).

Registered-area counts (passed / failed / ignored):

| area | passed | failed | ignored |
|---|---|---|---|
| permissions | 191 | 1 | 0 |
| fs | 53 | 13 | 1 |
| attachments | 3 | 0 | 0 |
| shell | 165 | 0 | 0 |
| spill | 50 | 0 | 0 |
| context | 44 | 1 | 0 |
| skill | 29 | 0 | 0 |
| agentflow | 50 | 6 | 0 (+1 skipped) |
| mcp | 42 | 0 | 1 |
| credentials | 15 | 0 | 0 |
| subagent | 71 | 0 | 0 |
| web | 77 | 0 | 0 |
| terminal | 11 | 0 | 0 |
| terminal_controller | 38 | 0 | 0 |
| subprocess_terminal | 10 | 0 | 0 |
| plugin_manager | 118 | 0 | 0 |
| plugin_inventory | 4 | 0 | 0 |
| action_cards | 7 | 0 | 0 |
| recommendations | 19 | 0 | 0 |
| hmr | 47 | 0 | 0 |
| client_hmr | 11 | 0 | 0 |
| experimental::tool_terminal | 5 | 0 | 0 |
| experimental::terminal_panel | 4 | 0 | 0 |
| read_tool | 3 | 0 | 0 |

Failures with their likely owners:
- **fs (13), owner fs + thread-policy.** The failing tests are all fs_* / apply_patch_* / str_replace_editor / tools_follow_the_session_directory / same_and_weaker_mode. Each panics with "host state reached off the runtime thread … plugin_host/events.rs:52 on tokio-rt-worker". The backtrace (`logs/fs-read-backtrace.log`) runs `tool_fs::execute` → `spawn_blocking` → `block_on(ensure_cwd)` → session event listeners. That is a thread-policy B site that the spine's new debug asserts now catch. It is real production code, not just tests: see the replay hangs below.
- **agentflow (6), owner agentflow.** The tests are activation_edge…, cycle_mutation…, goal_activation_survives_interleaved_appends, goal_changes_publish_after_the_append, nested_edit…, observer_joining…. Each panics at agent_loop.rs:1926 off the host thread, because the tests drive agents from bare `std::thread`s. Rework under the thread policy (known).
- **permissions (1), owner permissions.** `user_questions::tests::concurrent_answers_queue_exactly_one_reply` hits the same off-thread assert from `std::thread` in the test.
- **context (1), owner context (test environment).** `instructions::tests::baseline_discovery_matches_the_recorded_original` gets an index out of bounds at tests.rs:187. `find_project_root` walks above the scratch dir: the scratch is inside the dsh-rust-port-checks git checkout, and a marker there is found. The test needs a scratch outside any repo, or a stop.
- **Pre-existing in shared, not from this batch.** I confirmed these 4 by running them in the shared tree (`logs/shared-preexisting-4.log`):
  - assistant_attempt::prunes_truncated… and deepseek_messages::sse::translates_split…: `Number(3.0)` vs `3` (WireNumber, ask 45).
  - desktop_profile::desktop_build_version…: `.env` sets DSH_CLIENT_VERSION.
  - desktop_settings::startup_reload…: ENOENT.

## SDK replay (from the farm, `node integ/replay.mjs runtime/target/debug/dsh <name> snapshots/sdk`)
- **First attempt (plan-mode and recommendations served): 1/48** (`integ/inventory/replay/integ-batch-1.json`). All of text-turn, multi-turn, bash-tool and max-tokens-continue failed on the extra `exit_plan_mode` tool in the request header.
- **Final batch (plan-mode and recommendations held): 5/48, the same five as the baseline `newmac-first.json`** (retained V3 max-tokens, bash-tool, max-tokens-continue, multi-turn, text-turn). Report: `integ/inventory/replay/integ-batch-1b.json`.
- **BLOCKER before landing: 4 scenarios now hang until the 120 s timeout instead of failing.** They are command-identity, dynamic-tool-updates, persistent-tools and system-prompt-in-history. Their dsh processes stay alive after the test ends; I killed them.
- **How I bisected:** a temporary `DSH_INTEG_SKIP` env switch in native(), since removed (`integ/bisect.sh`).
  - system-prompt-in-history (a `read` call) hangs only when **fs and permissions** are both served.
  - command-identity (the native `/permission` command) hangs only when **permissions and shell** are both served.
  - The likely cause is the fs backtrace above: a tool body in `spawn_blocking` reaches host state, the debug assert panics in the blocking task, and the tool future never settles. Shell probably has the same pattern.
  - **Owners: fs and shell** (thread-policy B sites; fix-list.md), with permissions as the enabling path. Release builds have no assert, but the off-thread access is still a policy violation.
- **Other changed failure messages** (pass count unaffected): command/run events now exist, so manual-compact, permission-switch, plan-review and goal-rounds fail later, on missing capture files. Also:
  - tool-error-details: the text is now "Error: invalid ar…" instead of "AUTO_DENIED".
  - minimal-image-compaction now ends with a turn/end.
  - See the diff in `integ-batch-1b.json` vs `newmac-first.json`.
- **Thread-policy ratchet (farm):** 215 vs baseline 214. The only rise is spine's `plugin_host/events.rs send_sync 5 > 3` from the re-synced spine files; shared shows the same. This batch alone is −1 blocking, because interim tool_bash was removed.
- **Windows:** no full-crate Windows check. build.rs needs MSVC, and the wincheck crate is a separate harness.

## Held, with reasons (summary)
- **dsh-plan-mode:** exit_plan_mode in every header. Owner agentflow.
- **recommendations::plugin:** needs services the SDK profile lacks; captured skills stay.
- **skill serving and the core.rs/interim/captured skill removals:** ask 38.
- **file-reference-local:** ask 40.
- **spill-policy:** ask 20.
- **hmr LiveRecomposer launcher, client_hmr clientModules:** need the desktop/launcher profileContext; desktop-on-plugin_host.
- **Desktop runner-dispatch lines and terminal desktop routes:** outside the runtime farm.
- **Code-level dedupes and adapters:** mcp/plugin_manager args vs fs::schema, terminal child_env etc., agentflow userQuestions/run_maintenance, plugin_manager↔hmr seam, Creator adapter, subagent session_host_binding.
- **Not taken from check crates:** core-shell tool_persistent (already in shared), core-context session_reference (WIP), core-plugin-manager bundle_detail/yaml_nodes (mutation run in progress).

## Files that differ from the shared tree (`diff -rq` at 14:50, excluding the re-synced spine and shell files, which are equal)
```
CHANGED  runtime/Cargo.lock
CHANGED  runtime/Cargo.toml
CHANGED  runtime/src/bin/dsh.rs
CHANGED  runtime/src/experimental/mod.rs
CHANGED  runtime/src/plugins/captured.rs
CHANGED  runtime/src/plugins/interim/mod.rs
REMOVED  runtime/src/plugins/interim/tool_bash.rs
CHANGED  runtime/src/plugins/mod.rs
CHANGED  runtime/src/plugins/permissions/mod.rs
ADDED    runtime/src/plugins/permissions/sandbox_local/{mod,profiles,tests}.rs
ADDED    runtime/src/plugins/permissions/user_questions/{mod,projection,tests,timed_wait,types}.rs
ADDED    runtime/src/plugins/permissions/windows_acl/{abi,acl_bytes,command_line,error,mod,path_boundary,runner,skill,tests,win32,workspace_sid}.rs
ADDED    runtime/src/plugins/permissions/windows_acl/assets/diagnose-windows-sandbox-acl/SKILL.md
ADDED    runtime/src/plugins/permissions/windows_acl/assets/diagnose-windows-sandbox-acl/scripts/diagnose-windows-sandbox-acl.ps1
CHANGED  runtime/src/plugins/subagent/mod.rs
ADDED    runtime/src/plugins/terminal_sessions.rs
CHANGED  runtime/src/plugins/web/mod.rs
REMOVED  runtime/src/plugins/web/tool_args.rs
CHANGED  runtime/src/plugins/web/tool_web/mod.rs
CHANGED  runtime/src/read_tool/native.rs
```
