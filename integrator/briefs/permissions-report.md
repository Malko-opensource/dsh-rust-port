Permissions worker, final report: perm1 fixes plus the windows-acl, sandbox-local and user-questions ports.

**Status.** All permissions tests pass on macOS: 166 passed, 0 failed, 4 ignored. The Windows code type-checks for x86_64-pc-windows-msvc with no errors and no warnings, but it has never run on Windows. The perm1 report and the shared refresh were already sent to you.

**Test command.** From /Volumes/Backup/dsh-rust-port-checks/core-permissions/runtime:
`PATH=/opt/homebrew/bin:$HOME/.cargo/bin:$PATH CARGO_TARGET_DIR=/Volumes/Backup/dsh-rust-port-checks/core-permissions/target TMPDIR=/Volumes/Backup/dsh-rust-port-checks/core-permissions/tmp /Volumes/Backup/dsh-rust-port-checks/integrator/cargo-q.sh test --lib --offline permissions::`
Log: core-permissions/test10.log.

| Area | Passed |
|---|---|
| Core (approval, policy, presets, sandbox seam) | 65 |
| windows_acl | 15 |
| sandbox_local | 33 |
| user_questions | 53 |

The 4 ignored tests wait on spine work:
- `a_resumed_auto_session_is_admitted_or_refused`: needs AgentCreated dispatched on Agents::resume.
- `presets_pin_agents_that_were_live_before_they_mounted`: needs Agents::list.
- 2 observer-panic tests: need spine1 #7.

**Windows check.** A whole-crate `check --target x86_64-pc-windows-msvc` can't work on this Mac: the C build scripts for libsqlite3-sys, zstd-sys and aws-lc-sys fail (win1.log). So I built a harness crate at core-permissions/wincheck-acl:
- It includes windows_acl/mod.rs by `#[path]`, so win32.rs, windows_impl and the windows runner all compile for Windows.
- It also holds verbatim copies of the permissions path helpers, `js_trim`, and sandbox_local's `cfg(windows)` Native wrapper.
- Only the host types (Context, Skills) are stubs.
- Command: `cargo-q.sh check --lib --offline --target x86_64-pc-windows-msvc`. Result: exit 0, 0 warnings (win3.log).

What is unverified without Windows:
- None of the Win32 code has run: token creation, ACL edits, job objects, pipes, CreateProcessAsUserW.
- The Windows-only test code is not type-checked: the `cfg(windows)` parts of windows_acl/tests.rs and the runner tests.
- The real AclWriteGrant path has not run. On macOS the windows-acl rung runs against a fake ACL backend.
- The AclSkill registration that sandbox-local mounts on win32 has not run.

**Mutation checks.** Every mutation was caught by the expected test(s), and all files are restored.

| Mutation | Caught by |
|---|---|
| Drop the exact-live-instance check in user_questions | `only_the_exact_live_agent_may_ask` |
| Never release a claimed reply at turn/end | both claimed-reply tests |
| Ignore claims when arming the timed-wait timer | `a_claimed_wait_outlives_its_deadline_until_the_last_claim_leaves` |
| Change the sandbox-local cleanup-failure message | 2 acl-grants tests |
| Break CommandLineToArgvW quote escaping | `arguments_quote_for_command_line_to_argv` |

One path is covered by neither the port's tests nor the original specs: a new claim arriving past the deadline while another claim is held. The code matches timed-wait.ts:47.

**A real bug the tests caught.** Session writers store inbox `start`, `removedCount` and `turn` as floats (`0.0`). The user-questions inbox replay read them as integers, so a removed reply still looked queued. A `js_count` helper now accepts both forms. It is also used for `inheritedEventCount` on restore.

**Files.** All under core-permissions/runtime/src/plugins/permissions/:
- windows_acl/: abi, acl_bytes, command_line, error, mod, path_boundary, runner, skill, win32, workspace_sid, tests, plus the assets folder (the .ps1 verbatim).
- sandbox_local/: mod, profiles, tests.
- user_questions/: mod, projection, timed_wait, types, tests.
- working_directory.rs, plus edits to mod.rs, sandbox.rs, sandbox_policy.rs and user_approval.rs.

