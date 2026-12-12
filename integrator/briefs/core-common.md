# Core runtime worker: common rules (integrator brief)

Project: port of the DSH agent harness to Rust.
- Port: /Volumes/Backup/dsh-rust-port (Rust runtime in runtime/, edition 2021).
- Original, pinned at 841f76d: /Volumes/Backup/dsh-rust-port-checks/original-841f76d.
- Goal: the port matches the original's observable behaviour and guarantees, NOT more. Anything beyond the original is a recorded known difference, and adding one needs the integrator's OK.

Architecture, already in place (owned by the "spine" worker; do NOT edit these files):
- runtime/src/plugin_host/: the cordis-like Context, Fiber, events, loader, `!!js` expr, and registries (tools, commands, systemPrompt, skills, llm). Read mod.rs and the context.rs/fiber.rs docs first.
- runtime/src/plugins/: mod.rs (the NativeCatalog), core.rs, agent_loop.rs, captured.rs (tool shapes still captured), interim/ (narrowed interim ports), llm_replay.rs and session_persistence_jsonl.rs.
- runtime/src/sdk_cli/: the `dsh --profile` SDK front door.
- Each original package becomes one Plugin whose `apply` registers ONLY through the host API (ctx.provide, the registries, ctx.on), exactly as the package's TS apply does.

Your files:
- New modules under runtime/src/plugins/<your_area>/. Do NOT edit plugins/mod.rs, interim/, captured.rs, core.rs, agent_loop.rs or plugin_host/.
- When a package is ready, send the integrator the exact registration lines: the `mod` line and the native() chain entry, plus which interim or captured entry it replaces. The integrator and the spine apply them.
- If you need a host API that doesn't exist, ask the integrator. Don't widen plugin_host yourself.
- Reuse existing product modules in runtime/src where they already port a piece (grep first). Examples: read_tool, patch_tool, fs_patch, read_image, session_files, session_title, sqlite_sessions, local_jobs, job_output_*, settings_form, step_request, runtime_context, js_text (UTF-16 strings), leaf_modules/js_ops and js_data.

Build discipline:
- The shared crate is used by about 10 workers. Never leave it broken.
- Do mid-edit work in your own check crate at /Volumes/Backup/dsh-rust-port-checks/core-<your_area>/. It includes your modules and the shared lib via #[path] or a path dependency.
- Add your `mod` to the shared crate only after it compiles there.
- Run EVERY cargo command through the machine-wide queue: `/Volumes/Backup/dsh-rust-port-checks/integrator/cargo-q.sh <cargo args>` (same working directory as cargo). One cargo command at a time. Offline only (`--offline`), using cached crates; no new crates without asking. No `timeout` command (macOS); use a perl alarm if needed.
- Temp files go under /Volumes/Backup/dsh-rust-port-checks/core-<your_area>/, never /tmp.

Verification, against the original only:
1. Port each package's own spec cases (packages/<group>/<pkg>/tests/*.spec.ts). Run the ORIGINAL spec in Node to record expected values where the outcome is data, then assert the same in Rust tests. Mutation-check the key tests.
2. End to end: the SDK recordings, via tools/original-replay.mjs against the spine binary (the spine worker knows the command; the integrator will run it after registration). Name which SDK specs your packages should move from fail to pass: packages/sdk/server/tests/*.spec.ts.
- No commits, branches or stashes. No edits to tools/, package.json, lockfiles, tools/adapter-map.json or app/. Report adapter-map entries in your report (original path → port path, scope).

Final report, in plain English: what was ported (package → files), test counts with the commands used, the registration lines, the SDK specs expected to change, known differences (each with a reason), and anything blocked.
