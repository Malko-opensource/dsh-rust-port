# Core worker: SDK server (packages/sdk/server)

Read core-common.md first; its rules apply. Your area is `sdk_server`. Your check crate is /Volumes/Backup/dsh-rust-port-checks/core-sdk-server/.

## Goal
Port packages/sdk/server/src (pinned 841f76d) faithfully, replacing runtime/src/sdk_cli/server.rs. You now OWN sdk_cli/server.rs. The spine worker no longer edits it. The rest of sdk_cli (boot, catalog, profile, js_host, output) stays the spine's.

## Known defects from Codex review spine1
Full text: /Volumes/Backup/dsh-rust-port-checks/integrator/reviews/spine1.out, section "SDK lifetime and waits".
- BLOCKER: EOF can deadlock with an in-flight session/wait.
  - serve joins every request before initiating shutdown.
  - Disposal signals shutdown, but tool and turn-stopping callbacks receive only `caller`.
  - Racing shutdown requests lack the original's shared completion task.
  - Locations: server.rs:343/263, agent_loop.rs:215/584.
- BLOCKER: session/wait can report success for disposed or failed work.
  - Revalidate SDK ownership after waking.
  - Wait for managed descendants and a stable session sequence.
  - Surface an agent failure that has no durable terminal.
  - Fix the idle notification race.
  - Locations: server.rs:231, agent_loop.rs:292. Original: server.ts:475.
- SHOULD-FIX: readiness services. The original requires `agents` and `workingDirectory`, publishes `sdkSessionActivation`, and honors the configured startup wait. The shipped `schedule` row injects sdkSessionActivation. Original: packages/sdk/server/src/index.ts:23; bundle/sdk-app/cordis.patch.yml:94.

## Verification
- Port packages/sdk/server/tests/*.spec.ts cases that are about the server itself: lifecycle, wait, shutdown, protocol and errors.
- Replay the SDK recordings with tools/original-replay.mjs.
  - Build through cargo-q.sh.
  - Copy runtime/target/debug/dsh to /Volumes/Backup/dsh-rust-port-checks/core-sdk-server/dsh.
  - Run `node tools/original-replay.mjs run --port <that> --name sdk-server snapshots/sdk` from /Volumes/Backup/dsh-rust-port.
  - The baseline is 5/48. Never lose a passing scenario.
- If you need agent-loop or host changes (e.g. passing the shutdown signal to callbacks, or a descendants API), describe them precisely to the integrator. The spine owns those files.
