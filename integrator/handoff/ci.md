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
