# Round G (2026-12-15)

Rules: briefs/resume-newmac.md, which builds on resume-common.md. Base everything on the shared tree as of cycle 20 (705cf60b).

Each worker delivers one patch, `integrator/<name>.patch`. It must use `diff -uN` with a/ and b/ labels, and `git apply --check -p1` must be clean on shared. Before you report, run a GPT review with `integrator/gpt-review.sh <name>`.

The full lib suite now runs with **no skips**. Known flake: `shell::bash_local::read_output_is_consuming_marks_stderr_and_separates_sections` under load.

Check for orphans with `pgrep -lf 'dsh-ptc-runtime-node.*process.js'`. Never stop processes you did not start.

CI dispatch hygiene:
- Run every step with `set -e`.
- Dispatch only after `git rev-parse origin/ci/<branch>` equals the commit you mean to test.
- Every dispatched run counts toward the cap, including cancelled ones.

## winverify (farm: wincheck2, build dir ~/dsh-build/gpui-core)
1. **bash_local race.** The test sometimes gets "a[stderr]\nb" instead of "a\n[stderr]\nb". Find out whether the product's section separator depends on chunk timing, and compare with the original's bash_local behaviour. Fix the product if it diverges, otherwise make the test deterministic.
2. **sdk_cli on Windows** (new since cycle 17, timing):
   - `an_sdk_shutdown_answers_a_pending_wait_and_itself_with_empty_results`
   - `end_of_input_with_a_wait_in_flight_does_not_deadlock`
   After "Agent turn canceled", the pending wait got no reply. Find the cause.
3. **Windows CI verification** of cycles 18–20 plus your fixes: at most 3 runs on the throwaway branch `ci/winverify`, `workflow_dispatch` only. Run the full workflow, including desktop-gpui and Linux, at least once.
   - Report minutes per job.
   - Afterwards delete the branch and its caches.
   - No secrets.
   - Classify every remaining failure on Windows and Linux.

## gpui2b (GPUI step 2, second slice; farm gpui2, build dir ~/dsh-build/gpui2)
Re-sync the farm from shared first; desktop-gpui is now in shared. Read the gpui2 section at the bottom of handoff/gpui.md, including the integrator's screenshot correction.

This slice:
- Welcome/onboarding, as the original's first-run flow.
- Tray / menu-bar item, as the original.
- Deep links: register the scheme on macOS, and route links through single instance to the running app.
- Update and mandatory update: the check, the prompt and the blocking mandatory screen, following the original's update flow. No real network call in tests; use a fixture endpoint.
- Single instance on Windows: named mutex plus pipe, compile-checked with the fake-cl cross-check (see handoff/ci.md).
- Re-capture `gpui2-main.png` with seeded Sessions. Check each screenshot's md5 so that every name is a different, real capture.

UI logic goes in plain Rust modules, tested against the original's recorded values. Add headless GPUI tests. No network, no CI.

## replay-triage (new check crate core-replay, build dir ~/dsh-build/core-replay)
The SDK replay passes 12/48. For each of the 36 failing scenarios, record the first divergence (section and a short reason) with `tools/original-replay.mjs` against a shared build. Group the scenarios by cause and write the table to `handoff/replay-triage.md`.

Then port or fix the single cause that unblocks the most scenarios, if it is at most about one worker-round of work; otherwise report its size. Packages go onto plugin_host the way handoff/schedule.md and handoff/ask-cordis.md describe, with registration lines in your report.

Goal: replay > 12/48, with every newly passing scenario named.

## gpui3 (GPUI step 3, first slice: conversation; farm gpui2, build dir ~/dsh-build/gpui2). Added 2026-12-15 after cycle 21
Re-sync the farm from shared first; it is now cycle 21, with desktop-gpui slices 1 and 2. Plan: gpui-migration.md §6 step 3 and §7.

