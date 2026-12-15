# Round F (2026-12-15)

The integrator collected these items after cycle 17 (ask-cordis + spine-E).

Rules: briefs/resume-newmac.md, which builds on resume-common.md. Base everything on the shared tree as of cycle 17.

Each worker delivers one patch, `integrator/<name>.patch`. It must use `diff -uN` with a/ and b/ labels, and `git apply --check -p1` must be clean on shared. Before you report, run a GPT review with `integrator/gpt-review.sh <name>`.

Testing rules:
- Always pass `--skip external_change_is_never_stranded_on_release --skip deep_text_is_read_and_written_without_recursion`, unless your item is to fix those tests.
- Check for orphans with `pgrep -lf 'dsh-ptc-runtime-node.*process.js'`. Never stop processes you did not start.

## testfix (farm: core-agentflow, build dir ~/dsh-build/core-agentflow or new)
Make the macOS/Linux lib suite pass with no known failures and no skips. Today's 11 known failures plus the 2 skipped hangs:
- agentflow host tests (6), `external_change_is_never_stranded_on_release` (hangs) and `user_questions::concurrent_answers_queue_exactly_one_reply`. They drive host state from a bare `std::thread`. Make them run on the host thread or mailbox, the way the product does (see `debug_assert_host_thread!`, `offthread`). If the test is right and the product is wrong, fix the product. Never weaken what a test asserts.
- `liveshare js_json::deep_text_is_read_and_written_without_recursion` (hangs).
- `context baseline_discovery_matches_the_recorded_original`, which depends on the environment. Isolate the environment the way the original's test does.
- `desktop_profile::desktop_build_version_reaches_the_host_and_its_children`. A `.env` sets `DSH_CLIENT_VERSION`; isolate the test from it.
- `desktop_settings::startup_reload_tests::reloads_configuration_without_replacing_the_startup_popup_choice`.
- `spill::private_root_is_a_stable_absolute_directory` (flaky under load).

Goal: the full lib suite run 3 times in a row with no skips gives 0 failures. Report any test you could not fix and why.

## win-rest (farm: wincheck2, build dir ~/dsh-build/gpui-core, which you share with the gpui worker)
The remaining Windows-only failures from CI run 49465153964 are in `wincheck2/ci/run3-win-failed.txt` and handoff/ci.md: ssh paths 9, permissions 9, spill 4, skill 3, context 3, terminal/bash/controller 3, plus 11 single tests. testfix owns the agentflow and user_questions tests; skip them here.
- For each failure, decide whether it is a real Windows bug or a test that assumes Unix.
- Fix the real bugs the way the original behaves on Windows.
- Gate the Unix-only tests with cfg(unix) or an ignore that gives the reason. Never weaken what a test asserts on Unix.
- Also un-ignore the `schedule_activity` tests that were Windows-only: spine-E showed they pass on macOS.

CI limits: at most 3 runs, `workflow_dispatch` only, on the throwaway branch `ci/winrest`.
- Report minutes per job.
- Afterwards delete the branch and its caches.
- No secrets.

## gpui2 (GPUI step 2, first slice: shell frame)
Plan: briefs/gpui-migration.md §6 step 2, §7 test strategy, §10–11, and handoff/gpui.md, including the quit finding.

Create the product crate `desktop-gpui/` in the shared tree, next to desktop-core. Build it in a farm copy, e.g. `dsh-rust-port-checks/gpui2/` with a copy of shared. Start from gpui-spike, but this is product code, not a spike.

This slice:
- App start and Backend mount through desktop-core.
- Main window with a sidebar listing Sessions through the session host, live.
- Dock/tab frame with a placeholder for the conversation, which comes in step 3.
- Workspace picker.
- Settings shell, with the frame and navigation only.
- Quit that closes the Backend first and then calls `cx.quit()`, as the handoff found.
- Single instance on macOS.

Put UI logic in plain Rust modules without GPUI types, tested against the original's recorded values where the original has them: sidebar grouping and ordering, workspace picker rules, and settings navigation. Add GPUI headless tests for the views.

Not in this slice: tray, deep links, updates, onboarding. List what each needs.

Also:
- Keep Linux in scope: code the GLib pump and the backend choice per §11, compile-checked where possible.
- Add the crate to port-ci.yml as a step, but do not run CI.
- The patch adds the whole crate.
- The Svelte/Tauri app stays as it is.
