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
