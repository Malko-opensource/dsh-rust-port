
## 2026-12-13 — plugin-manager worker, stop for the PC move (after pm2)

### State at stop (safe point)
- No mutation is applied. The last mutation batch was restored, and the sources were diffed identical to a pristine copy.
- Check crate: /Volumes/Backup/dsh-rust-port-checks/core-plugin-manager. Its runtime/target is a symlink to /Users/potatoclone/dsh-build/plugin-manager.
- Last area run: `cargo-q.sh test --offline --lib -- plugin_manager plugin_inventory action_cards recommendations` → **147 passed, 0 failed** (log: work/test-final.log).
- **Shared and the check crate are identical for this area.**
  - The four dirs runtime/src/plugins/{plugin_manager, plugin_inventory, action_cards, recommendations} were rsynced to /Volumes/Backup/dsh-rust-port and `diff -r` showed them identical.
  - Shared check `cargo-q.sh check --offline --manifest-path runtime/Cargo.toml --lib --tests` exited 0.
  - The four dirs are still not declared in the shared plugins/mod.rs; the registration lines are in the round-1 report.
- **Check-crate-only files.** Do not copy these:
  - plugins/skill_check (mounts skill/{registry, bundled}.rs);
  - plugins/context_stub (stub of context::instructions::files::ABORTED);
  - the check crate's plugins/mod.rs, which declares permissions, skill (via skill_check), context (stub) and the four area dirs;
  - work/ (logs, mutation scripts in work/mut).
- Before the pm2 work, the check crate was refreshed from the shared runtime (everything except the four area dirs, mod.rs and the check-only stubs), so it builds against the spine's LiveLoader and sessionProjections.

