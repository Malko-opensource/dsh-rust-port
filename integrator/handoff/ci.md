# CI / Windows worker

## 2026-12-13 (new Mac) — Windows compile fixes and port-ci limits (wincompile, 2026-12-14)
Farm: dsh-rust-port-checks/wincheck2 (build dir ~/dsh-build/gpui-core, shared with the gpui worker). Deliverable:
integrator/wincompile.patch (12 files, `git apply --check -p1` clean on shared as of 08:50 UTC 2026-12-14, i.e. with
spine-D1..D3 and tool_outputs already in the working tree). GPT review reviews/wincompile.out round 2: "integrate"
(round 1 BLOCKER: stat read size and revision from two metadata reads -> fixed with session_files::file_identity).

Local Windows cross check (works on this Mac, no cl.exe needed): wincheck2/.fakecc holds fake `cl`, `lib`, `nasm`,
`llvm-rc` that only write empty outputs, enough for `cargo check`:
  PATH=$PWD/.fakecc:$PATH RUSTC_WRAPPER= AWS_LC_SYS_CMAKE_BUILDER=0 CC_x86_64_pc_windows_msvc=$PWD/.fakecc/cl \
  CXX_x86_64_pc_windows_msvc=$PWD/.fakecc/cl AR_x86_64_pc_windows_msvc=$PWD/.fakecc/lib \
  ../integrator/cargo-q.sh check --offline --target x86_64-pc-windows-msvc --manifest-path runtime/Cargo.toml --lib --tests
(desktop additionally needs node_modules/.dsh-office-kit and .dsh-ripgrep dirs and desktop/target/windows-cli/runtime/cli/bin).
It found the desktop browser_webview2.rs errors that CI had not reached yet.

CI runs on throwaway branch ci/wincompile (deleted afterwards, its two Actions caches deleted):
- 49231672436: windows 54.1 min (failure: runtime tests 2060/90, desktop-core 20/1; desktop check+tests OK 81+13;
  gpui-spike release OK 19.9 min); ubuntu 46.3 min cancelled at the 45-min limit inside gpui-spike (runtime 2402/18,
  desktop-core 16/0, desktop OK).
- 49239728322: windows 51.9 min (runtime 2061/89, desktop-core 20/1, desktop OK, gpui-spike OK 16.9 min);
  ubuntu 39.4 min (runtime 2408/12, desktop-core OK, desktop OK, gpui-spike OK 14.1 min).
Windows failure list with first message per test: wincheck2/ci/win-fail-summary.txt (run 1); logs wincheck2/ci/run*.log.

## 2026-12-15 — winbugs (Windows bug fixes after cycle 15)
Farm wincheck2 re-synced from shared 139194f9 (rsync, target/node_modules excluded). Deliverable integrator/winbugs.patch
(18 files, `git apply --check -p1` clean on shared; rebuild with wincheck2/.mkpatch-winbugs.sh). GPT review: round 1
BLOCKER (CancelIoEx through a try_clone duplicate) answered with CI evidence, 2 SHOULD-FIX fixed; round 2 SHOULD-FIX (JS
digits for the Windows inode) fixed; round 3 "integrate" (reviews/winbugs.round1.out, .round2.out, .out).
Fixes: sqlite_sessions fixtures lacked isSeeded + two tests DROP events_no_update before corrupting rows; session_fork binds
the fork writer on the host task (was in spawn_blocking: host-thread assertion); reference-startup-entry-audit.mjs parsed
inputs in the wrong realm (instanceof Object) — test now runs on every OS; fs intent test split on both separators, time-bounded
wait; hmr realpath without \\?\ (dunce), win32 fileURLToPath/pathToFileURL forms, EISDIR/ENOTDIR as libuv on Windows, NTFS
file index as ino, base_dir message; inspector cut() = shutdown + CancelIoEx on Windows (blocked recv/send never woke);
desktop-core quit test expects the idle roster (row 2).
CI on throwaway branch ci/winbugs (Windows only; desktop, gpui-spike and Linux disabled on that branch):
- 49465153964: windows 25.1 min (build 12.2, run 1.5, desktop-core 8.7): runtime 2130/49 (was 2061/89 in 49239728322),
  desktop-core 21/0 (was 20/1). All targeted tests pass. Log ci/run3-win.log, list ci/run3-win-failed.txt.
