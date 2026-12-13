//! Port of `packages/experimental/webworker-runtime` (runtime leaves only).
//!
//! The original is a browser-only host: an in-memory VFS, a JavaScript
//! module transform and CommonJS loader, Node builtin shims, a postMessage
//! tunnel and a Web Worker shell. None of that has a place in the Rust
//! desktop runtime, which runs no JavaScript plugin tree. What is shared with
//! the packer and meaningful outside a browser is ported here: the image
//! layout contract (`src/image-layout.ts`, `src/storage/paths.ts`), the image
//! manifest validator (`src/image-manifest.ts`) and the ustar codec
//! (`src/storage/tar.ts`).

pub mod image_layout;
pub mod image_manifest;
pub mod tar;