**Shared tree.** As the coordinator asked, I refreshed the 7 core files and working_directory.rs. The shared mod.rs omits the 3 new modules. windows_acl, sandbox_local and user_questions are NOT in the shared tree yet. The sandbox contract signatures the shell worker uses are unchanged.

I briefly overlaid a patched experimental/environment/js_value.rs in my check crate while the shared file was broken (02:41 to 02:49). That overlay is removed; the check crate symlinks the shared file again.

**Registration lines, once review passes:**
1. Copy the three folders into shared `plugins/permissions/`.
2. In `permissions/mod.rs`, add `pub mod sandbox_local; pub mod user_questions; pub mod windows_acl;`.
3. In `plugin()`, add `sandbox_local::PACKAGE => Some(sandbox_local::plugin())` and `user_questions::PACKAGE => Some(user_questions::plugin())`.
4. Binary main (not mine to edit): if `argv[1] == windows_acl::runner::RUNNER_FLAG`, call `std::process::exit(windows_acl::runner::main(argv[2..].to_vec()))` before anything else.
5. Packages: `@deepseek-ai/dsh-sandbox-local` provides "sandbox" and "sandboxLocal". `@deepseek-ai/dsh-user-questions` provides "userQuestions". user-questions needs a "sessionProjections" provider (`SessionProjections`), and no plugin provides one by that name yet. Without it, `answer()` returns false, as in the original.

**SDK specs expected to move fail→pass**, all ported from the original's tests:
- sandbox-windows-acl, the platform-neutral parts of: acl, workspace-sid, path-boundary, runner, acl-skill, diagnose-script, control, plus the failure-path specs where they don't need Win32. The Win32-only spec cases (`skipIf` non-win32) stay unrun here.
- sandbox-local: local.spec.ts, acl-grants.spec.ts, and provider-chain.spec.ts.
- user-questions: projection.spec.ts, timed-wait.spec.ts, user-questions.spec.ts.
- Not ported: the e2e specs (bwrap, landlock, seatbelt, packed-install) and packed-workspace-closure.

**Known differences (need your OK):**
- **Landlock launcher not ported.** Its path comes from config `landlockLauncher` or env `DSH_LANDLOCK_RUN`; without one the rung is unusable (fails closed).
- **Hidden runner mode.** The ACL runner is a hidden mode of the shipped binary, not `node runner.js`.
- **IO error causes** are rebuilt in Node's code/message shape. The exact message text can differ.
- **QuestionError** models thrown non-Error values with a `kind` field (Harness, Error, Value).
- **attachWait** returns a channel that yields one remaining-ms frame, not an async iterator.
- **Inbox checks** for user questions replay the committed `agent/inbox/spliced` log instead of reading the live inbox arrays.
- **steer** is inject plus wake on the live Agent. Tests replace it through a `steer_hook` test seam, as the original specs stub `agent.steer`.
- **No Typert remote path.**
- **AbortError in confine** is a SandboxError-shaped error.
- **Unscoped answerers.** An ask with no agent reaches every answerer, agent-scoped ones included. This is the host/Cordis behaviour; my original test assumed otherwise and was corrected.

**Blocked on the spine:** Agents::list, AgentCreated on resume, pump panic containment, a fallible TextProvider, and a named "sessionProjections" provider. The interim WorkingDirectoryRead provider doesn't follow workspace moves.

**Suggested adapter-map entries.** I can't edit tools/adapter-map.json. Track runtime, coverage partial where Win32 hasn't run:
- `packages/sandbox/sandbox-windows-acl/src/*` → `runtime/src/plugins/permissions/windows_acl/*`
- `packages/sandbox/sandbox-local/src/{index,profiles}.ts` → `.../sandbox_local/{mod,profiles}.rs`
- `packages/interaction/user-questions/src/{index,projection,timed-wait,types}.ts` → `.../user_questions/{mod,projection,timed_wait,types}.rs`