- 49468606819: windows 3.3 min, cancelled during the build (review fixes; report deadline). Not a result.
Branch ci/winbugs and its one Actions cache deleted.
Remaining Windows failures (49): ssh paths 9, permissions 9, spill 4, skill 3, agentflow 6 + user_questions 1 (thread policy,
also Linux), context 3, terminal/bash/controller 3, tool_terminal, office profile, expr, install_spec, shell_env, subagent,
sdk_cli, profile_preflight, operation_history, desktop_profile/settings 2, and schedule_activity::destination::
reuses_a_durable_reservation_and_reopens_a_dormant_session (now: host-thread assertion at sqlite_sessions/live.rs:108,
LiveSqliteSessions::create reached from spawn_blocking in the schedule area — same pattern as the session_fork fix).

## 2026-12-15 — win-rest (remaining Windows-only failures after winbugs)
Farm wincheck2 re-synced from shared a5baaaca (cycle 17), later merged with cycle 18 (47e45d24, testfix). Deliverable
integrator/winrest.patch (27 files, `git apply --check -p1` clean on shared 47e45d24; rebuild with wincheck2/.mkpatch-winrest.sh).
GPT review: round 1 two SHOULD-FIX (Windows tmpdir fallback in the test; ENOTDIR mapping only for an ancestor file), both fixed;
round 2 one SHOULD-FIX (Unix tmpdir test should mirror TMPDIR/TMP/TEMP), fixed; verdict "integrate"
(reviews/winrest.round1.out, reviews/winrest.out).
Product fixes (behave as the original on Windows): ssh-config discovery realpath in Node spelling (no \\?\); spill node_tmpdir =
permissions::sandbox::tmpdir (TEMP before TMP) and Windows recursive mkdir under a file -> ENOTDIR (MKDirpSync); expr dshHomePath via
paths::join (normalizing, win32 separators); install_spec node_resolve = paths::resolve (win32 resolve adds the current drive);
skill file realpath in Node spelling. Tests: POSIX fixtures made platform-aware (win32 join/resolve forms, drive-qualified homes,
dunce realpath, SBPL escaping, `/`-normalized file-reference query), real-shell terminal tests cfg(unix) (original skips them on
win32), skill rename-onto-root half cfg(unix) (Windows refuses to rename a watched directory), operation_history share-mode test
skips when the host does not enforce share mode 0, schedule_activity: 4 Windows-only ignores removed (pass on macOS).
CI (throwaway ci/winrest, Windows only; desktop and gpui-spike off on the branch):
- 49476359561: windows 31.8 min (build 15.0, run 2.0, desktop-core 10.7): runtime 2192/13 (was 2130/49), desktop-core 21/0.
  Remaining: agentflow 6 + user_questions 1 (fixed since in cycle 18), desktop_profile (fixed in cycle 18), operation_history
  share-mode (now skips), install_spec link case and skill summary.path (fixed after the run), sdk_cli
  an_sdk_shutdown_answers_a_pending_wait... and end_of_input_with_a_wait_in_flight... (new on Windows since cycle 17, passed in
  49465153964; not touched by this patch; macOS passes). Log ci/run5-win.log, list ci/run5-win-failed.txt.
- 49481378240 (0.2 min) and 49481730049 (0.3 min): my mistakes, dispatched on the old commit after a failed commit step, cancelled.
  They count against the 3-run cap, so the round-2 changes are not run on Windows.
Round-2 commit (never pushed, clone removed): 47e45d24 + winrest.patch + the branch-only port-ci.yml edit (ubuntu matrix row
removed, desktop and gpui-spike steps `if: false`; script wincheck2/work/ci-branch-workflow.py).
Untested on Windows (cross-check compiles them): skill/filesystem.rs realpath spelling, install_spec link test, operation_history
skip, spill ENOTDIR ancestor check (run 1 passed the spill test with the simpler round-1 mapping), spill tmpdir test
fallbacks, expr normalization assertion, cycle-18 test fixes on Windows.
Branch ci/winrest and its Actions cache (12148909477, 399 MB) deleted. Lesson: check every step's exit code before dispatch and
dispatch only after `git rev-parse origin/ci/<branch>` equals the intended commit.

