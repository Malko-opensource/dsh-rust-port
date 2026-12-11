//! Port of `packages/experimental/timeline` (runtime half): the pure policy and period rules.
//! The plugin itself (task tools, projection, storage, reports, reminders, guidance, delegation)
//! is not ported yet; see the port report for what remains.

pub mod js_number;
pub mod periods;
pub mod policy;

use crate::scalar_ops::{max as scalar_max, min as scalar_min, number_text};

#[cfg(test)]
mod tests;
