//! Port of `packages/experimental/cua` (shared Computer Use host, partial).
//!
//! Ported: the native error shape (`NativeError` of `src/native-client.ts`),
//! the screenshot/relative coordinate mapping (`src/coordinates.ts`) and the
//! JSONL wire of the per-Agent native helper connection (framing, byte
//! limits, reply/diagnostic parsing and the single-active-request rule of
//! `NativeClient`). Not ported: the zod request/result schemas
//! (`src/protocol.ts`, `src/native-schema.ts`), the object API and PTC
//! program composition (`api.ts`, `bridge.ts`, `tool-registration.ts`,
//! `index.ts`), application consent and the permission store
//! (`application-access.ts`, `access.ts`, `permission-store.ts`), held-input
//! tracking, system-input approval, guidance text and the client UI.

pub mod coordinates;
pub mod native_error;
pub mod native_wire;