## 2026-12-15 — winverify (round G; bash_local race, sdk_cli wait on Windows, CI of cycles 18-20)
Farm wincheck2 re-synced from shared 705cf60b (cycle 20, with desktop-gpui; rsync per dir, target/node_modules excluded).
Deliverable integrator/winverify.patch (3 files, `git apply --check -p1` clean on 705cf60b; rebuild with wincheck2/.mkpatch-winverify.sh,
which now also diffs desktop-gpui and .github). GPT review reviews/winverify.out: "integrate", no BLOCKER/SHOULD-FIX (one NIT: 10 s poll cap).
- bash_local: product's read_output decides the stdout/stderr separator per read, exactly as the original's readOutput
  (bash-local/src/index.ts ~342-357), so "a" + "[stderr]\nb" over two reads is original behaviour. Test made deterministic:
  waits on observed_stdout/observed_stderr, reads once, then releases "c" through a gate file (was `sleep 0.3`).
- sdk_cli (Windows-only failures since cycle 17): Requests::quiesce/settle counts a request as runnable only while its FlagWaker
  is woken; tokio::task::yield_now defers its wake to the next scheduler park, so a session/wait suspended there (the
  `await waitForTreeWork` point) read as blocked and a settle in the same tick (teardown done -> shutdown reply -> exit ->
  finish_requests) aborted it: no reply. Fix: server.rs microtask() (wakes itself immediately) in wait and initialize.
  New test settle_lets_a_request_suspended_on_a_microtask_finish; mutation (microtask = yield_now) caught, restored (cmp).
  Not reproduced end-to-end on macOS (40 loops, also with simulated slow sqlite writes): the model test shows the mechanism.
- macOS: check OK; lib 2486/0 (74 ignored) twice, no skips; desktop-core 16/0; desktop check OK; port tests 571/0; thread-policy 208.
CI on throwaway ci/winverify (runs used: 2 of 3; no secrets):
- 49486556589 (fb64861a = 705cf60b + bash_local test fix only; full workflow unmodified, cold, no caches existed):
  windows 62.8 min, cancelled at the 60-min job limit inside gpui-spike. Steps: setup ~1.5, npm/UI 0.6, runtime build 12.1,
  runtime run 1.7 (2204/1), desktop-core 8.9 (21/0), desktop check+tests 17.2 (81/0 + 13/0), desktop-gpui 11.8 (51/0 + 4/0
  headless), gpui-spike 6.8 cancelled, rust-cache save 2.4. Only failure: sdk_cli end_of_input_with_a_wait_in_flight_does_not_deadlock
  (the microtask fix was not in this commit; the shutdown variant passed this time). Log ci/run6.log, list ci/run6-win-failed.txt.
  ubuntu 55.0 min wall, "exceeded the maximum execution time of 45m0s" inside desktop check and tests (started at 13.2 min):
  setup ~3, runtime build 5.0, runtime run 1.2 FAILED, desktop-core 4.0 OK, desktop check+tests >= 31.8 then cancelled.
  The Linux job log is gone (API: BlobNotFound) and no artifact was uploaded, so the Linux runtime failures are unknown.
- 49496445206 (4a054bdf = 705cf60b + winverify.patch + branch-only workflow: gpui-spike off, desktop/desktop-gpui Linux only,
  runtime-tests.log uploaded right after the run step; script wincheck2/work/ci-branch-workflow-g2.py): both jobs refused at
  0 min, annotation "The job was not started because recent account payments have failed or your spending limit needs to be
  increased". Not a result; counts against the cap. Run 3 not dispatched (billing block; and only allowed if a fix of mine failed).
Cleanup: branch ci/winverify deleted, its one Actions cache (12152885333, 1.38 GB, Windows rust-cache) deleted (repo cache count 0),
clone wincheck2/work/ci-clone and ~/dsh-build/gpui-core/winverify-lib, winverify-probe removed. ~/dsh-build/gpui-core kept (shared).
Open: the sdk_cli fix and the bash_local test are unverified on CI; Linux runtime failures and Linux desktop/desktop-gpui are
unknown; the cold full workflow does not fit the job limits (Windows 60, Linux 45) — gpui-spike on Windows and desktop on Linux
were cut off. A next run needs the billing block lifted first.