This slice replaces the dock placeholder with the conversation for one Session:
- **Transcript:** live from the Host's projection and stream frames, as the original client renders it:
  - user and assistant messages with markdown (headings, lists, code blocks with highlighting if a crate for it is already in the offline cache, otherwise plain monospace);
  - reasoning blocks (collapsed);
  - tool-call cards (pending / running / done / error, with the title and summary the runtime's `presentCall` gives);
  - streaming deltas;
  - scroll pinning.
- **Composer:**
  - multi-line input with Korean IME;
  - send and stop through desktop_sessions;
  - disabled states;
  - the model picker read-only for now.
- **Approvals:** the permission prompt card, with allow and deny, wired to the Host.

Not in this slice: input triggers, references, attachments, queue edits, permission presets. List what each needs.

Put UI logic (message folding, markdown block model, tool-card state machine, scroll-pin rules) in plain Rust modules, tested against values recorded from the original client's specs. Add headless GPUI flows: prompt → streamed reply → tool card → approval, with the loopback model.

Screenshots: Korean and English turns, check the md5s.
No network, no CI.

# Round H (2026-12-15, after cycle 22/23)
The repo is public now. CI runs on standard runners for free; dispatch with `workflow_dispatch` only, and confirm the commit first. Never commit secrets, .env files or personal data.

## ci-verify (farm: wincheck2, build dir ~/dsh-build/gpui-core)
1. Dispatch port-ci.yml on the port branch `port/2026-12-12` at the commit the integrator names. No throwaway branch is needed anymore. Before dispatching, confirm with `git ls-remote` that the branch head equals that commit.
2. Read every job:
   - minutes per step;
   - the runner specs (cores, RAM, disk) from the log. Say whether the swap and pagefile steps are still needed;
   - the runtime test log artifact.
3. Classify every failure on Windows and Linux: a real bug, or a test that assumes one OS. Fix them the way the original behaves, in a patch.
4. Rerun until both OSes are green, or until the remaining failures are each explained. There is no fixed run cap anymore, but don't dispatch a rerun without a change that addresses a failure. The "Awaiting CI" list in integration-todo.md is what this round must cover.

## quickwins (new check crate core-quickwins, build dir ~/dsh-build/core-quickwins)
From handoff/replay-triage.md:
- cause 5: the SDK server's `durable_prompt_content` should use the `attachments` service (command-attachments, inline-image-prompt);
- cause 12: `session/resume` with `permissionMode` (session-resume);
- cause 7: the MCP worker registers tools off the runtime thread (mcp-manager).

Also the gpui2b finding: `credentials::notify_updated` runs listeners from the `dsh-credentials-local` thread, which trips the assert at `plugin_host/events.rs:45`. Move the notification onto the host.

Goal: replay > 14/48, with each newly passing scenario named.

## subagent-seams (Round H, added after cycle 24; check crate core-subagent, build dir ~/dsh-build/core-subagent)
This is cause 1 in handoff/replay-triage.md (9 scenarios): spawn-in-process, fork-in-process, mixed, continuable, continuable-inheritance, list-agents, send-message, activation-limit, team-default-enabled.

Wire `plugins/subagent/interim_host.rs` (`SpineHost`) to the spine, following the plan in replay-triage.md:
1. create/resume over `Agents::create_with`/`resume_with`;
2. a real `ChildScope` over the child Context (tool registration, guard, tools/result, restrict, sections, working directory, presets);
3. options/model over the existing handle methods;
4. stat/read over SessionPersistence, and sessionQuery through `session_host_binding::observer`.

Behaviour must match the original (`packages/subagent*`). Child logs must match the recorded fixtures.

This is expected to take 2–3 rounds. Deliver this round's slice as a patch that keeps everything green, and name which scenarios pass and what is left. Scenarios that also need JS-bridge listeners (cause 3) may stay failing; name them.

## quickwins2 (Round H, after cycle 26; check crate core-quickwins2, build dir ~/dsh-build/core-quickwins2)
From handoff/replay-triage.md and the quickwins notes appended to it:
- **cause 14:** a command RunResult has no `command/run` event (plan-review, and now command-attachments).
- **session-resume:** append `session/end-seed {}` on restore (original core/session/src/index.ts:429), and re-select the model on resume (`model/selection` plus the model-switch notice). This needs a model-selection seam on the resume setup (`AgentRef`).
- **cause 8:** `request/header` with reason `series` (goal-rounds), if it is small.

Goal: replay > 15/48, with each newly passing scenario named.

## RULE from 2026-12-15 (user, ledger E-222): GPUI layout parity
Every GPUI slice must match the original desktop client's layout: structure, spacing, proportions, font sizes and weights, colours, icon placement, element order and empty-state text. Exact pixels are not required.

Every GPUI worker's report must include reference-versus-port screenshot pairs. The integrator checks them before landing.

## gpui-parity (farm gpui2-parity, build dir ~/dsh-build/gpui2)
1. **Reference captures of the ORIGINAL client** (original-841f76d, Electron/React) for every screen built so far:
   - sidebar plus the empty state, workspace picker, settings;
   - welcome/onboarding, the update and mandatory-update screens;
   - tabs;
   - transcript (Korean and English), composer, approval card, tool card, code block.
   If Electron cannot run here, render the original client UI packages in a browser (local dev server from the original's sources and node_modules, no network) with the same fixture data as the GPUI captures. Capture at the same window size and scale.
2. **Compare** each GPUI screenshot side by side with its reference, and write the differences per screen into handoff/gpui.md (a table per screen).
3. **Fix the drift** in desktop-gpui (cycles 20, 21, 24, 26): take sizes, paddings, fonts, colours and icons from the original's CSS and tokens. Put the shared values in one theme module.
4. **Deliver** the pairs as combined images (reference left, port right), one per screen, under gpui2/parity/.
