//! Port of `@deepseek-ai/dsh-api-terminal-controller` (packages/api/terminal-controller): Session-owned interactive
//! terminals with shell discovery, screen recovery and typed Remote control. The Client halves (`src/client/**`) are
//! UI and stay with the UI worker.
//!
//! Ported: `types.ts`, `shells.ts`, `stream.ts`, `retention.ts`, `screen.ts`, `agent.ts`, `terminal.ts`
//! (`terminal`), `index.ts` (`controller`, `config`) and the Remote wire mapping (`remote`); `emulator` is the part of
//! @xterm/headless and @xterm/addon-serialize that `terminal.ts` uses.
pub mod agent;
pub mod config;
pub mod controller;
pub mod emulator;
pub mod graphemes;
pub mod remote;
pub mod retention;
pub mod screen;
pub mod shells;
pub mod stream;
pub mod terminal;
pub mod types;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod controller_tests;
