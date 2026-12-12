//! The Rust port of `src/delay.ts`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `nextDelay` (`src/delay.ts:2`).
pub fn next_delay(interval: f64, backoff: f64, jitter: f64, failures: f64, sample: f64) -> Result<f64, String> {
    let _ = (&interval, &backoff, &jitter, &failures, &sample);
    unimplemented!("port `nextDelay` from src/delay.ts")
}
