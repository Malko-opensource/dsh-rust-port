//! Provider-owned retry policy and the durable coordinates of one chain.
use crate::{
    deepseek_messages::ProviderFailure, sqlite_sessions::SessionEventInput, wire::WireText,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration;

const DEFAULT_MAX_RETRIES: u64 = 5;
const DEFAULT_INITIAL_DELAY_MS: f64 = 500.0;
const DEFAULT_MAX_DELAY_MS: f64 = 10_000.0;
const DEFAULT_JITTER_RATIO: f64 = 0.1;
const DEFAULT_RETRYABLE_CODES: &[&str] = &[
    "EMPTY_RESPONSE",
    "INVALID_TOOL_ARGUMENTS",
    "RATE_LIMIT",
    "SERVER",
    "TIMEOUT",
    "TRANSPORT",
];
const MAX_TIMER_DELAY_MS: f64 =
    crate::scalar_declarations::port_time_source_dde61db91d08::C_MAX_TIMER_DELAY_MS;

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct BackoffConfig {
    initial_delay_ms: Option<f64>,
    max_delay_ms: Option<f64>,
    jitter_ratio: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PolicyConfig {
    mode: Mode,
    max_retries: Option<Value>,
    retryable_codes: Option<Value>,
    backoff: Option<BackoffConfig>,
}

#[derive(Clone, Copy, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Mode {
    Normal,
    Always,
}

pub(crate) struct Policy {
    mode: Mode,
    max_retries: Option<u64>,
    codes: Vec<String>,
    initial: f64,
    maximum: f64,
    jitter: f64,
    key: String,
}

impl Policy {
    pub(crate) fn resolve(config: Option<Value>) -> Result<Self, String> {
        let config: PolicyConfig = config
            .map(serde_json::from_value)
            .transpose()
            .map_err(|error| format!("llm-deepseek: retryPolicy: {error}"))?
            .unwrap_or(PolicyConfig {
                mode: Mode::Normal,
                max_retries: None,
                retryable_codes: None,
                backoff: None,
            });
        let backoff = config.backoff.unwrap_or_default();
        let initial = backoff.initial_delay_ms.unwrap_or(DEFAULT_INITIAL_DELAY_MS);
        let maximum = backoff.max_delay_ms.unwrap_or(DEFAULT_MAX_DELAY_MS);
        let jitter = backoff.jitter_ratio.unwrap_or(DEFAULT_JITTER_RATIO);
        for (name, value) in [("initialDelayMs", initial), ("maxDelayMs", maximum)] {
            if !value.is_finite() || value <= 0.0 || value > MAX_TIMER_DELAY_MS {
                return Err(format!(
                    "llm-deepseek: retryPolicy.backoff.{name} must be a positive finite number no greater than {MAX_TIMER_DELAY_MS}"
                ));
            }
        }
        if initial > maximum {
            return Err("llm-deepseek: retryPolicy.backoff.initialDelayMs must be less than or equal to maxDelayMs".into());
        }
        if !jitter.is_finite() || !(0.0..=1.0).contains(&jitter) {
            return Err(
                "llm-deepseek: retryPolicy.backoff.jitterRatio must be between 0 and 1".into(),
            );
        }
        let number = crate::scalar_ops::number_text;
        let timing = format!("{},{},{}", number(initial), number(maximum), number(jitter));
        let (max_retries, codes, key) = if config.mode == Mode::Normal {
            let max = config.max_retries.as_ref().map(|max| {
                max.as_f64().and_then(crate::session_files::format_count)
                    .ok_or("llm-deepseek: retryPolicy.maxRetries must be a non-negative safe integer")
            }).transpose()?.unwrap_or(DEFAULT_MAX_RETRIES);
            let mut codes = config.retryable_codes.map(serde_json::from_value::<Vec<String>>)
                .transpose().map_err(|_| "llm-deepseek: retryPolicy.retryableCodes must contain only non-empty strings")?
                .unwrap_or_else(|| DEFAULT_RETRYABLE_CODES.iter().map(|code| (*code).to_owned()).collect());
            if codes.is_empty() || codes.iter().any(String::is_empty) {
                return Err("llm-deepseek: retryPolicy.retryableCodes must contain at least one non-empty string".into());
            }
            codes.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
            if codes.windows(2).any(|pair| pair[0] == pair[1]) {
                return Err(
                    "llm-deepseek: retryPolicy.retryableCodes must not contain duplicates".into(),
                );
            }
            let names = serde_json::to_string(&codes).map_err(|error| error.to_string())?;
            let key = format!("[\"normal\",{max},{names},{timing}]");
            (Some(max), codes, key)
        } else {
            (None, Vec::new(), format!("[\"always\",{timing}]"))
        };
        Ok(Self {
            mode: config.mode,
            max_retries,
            codes,
            initial,
            maximum,
            jitter,
            key,
        })
    }

    /// The resolved policy object (`ResolvedRetryPolicy`): `mode`, then
    /// `maxRetries` and `retryableCodes` in normal mode, then the backoff.
    pub(crate) fn to_json(&self) -> Value {
        let mut out = serde_json::Map::new();
        out.insert(
            "mode".into(),
            serde_json::to_value(self.mode).unwrap_or_default(),
        );
        if let Some(max) = self.max_retries {
            out.insert("maxRetries".into(), max.into());
            out.insert("retryableCodes".into(), self.codes.clone().into());
        }
        let number =
            |value: f64| serde_json::Number::from_f64(value).map_or(Value::Null, Value::Number);
        out.insert("initialDelayMs".into(), number(self.initial));
        out.insert("maxDelayMs".into(), number(self.maximum));
        out.insert("jitterRatio".into(), number(self.jitter));
        Value::Object(out)
    }

    pub(crate) fn always(&self) -> bool {
        self.mode == Mode::Always
    }

    fn delay(
        &self,
        failure: &ProviderFailure,
        retry: u64,
        sample: impl FnOnce() -> f64,
    ) -> Option<f64> {
        if self.mode == Mode::Normal
            && (retry > self.max_retries.unwrap_or(0) || !self.codes.contains(&failure.code))
        {
            return None;
        }
        if let Some(delay) = failure
            .provider_retry_after_ms
            .filter(|delay| delay.is_finite() && *delay > 0.0)
        {
            if delay <= self.maximum {
                return Some(delay);
            }
            if self.mode == Mode::Normal {
                return None;
            }
        }
        let exponent = (retry - 1).min(1024) as i32;
        let exponential = (self.initial * 2.0_f64.powi(exponent)).min(self.maximum);
        let jitter = 1.0 - self.jitter + 2.0 * self.jitter * sample();
        Some((exponential * jitter).min(self.maximum))
    }
}

fn sample() -> f64 {
    let random = uuid::Uuid::new_v4();
    let mut bits = [0; 8];
    // The first six UUIDv4 bytes contain only random bits.
    bits[2..].copy_from_slice(&random.as_bytes()[..6]);
    u64::from_be_bytes(bits) as f64 / (1u64 << 48) as f64
}

#[derive(Default)]
pub(crate) struct Chain {
    attempt: u64,
    id: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Start {
    retry_id: String,
    turn: u64,
    step: u64,
    retry: u64,
}

impl Chain {
    pub(crate) fn schedule(
        &mut self,
        policy: &Policy,
        provider: &WireText,
        (turn, step): (u64, u64),
        failure: &ProviderFailure,
    ) -> Result<Option<(SessionEventInput, Start, Duration)>, String> {
        let retry = self.attempt.checked_add(1).ok_or("Retry count overflow")?;
        let Some(delay_ms) = policy.delay(failure, retry, sample) else {
            return Ok(None);
        };
        let retry_id = self
            .id
            .get_or_insert_with(|| uuid::Uuid::new_v4().to_string())
            .clone();
        let start = Start {
            retry_id,
            turn,
            step,
            retry,
        };
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Schedule<'a> {
            #[serde(flatten)]
            start: &'a Start,
            provider: &'a WireText,
            mode: Mode,
            policy_key: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            max_retries: Option<u64>,
            delay_ms: f64,
            failure: &'a ProviderFailure,
        }
        let record = SessionEventInput::from_payload(
            "llm/retry".into(),
            &Schedule {
                start: &start,
                provider,
                mode: policy.mode,
                policy_key: &policy.key,
                max_retries: policy.max_retries,
                delay_ms,
                failure,
            },
        )?;
        self.attempt = retry;
        // Node's setTimeout truncates fractional milliseconds and replaces values below one.
        let wait = Duration::from_millis((delay_ms as u64).max(1));
        Ok(Some((record, start, wait)))
    }
}
