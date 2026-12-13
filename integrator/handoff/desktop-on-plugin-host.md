# desktop-on-plugin_host handoff

## 2026-12-13 (new Mac) — stage 1: design, session host mount, inert desktop root

- Design note: integrator/briefs/desktop-on-plugin-host.md (with the GPT review notes at the bottom).
- Farm: dsh-rust-port-checks/desktop-spine (real copies of runtime, desktop, app, tools/ui-test, tools/port.test.mjs,
  tools/thread-policy.mjs; targets ~/dsh-build/desktop-spine{,-desktop}). work/ holds the logs, make-patch.sh,
  mutants.sh, vitest.farm*.mjs (run the UI suites from the shared root, serving the farm's host-stream files).
- Patch: integrator/desktop-spine.patch (17 files, `git apply --check -p1` clean in dsh-rust-port).
- Blocking finding: the spine has no production model route (no llm::Adapter for dsh-llm-deepseek-api-key /
  -account / deepseekAuth). Desktop turns therefore stay on LiveAgents; the root is code + tests only (Q1-Q4 in
  the note).
- Open after review round 2: B1 Session host reads in offthread::blocking capture SessionHost (landed session_host
  code, routes.rs:105/147, events.rs:84) — activated in the desktop by this patch. SF: hmr hangs on unload when
  appReady never fired.
- Results (final code): runtime check --lib --tests 0; runtime tests (desktop_root, session_host, desktop_profile,
  sdk_cli, launch_environment, session_persistence, hmr, agent_loop, session_events, sqlite_sessions) 224 pass /
  1 fail (desktop_build_version_reaches_the_host_and_its_children, pre-existing per integ-batch-1.md) / 27 ignored;
  desktop tests 79/0/7 (new: the_plugin_host_root_runs_a_turn_on_the_host_thread); thread-policy 213 (= shared);
  port tests 571/0/44; SDK replay 5/48 same five (inventory/replay/desktop-spine.json); ui2-core experimental
  17 fail -> 1 fail (remaining one needs slot-bindings.patch); main UI suite identical (84 pre-existing failures).
  Mutants on desktop_root.rs: 6/6 caught (work/mutants.sh, mutants-m2.sh).
