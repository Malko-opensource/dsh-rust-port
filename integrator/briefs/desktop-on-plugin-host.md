# Desktop on the plugin_host root (design note, 2026-12-13)

Worker: desktop-on-plugin_host. Farm: `dsh-rust-port-checks/desktop-spine` (real copies of runtime, desktop, app;
targets `~/dsh-build/desktop-spine` and `~/dsh-build/desktop-spine-desktop`). Patch: `integrator/desktop-spine.patch`.

## The gap (verified 2026-12-13)
- `desktop/src` mounts no plugin_host root. Desktop Sessions run in `runtime/src/live_agents.rs` (+ `live_agents/`,
  1,767 more lines): owner prompts, queue edits, uploads, model selection, schedule reminders, job owners, quit roster,
  history output; each step calls `deepseek_messages` directly (`assistant_attempt`, `agent_inbox_driver`), with only
  the read/image tools of `live_agents/tools.rs`.
- **Second gap found while designing (blocking).** The spine has no production model route. The only
  `llm::Adapter` implementations outside tests are `plugins/llm_replay.rs` (recorded replays) and test adapters.
  Nothing registers the DeepSeek routes the desktop profile names: `@deepseek-ai/dsh-llm-deepseek-api-key`,
  `@deepseek-ai/dsh-llm-deepseek-account` (both over `dsh-llm-deepseek`'s `registerDeepSeekProvider`),
  `@deepseek-ai/dsh-deepseek-auth` (`deepseekAuth`), `@deepseek-ai/dsh-llm-retry`. `deepseek_messages` ports the
  transport/translation (StreamChunk = the llm chunk protocol), but not the adapter/registration, listing cache,
  catalog admission or credential seam. `integration-todo.md:14` already lists deepseekAuth as unassigned
  ("sdk/web worker after tool-web"). The SDK front door never needed it because the replay injects `llm_replay`.
- Consequence: moving desktop turns onto `agent_loop` today would leave desktop Sessions with no model. That drops
  original behaviour, so this step does **not** switch the desktop's turns (question Q1 below).

## The original's composition
- `apps/desktop-host/src/index.ts`: `runProfile({ profile: 'desktop', resolvedProfile, patchFiles: [], args:
  ['--no-open','--host','127.0.0.1','--port','0'], packageManager })` over `loadProfileDirectory('dsh', projectDir)`.
  The desktop-host then adds operation diagnostics, update-task control, quit inspection, `desktopFrameReceiver`,
  shared-texture, the platform-session publisher and `dsh-host-authentication-desktop`.
- `apps/cli/src/profile-boot.ts:326-349`: `profileContext = { name, packageManager?, dir, patchPath, installAnchor,
  startedBundles, cwd, home, overlayPaths, telemetryDisabledEnv }`, the launch environment, `PluginPackages`,
  `cmdline { args, exit, ready }`.
- Bundles: `official-bundles` template `web` = `dsh-base` + `dsh-web-app` (sdk = `dsh-base` + `dsh-sdk-app`). The
  port's `PreparedDesktopProfile::prepare` already initializes the desktop profile with the `web` template, and
  `DesktopProfile` composes the same tree (bundles, profile patch, home patch, startup-entry audit). The root mounts
  exactly `DesktopProfile::tree().rows()`, so the profile/bundle list equals the original's.

## Design

### 1. Root composition (`runtime/src/desktop_root.rs`) — THIS STEP (code + tests; not yet mounted by the app)
- `DesktopRoot::mount(DesktopRootParts)` on the dsh-host thread inside its `LocalSet` (asserts the host thread):
  `Root::new(RootFacts { home, cwd: profile dir, env: HostEnvironment::process_env(), platform, resolve_packaged })`,
  then `hostMailbox` (the dsh-host mailbox), `profileContext` {name: desktop, dir, patchPath, startedBundles, cwd,
  home, overlayPaths: [], telemetryDisabledEnv?}, `loader`, `appReady` (fires on `DesktopRoot::ready()`),
  `launchEnvironment` (the launch snapshot, before any row), `installAnchor` (packaged `@deepseek-ai/dsh/package.json`)
  in profileContext, `LiveLoader::mount(rows, DesktopCatalog, base_url = file:<profile>/cordis.yml)`, `liveLoader`, and
  `profileRecomposer` = hmr `LiveRecomposer::native(loader, compose_rows())` (compose = `DesktopProfile::open(home)`
  rows). Same order as `sdk_cli::run`.
- `DesktopCatalog`: shell-served packages refuse (`SHELL_SERVED` + every `@deepseek-ai/dsh-client-*`): the Tauri
  shell serves the Web server, gateway, Remote controllers, workspace, schedule, jobs-local, office-kit and the
  WebView modules itself. Local JS rows refuse (no packaged Node in the desktop yet). `dsh-session-persistence-jsonl`
  resolves to the Host's own store (`SharedPersistence`), everything else to `NativeCatalog`.
- One live writer registry: `DesktopProfile::jsonl_session_store(home)` gives the concrete `SessionStore`; the Host
  builds `LiveSqliteSessions` over it and hands `SessionPersistence::new(store, live)` to the root, so spine Agents,
  LiveAgents and the Session host bind writers in one place (ask 26). The segmented SQLite store returns `None`
  (dsh-session-persistence-sqlite has no plugin_host port): the root then opens its own, which must not run beside
  the Host's in production (Q3).
- `DesktopRoot::attach_session_host(&mut SessionHost)` = `attach_spine(&ctx)`; the listener effects are kept and
  dropped first on `dispose()`, then `ctx.dispose_all()`.
- Shared-file edits it needs (small): `sdk_cli/profile.rs` (`file_url`, `platform`, `resolve_packaged` →
  `pub(crate)`), `session_persistence_jsonl.rs` (`pub fn provide(ctx, persistence)`, `apply` uses it),
  `launch_environment.rs` (`HostEnvironment::process_env`), `desktop_profile.rs` (`jsonl_session_store`,
  `session_files` split out of `session_store`, behaviour unchanged), `lib.rs` (`pub mod desktop_root;`).

### 2. Sessions from LiveAgents to agent_loop — LATER (blocked on Q1), then this mapping
| desktop surface (today) | LiveAgents call | spine target | status |
|---|---|---|---|
| model route (every turn) | `deepseek_messages` + `DeepSeekApiKeyProvider` | `llm` adapters from dsh-llm-deepseek-api-key / -account + deepseekAuth + credentials-local | **needs package port (Q1)** |
| `session_create` | `create_owner_session` | `Agents::create_with(CreateAgentOptions{meta, agent_options})` + workspace header | needs header/meta fields check |
| `session_prompt` (+ uploads, images) | `accept_owner_prompt`, `upload_owner_file` | `Agent::followup` / `steer` with durable content; `attachments` plugin (native) for images | this-or-next step after Q1 |
| `session_cancel` | `cancel_owner` | `Agent::cancel(cause, keep_inbox)` | API exists |
| `session_update_queue` (edit/remove queued) | `update_queue(QueueAction)` | inbox edit/remove of a queued message | **spine ask** (no inbox edit API; only inserted/claimed/discarded events) |
| `session_select_model`, `session_model_catalog` | `select_owner_model` | `Agent::select_model`, `Llm::list_models` (ask 19 landed) | API exists |
| `session_fork` | `session_fork::fork_session` | `Agents::create_with{seed, inherited_event_count, parent_source}` / `SessionPersistence::fork_inherited` | API exists |
| schedule reminders (`ScheduleTargets`) | `queue_schedule_reminder` + `flush_inbox` | `Agent::followup(InboxMessage::schedule_reminder)` + flush | **spine ask** (SpineAgent::flush, already on the list) |
| local jobs (`JobOwners`) | `LiveAgents as JobOwners` | `dsh-jobs-local` in the root, or a JobOwners view over `Agents` | later |
| quit inspection (`AgentRoster`) | `LiveAgents::list` | roster over `Agents::list` + status + inbox counts | later |
| history output (`HistoryLease.output`) | `observe_output` | `agent/assistant-stream` through the Session host's accumulator (attach_spine already feeds it) | later |
| follow `{activate:true}` | `activate_owner_session` | `Agents::resume_with` | later |
- What of live_agents.rs remains after the switch: nothing of the model path. The persistence pieces the Session host
  uses already live outside it (`sqlite_sessions/{live,buffer}`, `session_events`, `session_history`); `SessionOutput`
  and `OwnerPrompt` parsing can move to the desktop adapter or go. LiveAgents is retired only when every row above is
  served by the spine.

### 3. Session host mount — THIS STEP (landed in the patch)
- The held `core-session-host/patches/desktop_src_{backend,main,native_session}.rs.patch`,
  `runtime_src_desktop_profile.rs.patch` + `.identity-unit.patch` (subagent and session_host_binding are declared
  now), `app_src_host-stream{,-iterator}.js.patch`. All apply cleanly on today's shared tree; desktop check exit 0.
- They mount `SessionHost` over the Host's existing stores (LiveSqliteSessions with the hub, LiveAgents as the
  activator, projection registry with the subagent identity unit, SQLite search when composed) and serve
  `session/list|page|events|projections|rename|attachment|search` (`session_host_request` / `_cancel`) and the
  follow / control / observeProjections / remote-access routes, plus the `api-session/*` forwarder.
