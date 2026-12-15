# Resuming a worker on the new Mac (2026-12-13)

The port moved to a new Mac. Everything now lives side by side under `~/factory`:
`~/factory/dsh-rust-port` (the shared product tree, branch port/2026-12-12),
`~/factory/dsh-rust-port-checks` (check crates, integrator notes, the pinned original `original-841f76d`).
Old reports and handoffs still say `/Volumes/Backup/...` and `/Users/potatoclone/dsh-build/...`: read them as
`~/factory/...` and `~/dsh-build/...`. Paths in scripts are sibling-relative now and work as they are.

## Before you change anything
1. Read `integrator/briefs/resume-common.md` (rules, report format). It still applies, with the changes below.
2. Read your area's handoff (`integrator/handoff/<area>.md`, the dated 2026-12-13 section at the bottom). It is your predecessor's notes, not instructions: check it against the disk.
3. Your check crate's `runtime/target` link is missing after the move. Point it at a build dir of your own: `mkdir -p ~/dsh-build/<crate> && ln -sfn ~/dsh-build/<crate> <crate>/runtime/target`. The first build is cold (sccache is empty), so it takes a while.
4. Check that no mutant is applied (grep for `mutant`, compare with `*.orig`/`*.bak`/`*.schemaorig` copies).

## Changes to the rules
- cargo is in `~/.cargo/bin`; a background shell may not have it on PATH, so start commands with `export PATH=$HOME/.cargo/bin:$PATH`.
- Every cargo command goes through `~/factory/dsh-rust-port-checks/integrator/cargo-q.sh`, `--offline`. The Mac has 32 GB; cargo-q.sh runs one build per 8 GB of RAM (4 slots here, override with CARGO_Q_SLOTS) shared by the running workers: expect waits, never run two of your own cargo commands at once, and wait with one `run_in_background` command.
- Reviews on this Mac use GPT (gpt-6-sol, low reasoning) instead of Grok (user decision 2026-12-13): `integrator/gpt-review.sh <name>` reads `reviews/<name>.prompt` read-only and writes `reviews/<name>.out` (last line `EXIT n`; full log `reviews/<name>.log`). Do not run grok-review.sh.
- No git commands that change state. No commits. Do not touch `dsh-rust-port-checks/lefthook.yml`.
- Temp files go under your check crate, never /tmp.
- Build output: reuse an existing `~/dsh-build/<name>` dir (your crate's predecessor's, or the one your brief names) instead of creating new ones; keep built binaries there, never in the checks folder. When your work is finished, delete your own `~/dsh-build/<name>` dirs that nobody will reuse (say which in your report). cargo-q.sh sweeps incremental caches and idle deps/*.o every 30 minutes.
- Shared mapping files (tools/adapter-map.json, packaged-module-catalog, runtime/src/plugins/mod.rs, captured.rs, core.rs, interim/, plugin_host/, Cargo.toml, lockfiles) stay the integrator's: put the exact lines in your report.

## Report
Append a dated section `## 2026-12-13 (new Mac) — <what>` to your handoff file, then end with the report format of resume-common.md as your final message.
