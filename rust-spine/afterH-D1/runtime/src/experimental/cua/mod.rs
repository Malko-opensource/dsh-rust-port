//! Port of `packages/experimental/cua` (shared Computer Use host, partial).
//!
//! Ported: the native error shape and JSONL connection (`native-client.ts`:
//! framing, limits, deadlines, cancellation, cleanup requests, latched
//! failures), screenshot/relative coordinates, a zod-4 subset (`schema`) with
//! zod's issue paths and English messages, the request/result schemas
//! (`protocol.ts`) and native admission tables (`native-schema.ts`), the
//! object facade (`api.ts`/`bridge.ts`, synchronous dispatch), guidance and
//! approval locales, system-input approval, application identity matching,
//! the permission state and store (process-local, or profile domain storage
//! through host-supplied storage and lock traits), application consent
//! (`application-access.ts`: saved and session decisions, refusal without an
//! answerer, dispatch rechecked under the application lease), the held-input
//! schema, reminders and the unconfirmed-cleanup gate, and the `cua_run_code`
//! registration data.
//!
//! `access.ts` keeps permission parsing, icon targets and the serialized
//! control; the `cuaAccess` remote registration and its PTC configuration
//! methods are host glue.
//!
//! Not ported (host integration): `index.ts` provider composition, the remote
//! service registration, held-input owner middleware, PTC
//! runtime installation, `native-build.ts`, and the client UI (`src/client/**`).

pub mod abort;
pub mod access;
pub mod api;
pub mod application_access;
pub mod application_identity;
pub mod coordinates;
pub mod guidance;
pub mod held_inputs;
pub mod locales;
pub mod native_error;
pub mod native_schema;
pub mod native_wire;
pub mod permission_store;
pub mod protocol;
pub mod schema;
pub mod system_input;
pub mod tool_registration;
