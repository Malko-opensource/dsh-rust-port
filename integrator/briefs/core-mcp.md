# Core worker: MCP (packages/mcp/*)

Read core-common.md first; its rules apply. Your area is `mcp`. Your check crate is /Volumes/Backup/dsh-rust-port-checks/core-mcp/. Your files go under runtime/src/plugins/mcp/.

## Why
No Rust port of the MCP family exists yet, and adapter-map has no rows for it.

## Scope (original at /Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/mcp, pinned 841f76d)
Do them in this order:
- mcp/mcp-client (3,630 lines, 26 spec files): the client itself. It covers transports (stdio and HTTP/SSE, whatever the original has), the JSON-RPC protocol, the initialize handshake, tools, prompts and resources, notifications, reconnection and errors.
- mcp/mcp-manager (854 lines, 5 specs): server config, lifecycle, and tool exposure into the tools registry.
- mcp/mcp-resources (224 lines) and mcp/mcp-account (559 lines).

## How
1. Read the packages and their specs first. Grep runtime/src for existing MCP pieces (plugin_config_catalog.rs, host_faces.rs, captured.rs).
2. Read plugin_host/ (Context, Fiber, events, registries) and plugins/agent_loop.rs.
   - Stdio servers need a child process. Reuse the shell worker's subprocess design (runtime/src/plugins/shell/subprocess.rs in /Volumes/Backup/dsh-rust-port-checks/core-shell): owned process range, drain and kill ladder. Don't write a third process layer.
   - If you need a shared subprocess API, ask the integrator.
3. Send the integrator a short plan before writing code. Include:
   - package → files
   - the host APIs you need that don't exist yet, with exact signatures
   - which specs you will replay
   - which crates you need. Only already-vendored crates are allowed (check Cargo.lock); ask before adding any.
4. Port each package's spec cases as Rust tests, using Node-recorded expected values where outcomes are data.
   - Use a real stdio MCP test server in the tests. Write a tiny one yourself, or use the original's fixtures.
   - Mutation-check the key tests.
5. Report the registration lines, the adapter-map entries, the SDK specs expected to move, known differences and anything blocked.
