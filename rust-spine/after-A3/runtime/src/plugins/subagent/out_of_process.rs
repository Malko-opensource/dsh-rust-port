//! Helpers for providers whose child runs outside this process
//! (packages/subagent/subagent/src/out-of-process.ts).
//!
//! subagent-dsh-sdk (the out-of-process provider) is not ported: blocked on a
//! Rust sdk-client plus a piped-stdin spawn (deferred by the integrator).
use super::error::{SubagentError, SubagentErrorCode};
use super::types::{StopReason, SubagentResult};
use std::future::Future;

const MAX_SUBAGENT_DIAGNOSTIC_BYTES: usize = 4_096;
const DIAGNOSTIC_TRUNCATION_SUFFIX: &str = "\n[diagnostic truncated]";

/// Bound a diagnostic to 4 KiB of UTF-8 on a character boundary.
pub fn limit_subagent_diagnostic(diagnostic: &str) -> String {
    let bytes = diagnostic.as_bytes();
    if bytes.len() <= MAX_SUBAGENT_DIAGNOSTIC_BYTES {
        return diagnostic.to_owned();
    }
    let mut prefix = MAX_SUBAGENT_DIAGNOSTIC_BYTES - DIAGNOSTIC_TRUNCATION_SUFFIX.len();
    while bytes[prefix] & 0b1100_0000 == 0b1000_0000 {
        prefix -= 1;
    }
    format!("{}{DIAGNOSTIC_TRUNCATION_SUFFIX}", &diagnostic[..prefix])
}

fn normalize(mut result: SubagentResult) -> SubagentResult {
    if let Some(diagnostic) = &result.diagnostic {
        result.diagnostic = Some(limit_subagent_diagnostic(diagnostic));
    }
    result
}

/// `assertPositiveFinite(prefix, name, value)`.
pub fn assert_positive_finite(prefix: &str, name: &str, value: f64) -> Result<(), String> {
    if !value.is_finite() || value <= 0.0 {
        return Err(format!("{prefix}: {name} must be a positive finite number"));
    }
    Ok(())
}

fn is_enterable_directory(path: &str) -> bool {
    let Ok(meta) = std::fs::metadata(path) else { return false };
    meta.is_dir() && executable(path)
}

/// `accessSync(path, X_OK)`.
#[cfg(unix)]
fn executable(path: &str) -> bool {
    use std::os::unix::ffi::OsStrExt;
    extern "C" {
        fn access(path: *const std::os::raw::c_char, mode: i32) -> i32;
    }
    let Ok(c_path) = std::ffi::CString::new(std::ffi::OsStr::new(path).as_bytes()) else {
        return false;
    };
    // SAFETY: `c_path` is a valid NUL-terminated string for the call; 1 is X_OK.
    unsafe { access(c_path.as_ptr(), 1) == 0 }
}

/// `accessSync(path, X_OK)`: Node checks existence only on Windows.
#[cfg(not(unix))]
fn executable(_path: &str) -> bool {
    true
}

/// `assertUsableCwd(prefix, label, cwd)`: an absolute, enterable directory.
pub fn assert_usable_cwd(prefix: &str, label: &str, cwd: &str) -> Result<String, SubagentError> {
    if !std::path::Path::new(cwd).is_absolute() {
        return Err(SubagentError::new(
            format!("{prefix}: {label} must be an absolute path: {cwd}"),
            SubagentErrorCode::InvalidCwd,
        ));
    }
    if !is_enterable_directory(cwd) {
        return Err(SubagentError::new(
            format!("{prefix}: {label} is not an accessible directory: {cwd}"),
            SubagentErrorCode::InvalidCwd,
        ));
    }
    Ok(cwd.to_owned())
}

/// The parts of one out-of-process run's settlement (`RunResultSettlement`);
/// removing the abort listener is the caller's `finally`.
pub struct RunResultSettlement<'a> {
    pub collect_output: &'a (dyn Fn() -> Vec<serde_json::Value> + Send + Sync),
    pub collect_diagnostic: Option<&'a (dyn Fn() -> Option<String> + Send + Sync)>,
    pub cancelled: &'a (dyn Fn() -> bool + Send + Sync),
    pub on_error: Option<&'a (dyn Fn(&str, StopReason) + Send + Sync)>,
}

/// `settleRunResult(parts)`: the attempt's result, `aborted` after a
/// cancellation, or a flattened `error` carrying the collected diagnostic.
pub async fn settle_run_result<F>(attempt: F, parts: RunResultSettlement<'_>) -> SubagentResult
where
    F: Future<Output = Result<SubagentResult, String>>,
{
    match attempt.await {
        Ok(result) => {
            if (parts.cancelled)() {
                SubagentResult::new((parts.collect_output)(), StopReason::Aborted)
            } else {
                normalize(result)
            }
        }
        Err(error) => {
            if (parts.cancelled)() {
                return SubagentResult::new((parts.collect_output)(), StopReason::Aborted);
            }
            if let Some(on_error) = parts.on_error {
                // The diagnostic sink cannot reject the run result.
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    on_error(&error, StopReason::Error)
                }));
            }
            let diagnostic = parts
                .collect_diagnostic
                .and_then(|collect| collect())
                .map(|text| limit_subagent_diagnostic(&text));
            SubagentResult {
                output: (parts.collect_output)(),
                structured: None,
                diagnostic,
                stop_reason: StopReason::Error,
            }
        }
    }
}