### pm2 should-fixes (reviews/pm2.out): all 7 fixed, tested, in shared
1. **bundle_detail.rs, HttpFetcher:** reads the body chunk by chunk and stops past `max` even without Content-Length. Test: `stops_a_body_without_a_length_at_its_bound` (local 127.0.0.1 server only). Also the NIT: a local file's bytes are re-checked after the read (`refuses_a_local_file_over_the_bound`).
2. **yaml_nodes.rs / generated_bundle.rs:** a tag outside the YAML 1.2 core schema on a map or sequence is now kept (`tagged`) and refused; core tags (`!!map`, `!!seq`, `!!str`, ...) stay allowed. Test: `refuses_custom_tags_on_collections_and_accepts_core_ones`.
3. **creation_kind.rs, record:** returns `Result`. A failed append rejects the act (decide/restore/install/recover use `?`); generate's failure record and the disposed-agent record log the error. Test: `a_failed_decision_append_rejects_the_action_and_starts_nothing`.
4. **creation_kind.rs, undo:** a listBundles or removeBundle failure rejects the act and leaves the decision as it was. `act` is no longer always `Ok`. Test: `an_undo_whose_listing_fails_rejects_and_keeps_the_decision`.
5. **Creator workspace:** created with mode 0o700 (`atomic_write::mkdir`). Test: `creates_the_creator_workspace_private`.
6. **Unload drain:** act and reconcile hold a read guard on `operations` (tokio RwLock); the drain stops, aborts the jobs, takes the write lock, then waits for the jobs (`PersonalizedPages::drain`). Test: `unloading_waits_for_an_in_flight_undo` checks that the undo ends `unconfirmed`/`closing` (the stop ends its wait for the removal, as the original's race does) and that nothing is tracked once the drain completes.
7. **Creator guard:** `install_guard` adds a prepended `tools/pre-execute` listener (`ToolsPreExecute`, waterfall). After the inner decision is `Allow`, it denies `plugin_manager` calls other than list_plugins/list_bundles/list_version_exemptions for agents under a running Creator (`underCreator` over `parentSession`, live check through the `live` lookup). Denial reason: "Generate the new bundle files only. The caller installs them after validation." Test: `the_creator_guard_allows_only_listing_under_a_running_creator`.
- **NITs also done:** creation_kind `until_stopped` is biased toward a settled change; operations `active_recorded_run` ignores only ENOENT when removing run.json.

### Open items
- **Mutation checks for the pm2 fixes were not run** (stopped for the move). Earlier rounds: 51 caught; the one survivor was fixed and caught on re-run.
- The RecordGuard drop and finish() still ignore errors removing run.json (Drop cannot propagate).
- proxyEnvironmentForChild in the scrubbed env (needs the mcp proxy policy module).
- The ancestor-fiber stopping check in action cards (needs a Fiber parent accessor; spine ask).
- Child cleanup when the host process exits (execa cleanup).
- The Creator adapter: a `CreatorService` under "creationCreator" over `subagent::SubagentRuntime::start_activation`.
- Mounting the detail-file route (`PluginManager::serve_detail_file`).
- An "agentPresets" provider once the preset registry is ported.
- Registration in the shared plugins/mod.rs, which needs permissions, skill and context mounted.

### Exact next steps on the new PC
1. Recreate the check crate: copy /Volumes/Backup/dsh-rust-port/runtime (without target) to core-plugin-manager/runtime and link target to a local build dir. Restore the check-only plugins/mod.rs, skill_check and context_stub from this crate, or copy the whole check crate.
2. Run the area tests and expect 147 passed.
3. Run mutation checks for the 7 pm2 fixes, one batch per file group, with work/mut/mutations.py as the template. Restore with `shutil.copy` (new mtimes) and diff against a pristine copy.
4. Then the open items above, in the integrator's order.

## 2026-12-13 (new Mac) — check crate recreated, pm2 mutation checks, three tests strengthened

### Check crate
- core-plugin-manager/runtime was refreshed from ~/factory/dsh-rust-port/runtime with `rsync -a --delete`, excluding `target`, `src/plugins/mod.rs`, `src/plugins/skill_check` and `src/plugins/context_stub` (the check-only files, kept). Before the refresh the four area dirs were already identical with shared, and the shared plugins/mod.rs differed from the check one only by the check-only lines.
- `runtime/target` -> `~/dsh-build/core-plugin-manager`.
- Area run after the refresh: 147 passed (work/test-newmac.log). After the new test: **148 passed, 0 failed** (work/test-newmac-2.log).

### Mutation checks for the 7 pm2 fixes
Script: work/mut/mutations-pm2.py (batches a–e), runner work/mut/run-pm2.sh. Logs: work/mut/log-{a..e}.txt. Pristine copy of the four dirs: work/mut/pristine-newmac (taken after the refresh; its creation_kind/tests.rs updated to the strengthened tests). After every batch the mutated files were restored with `shutil.copy` and compared byte for byte with the pristine copy: identical each time; no backup left in work/mut/bak.
- a (bundle_detail, yaml_nodes): HTTP chunk bound removed -> caught (`stops_a_body_without_a_length_at_its_bound`); both local-file bound checks removed -> caught (`refuses_a_local_file_over_the_bound`); map tag not recorded -> caught (`refuses_custom_tags_on_collections_and_accepts_core_ones`).
- b (creation_kind): create ignores a failed append -> caught; undo listing failure ignored -> caught; workspace 0o755 -> caught; drain without the write lock -> caught; `under_creator` returns false on a match -> caught.
- c: sequence tag not recorded -> caught; list_bundles not exempted -> caught; **act without the read guard -> survived**; **a rejected removal ignored -> survived**.
- d: every tag treated as custom (core tags refused) -> caught; **the pre-execute listener drops the guard's denial -> survived**.
- Fixes, then batch e re-run of the three survivors: all **caught**.
  - `unloading_waits_for_an_in_flight_undo` now also asserts `undo.is_finished()` right after the drain.
  - New test `an_undo_whose_removal_fails_rejects_and_keeps_the_decision`: disposes the manager so `removeBundle` rejects ("the manager is disposed"), expects that error and an unchanged decision. A failing pnpm run is not a rejection (it settles as `application: failed`), so it cannot be used for this.
  - `the_creator_guard_allows_only_listing_under_a_running_creator` now also runs the installed `tools/pre-execute` waterfall (`listeners_for::<ToolsPreExecute>` + `events::waterfall`): an allowed install is denied with the guard's reason, a listing stays allowed, an inner denial is kept.
- Not separately killable: the local-file size check before the read and the re-check after it cover each other (only a file growing between the two tells them apart), so they were mutated together.

### Shared tree
- Only recommendations/creation_kind/tests.rs changed. The four area dirs were rsynced to ~/factory/dsh-rust-port; `diff -r` identical.
- Shared `cargo-q.sh check --offline --manifest-path runtime/Cargo.toml --lib --tests`: exit 0 (the four dirs are still not declared in the shared plugins/mod.rs, so the shared check does not compile them; the check crate does).

### Detail-file route (open item), registration lines only
The Rust plugin_host has no Connection fetch registry yet (the original registers through `scope.connection.fetch.register({ path: '/api/plugin-manager/detail-file', methods: ['GET'], requestBody: 'buffered', fetch })` under `ctx.inject(['connection'])`). The lines are in the report to the integrator of this date.

### Open items (unchanged otherwise)
RecordGuard drop/finish ignoring run.json removal errors; proxyEnvironmentForChild; ancestor-fiber stopping check in action cards; child cleanup on host exit; the Creator adapter; mounting the detail-file route (needs the connection fetch registry); agentPresets provider; registration in the shared plugins/mod.rs.