- `attach_spine` on the desktop root replaces this composition's store/live with `sessionPersistence`'s (the same
  objects, by design 1). Wiring it in `backend::mount` lands with the agent_loop switch (2): before that the root has
  no Agents to listen to.

### 4. Runner dispatch — THIS STEP
- `windows_acl::runner::dispatch()` first in `desktop/src/bin/dsh.rs` main and `desktop/src/main.rs` main (before
  `operation_report_job::worker_mode`), passing the `i32` to `process::exit` (same as `runtime/src/bin/dsh.rs`).

### 5. hmr LiveRecomposer launcher (profileContext) — code THIS STEP, live LATER
- `DesktopRoot::mount` provides `profileContext` (data-only projection hmr reads), `appReady` and `profileRecomposer`;
  the root test asserts hmr's dependencies are present. It runs in the app once the root is mounted there (2).
- client_hmr `clientModules`: the desktop serves client modules from the shell (`module_bootstrap`); a clientModules
  host is a **spine/faces ask** (unchanged).

### 6. Terminal desktop routes — LATER
- TerminalRoutes/TerminalOwner/TerminalController::dispose wiring needs `terminals` (TerminalSessionService) from
  the root's `terminal_sessions` plugin; `dsh-api-terminal-controller` is shell-served in `SHELL_SERVED` until the
  shell routes read the root's service. Lands with the root in the app.

