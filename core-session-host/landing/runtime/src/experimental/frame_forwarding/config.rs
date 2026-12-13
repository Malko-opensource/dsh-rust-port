//! `src/config.ts`: receiver limits and the window allocation budget.

/// `maxBytes`: `auto` or an explicit byte count (at least 4096).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaxBytes {
    Auto,
    Bytes(u64),
}

/// Validated receiver limits; `Default` is the schema's defaults.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameForwardingConfig {
    /// 3..=16, default 3.
    pub max_frames: u32,
    pub max_bytes: MaxBytes,
    /// 1..=2_147_483_646, default 10000.
    pub request_timeout_ms: u64,
    /// 1..=65536, default 128.
    pub max_pending_requests: u32,
    /// 1..=4096, default 256.
    pub max_queued_events: u32,
}

impl FrameForwardingConfig {
    /// The ranges of `Config` (`src/config.ts`), checked before the Host service starts.
    ///
    /// # Errors
    /// The first field outside its range, as `<field> must be ...`.
    pub fn validate(&self) -> Result<(), String> {
        let ranges: [(&str, u64, u64, u64); 4] = [
            ("maxFrames", u64::from(self.max_frames), 3, 16),
            (
                "requestTimeoutMs",
                self.request_timeout_ms,
                1,
                2_147_483_646,
            ),
            (
                "maxPendingRequests",
                u64::from(self.max_pending_requests),
                1,
                65_536,
            ),
            (
                "maxQueuedEvents",
                u64::from(self.max_queued_events),
                1,
                4096,
            ),
        ];
        for (name, value, min, max) in ranges {
            if value < min || value > max {
                return Err(format!("{name} must be between {min} and {max}"));
            }
        }
        if let MaxBytes::Bytes(bytes) = self.max_bytes {
            if bytes < 4096 {
                return Err("maxBytes must be auto or at least 4096".into());
            }
        }
        Ok(())
    }
}

impl Default for FrameForwardingConfig {
    fn default() -> Self {
        Self {
            max_frames: 3,
            max_bytes: MaxBytes::Auto,
            request_timeout_ms: 10_000,
            max_pending_requests: 128,
            max_queued_events: 256,
        }
    }
}

/// The longest presentation deadline Desktop's native sink accepts.
pub const MAX_PRESENTATION_TIMEOUT_MS: u64 = 30_000;

/// `windowBudget`: `auto` is half of physical memory and at least 256 MiB;
/// no budget exceeds physical memory.
pub fn window_budget(max_bytes: MaxBytes, physical_memory: f64) -> f64 {
    let requested = match max_bytes {
        MaxBytes::Auto => {
            crate::scalar_ops::max(&[256.0 * 1024.0 * 1024.0, (physical_memory / 2.0).floor()])
        }
        MaxBytes::Bytes(bytes) => bytes as f64,
    };
    crate::scalar_ops::min(&[requested, physical_memory])
}

/// `presentationTimeoutMs` of the forwarder.
pub fn presentation_timeout_ms(request_timeout_ms: u64) -> u64 {
    request_timeout_ms.min(MAX_PRESENTATION_TIMEOUT_MS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budgets_follow_physical_memory() {
        const MIB: f64 = 1024.0 * 1024.0;
        assert_eq!(window_budget(MaxBytes::Auto, 16384.0 * MIB), 8192.0 * MIB);
        assert_eq!(window_budget(MaxBytes::Auto, 300.0 * MIB), 256.0 * MIB);
        assert_eq!(window_budget(MaxBytes::Auto, 100.0 * MIB), 100.0 * MIB);
        assert_eq!(window_budget(MaxBytes::Bytes(4096), 100.0 * MIB), 4096.0);
        assert_eq!(
            window_budget(MaxBytes::Bytes(1 << 40), 100.0 * MIB),
            100.0 * MIB
        );
        assert_eq!(window_budget(MaxBytes::Auto, 1001.0), 1001.0);
        assert_eq!(presentation_timeout_ms(60_000), 30_000);
    }

    #[test]
    fn validates_the_schema_ranges() {
        assert_eq!(FrameForwardingConfig::default().validate(), Ok(()));
        for (config, message) in [
            (
                FrameForwardingConfig {
                    max_frames: 2,
                    ..Default::default()
                },
                "maxFrames must be between 3 and 16",
            ),
            (
                FrameForwardingConfig {
                    request_timeout_ms: 0,
                    ..Default::default()
                },
                "requestTimeoutMs must be between 1 and 2147483646",
            ),
            (
                FrameForwardingConfig {
                    max_pending_requests: 65_537,
                    ..Default::default()
                },
                "maxPendingRequests must be between 1 and 65536",
            ),
            (
                FrameForwardingConfig {
                    max_queued_events: 0,
                    ..Default::default()
                },
                "maxQueuedEvents must be between 1 and 4096",
            ),
            (
                FrameForwardingConfig {
                    max_bytes: MaxBytes::Bytes(4095),
                    ..Default::default()
                },
                "maxBytes must be auto or at least 4096",
            ),
        ] {
            assert_eq!(config.validate().unwrap_err(), message);
        }
    }
}
