//! The Rust port of `src/switches.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `errnoCode` (`src/switches.ts:9`).
pub fn errno_code(win32_code: f64) -> Result<String, String> {
    let _ = &win32_code;
    unimplemented!("port `errnoCode` from src/switches.ts")
}

/// Port of `sdkFailureCategory` (`src/switches.ts:30`).
pub fn sdk_failure_category(subtype: String) -> Result<String, String> {
    let _ = &subtype;
    unimplemented!("port `sdkFailureCategory` from src/switches.ts")
}