### 7. Plugin-manager detail-file route — NEEDS A HOST (spine) API
- Needs the connection fetch registry in plugin_host (options A/B in handoff/plugin-manager.md). Unchanged.

## Order of the remaining stages
1. (Q1) DeepSeek model routes as plugin_host adapters (package port: dsh-llm-deepseek registration over
   deepseek_messages, -api-key, -account, deepseekAuth, llm-retry policy).
2. Mount `DesktopRoot` in `backend::mount` on the dsh-host thread (persistence shared; JSONL only), `ready()` after
   the window publishes, dispose in `HostController` teardown before the streams retire; `attach_session_host`.
3. Switch native_session commands to the spine (table above), one command per round, each with its desktop test.
4. Terminal routes, quit/job rosters over Agents, retire LiveAgents.

## Questions for the integrator
- **Q1** Who ports the DeepSeek model routes onto plugin_host (dsh-llm-deepseek registration + -api-key + -account +
  deepseekAuth)? Without them the switch drops desktop model access.
- **Q2** Until then, should the app mount the root anyway (behaviour change: base plugins such as mcp-manager, hmr,
  plugin-manager start in the desktop process with no consumer, while LiveAgents still run turns)? This patch does not.
- **Q3** The SQLite-segmented Session store (`dsh-session-persistence-sqlite`) has no plugin_host package: with it
  enabled the root would open a second registry over the same files. Port it, or refuse the root for that profile?
- **Q4** Captured/interim tool packages (`plugins/captured.rs`, `interim/`) register recorded tool shapes. In the
  desktop root they would be offered to a real model. Replace them before the switch, or hide them in DesktopCatalog?

## Notes from the GPT review (desktop-spine, round 1)
- B2 (cancel off the host thread) fixed: `session_host_cancel` cancels on the host thread (`HostUse::run`), drops its
  admission, and a minute later removes only the entry it marked (`Cancellations::cancel_entry` / `end_entry`, new in
  plugins/session_host/search.rs); `session_host_request` ends only its own entry.
- SF (profileContext/launch facts) fixed: `installAnchor`, `launchEnvironment` added; `cwd` = profile dir is the
  original's (host-process.ts spawns the Host with `cwd: projectDir`). `cmdline` is consumed only by the app bundle
  (`dsh-web-app`), which the shell serves; `packageManager` stays a follow-up.
- B1 (Session host reads in `offthread::blocking`) is in landed runtime code (plugins/session_host/routes.rs:105,
  :147, events.rs:87; GPT sh-landing "integrate"): the closures capture the SessionHost (store + LiveSqliteSessions)
  rather than plain data, which thread-policy layer A forbids. No host entry point with a debug assertion is reached
  there (session_host tests and the desktop tests pass in Panic mode). Follow-up for the session-host owner: read
  the cold store off-thread with owned paths and do live-registry reads on the host thread.
- hmr: unloading a root whose `appReady` never fired hangs (a queued `run_reload` waits for readiness; the watch
  disposers wait for it; `decide_ready(false)` runs in a later disposer). The tests call `ready()`; the desktop must
  fire it after the window publishes and, on an early quit, before dispose. Follow-up for hmr.
