//! The Rust port of `packages/util/home-paths/src/index.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `canonicalizeWatchPath` (`packages/util/home-paths/src/index.ts:42`).
pub async fn canonicalize_watch_path(path: String) -> Result<String, String> {
    let _ = &path;
    unimplemented!("port `canonicalizeWatchPath` from packages/util/home-paths/src/index.ts")
}

/// Port of `defaultDshHome` (`packages/util/home-paths/src/index.ts:70`).
pub fn default_dsh_home() -> Result<String, String> {
    unimplemented!("port `defaultDshHome` from packages/util/home-paths/src/index.ts")
}

/// Port of `defaultAgentsHome` (`packages/util/home-paths/src/index.ts:78`).
pub fn default_agents_home() -> Result<String, String> {
    unimplemented!("port `defaultAgentsHome` from packages/util/home-paths/src/index.ts")
}

/// Port of `expandHomePath` (`packages/util/home-paths/src/index.ts:87`).
pub fn expand_home_path(path: String) -> Result<String, String> {
    let _ = &path;
    unimplemented!("port `expandHomePath` from packages/util/home-paths/src/index.ts")
}

/// Port of `dshHomeDisplay` (`packages/util/home-paths/src/index.ts:224`).
pub fn dsh_home_display(resolved_home: String) -> Result<String, String> {
    let _ = &resolved_home;
    unimplemented!("port `dshHomeDisplay` from packages/util/home-paths/src/index.ts")
}

/// Port of `agentsHomeDisplay` (`packages/util/home-paths/src/index.ts:236`).
pub fn agents_home_display(resolved_home: String) -> Result<String, String> {
    let _ = &resolved_home;
    unimplemented!("port `agentsHomeDisplay` from packages/util/home-paths/src/index.ts")
}
