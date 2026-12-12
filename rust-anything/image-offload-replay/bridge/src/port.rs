//! The Rust port of `src/compare.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `selectImageIndexes` (`src/compare.ts:3`).
pub fn select_image_indexes(message_json: String, count: f64) -> Result<String, String> {
    let _ = (&message_json, &count);
    unimplemented!("port `selectImageIndexes` from src/compare.ts")
}
