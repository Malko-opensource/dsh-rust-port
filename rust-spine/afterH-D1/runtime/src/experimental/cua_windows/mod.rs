//! Port of `packages/experimental/cua-windows` (Host side of the Windows
//! Computer Use provider).
//!
//! The C# helper (`native/`, `dsh-cua-windows.exe`) stays a native payload
//! that this runtime launches; it is not rewritten. Ported here: Host and
//! architecture resolution, helper path resolution, WSL helper retention
//! (`src/windows-host.ts`, `src/native-build.ts`), the configuration table
//! (`src/index.ts`), and the helper lifecycle protocol of
//! `src/native-runtime.ts`: `--serve` launch with the runtime key, readiness
//! frame validation, the per-Agent pipe `hello` handshake, and the
//! `{"type":"closed"}` cleanup acknowledgement. The pipe connection itself is
//! `#[cfg(windows)]`. Not ported: `dotnet publish` source builds, the WSL
//! `--bridge` stdio transport and PowerShell probe (`prepareWsl`), the
//! exception-log tail, and the guidance text (needs cua's COMMON_GUIDANCE).

pub mod config;
pub mod host;
pub mod runtime;
