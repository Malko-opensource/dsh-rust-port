//! Port of `packages/experimental/webworker-packer` (pure pack decisions).
//!
//! The packer builds the browser preview's VFS image. Ported: the rule tables
//! (`src/rules.ts`), a picomatch-compatible matcher for them and for npm
//! `files` lists, and the pure decisions of `src/pack.ts` (package names from
//! entry rows, profile patch paths, debugger naming, shebang drops,
//! declaration-only exports, lazy page-chunk selection, overlay mounts and the
//! uncompressed overlay archive). Not ported: the reachability sweep (it runs
//! the JavaScript module transform of webworker-runtime), the Node-style
//! dependency walk over the disk, gzip framing (needs a direct `flate2`
//! dependency) and the repository/CLI adapters (`repository.ts`, `preview.ts`,
//! `bin.ts`).

pub mod glob;
pub mod pack;
pub mod rules;
