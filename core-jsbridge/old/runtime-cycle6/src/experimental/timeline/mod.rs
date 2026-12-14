//! Port of `packages/experimental/timeline` (runtime half): records and their zod-identical
//! validation, task edits, the session projection, checkpoints, controls, guidance, reminders,
//! delegation rules and the command and RPC request readers. Host registration (tools, command,
//! channel, projection, prompt sections, guards, report hook) is listed in the port report.

pub mod checkpoint;
pub mod command;
pub mod config;
pub mod controls;
pub mod defaults;
pub mod delegation;
pub mod error;
pub mod guidance;
pub mod js_number;
pub mod json;
pub mod periods;
pub mod policy;
pub mod projection;
pub mod prompt;
pub mod protocol;
pub mod receipts;
pub mod records;
pub mod reminders;
pub mod reports;
pub mod storage;
pub mod summary;
pub mod tasks;
pub mod tools;
pub mod zod;

use crate::scalar_ops::{max as scalar_max, min as scalar_min, number_text};

#[cfg(test)]
mod core_tests;
#[cfg(test)]
mod tests;
