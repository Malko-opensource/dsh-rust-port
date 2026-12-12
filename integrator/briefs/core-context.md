# Core worker: context, skills and spill (packages/{spill,context,skill}/*)

Read core-common.md first; its rules apply. Your areas are `spill`, `context` and `skill`. Your check crate is /Volumes/Backup/dsh-rust-port-checks/core-context/. Your files go under runtime/src/plugins/{spill,context,skill}/.

## Why
None of these has a Rust port, and adapter-map has no rows for them. spill is a dependency of other workers: fs search and shell output currently say "could not be saved" because there is no spillStore.

## Scope (original at /Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages, pinned 841f76d)
Do them in this order:
1. spill: spill (138 lines), spill-policy (346 lines, 5 specs), spill-local (727 lines). Export the spillStore service API early and tell the integrator its exact signatures, so the fs and shell workers can switch to it.
2. context:
   - time-context (359 lines, 5 specs)
   - file-reference (112 lines) and file-reference-local (523 lines)
   - session-reference (1,012 lines)
   - agent-instructions (2,114 lines): AGENTS.md and CLAUDE.md-style instruction loading
   - harness-dev-context (173 lines) and tmux-context (272 lines)
3. skill:
   - skill (902 lines) and skill-filesystem (1,064 lines)
   - tool-skill (453 lines)
   - tool-workspace-dependencies (388 lines)
   - skill-office (139 lines, 11 specs)

## How
1. Read the packages and their specs first. Grep runtime/src for existing pieces (file_address.rs, documents.rs, home_paths.rs, captured.rs, plugin_config_catalog.rs).
2. Read plugin_host/ (Context, Fiber, events, registries) and plugins/agent_loop.rs.
   - System prompt sections and the working directory service already exist (registries::working_directory).
   - The fs worker's port is at runtime/src/plugins/fs; reuse its path and schema helpers rather than duplicating them.
3. Send the integrator a short plan before writing code. Include:
   - package → files
   - the host APIs you need that don't exist yet, with exact signatures
   - which specs you will replay
4. Port each package's spec cases as Rust tests, using Node-recorded expected values where outcomes are data. Mutation-check the key tests.
5. Report the registration lines, the adapter-map entries, the SDK specs expected to move, known differences and anything blocked.
