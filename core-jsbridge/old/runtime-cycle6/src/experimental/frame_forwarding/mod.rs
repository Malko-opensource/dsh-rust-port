//! Port of `packages/experimental/frame-forwarding` (Host values only).
//!
//! The package hands frames from native producer processes to the Electron
//! renderer through a C++ receiver addon (`native/`) and Desktop's
//! shared-texture service. The Tauri desktop has neither, so the channel
//! owner (`src/host/forwarder.ts`), the addon bindings (`src/host/native.ts`)
//! and the renderer half (`src/client/**`) are not ported. Ported: the
//! receiver limits and window budget (`src/config.ts`), the renderer viewport
//! validation (`src/host/validation.ts`) and the wire values
//! (`src/types.ts`) a future presenter would speak.

pub mod config;
pub mod types;
pub mod validation;
