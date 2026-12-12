//! `Config` of `src/index.ts`: Windows defaults over the shared CUA fields.

/// Methods the Windows helper serves (`CAPABILITIES.methods`).
pub const METHODS: &[&str] = &[
    "getCapabilities",
    "listApps",
    "findApps",
    "getApp",
    "launchApp",
    "activate",
    "show",
    "listWindows",
    "getState",
    "listActions",
    "getActionSchema",
    "performAction",
    "invoke",
    "mouseMove",
    "toggleMouse",
    "click",
    "setValue",
    "selectText",
    "typeText",
    "paste",
    "pressKey",
    "sendKeyEvent",
    "scroll",
    "drag",
    "screenshot",
];

/// Loader identity of the provider.
pub const NAME: &str = "cua-windows";
/// Services the provider injects.
pub const INJECT: &[&str] = &[
    "computerUse",
    "tools",
    "systemPrompt",
    "subprocess",
    "agents",
];

/// Resolved provider limits (milliseconds and bytes), defaults as the original schema.
#[derive(Clone, Debug, PartialEq)]
pub struct WindowsCuaConfig {
    pub require_system_input_approval: bool,
    pub helper_path: Option<String>,
    pub build_timeout_ms: u64,
    pub timeout_ms: u64,
    pub connect_timeout_ms: u64,
    pub screenshot_timeout_ms: u64,
    pub ax_timeout_ms: u64,
    pub max_app_matches: u64,
    pub max_clipboard_bytes: u64,
    pub paste_read_timeout_ms: u64,
    pub max_request_bytes: u64,
    pub drag_duration_ms: u64,
    pub max_click_hold_ms: u64,
    pub drag_steps: u64,
    pub max_response_bytes: u64,
    pub text_event_interval_ms: f64,
    pub grace_ms: u64,
    pub max_elements: u64,
    pub max_depth: u64,
    pub windows_powershell_path: String,
    pub poll_interval_ms: u64,
    pub max_diff_notifications: Option<u64>,
}

impl WindowsCuaConfig {
    /// The schema ranges of `Config` (`src/index.ts` over `CuaConfigFields`),
    /// checked before any helper launch.
    ///
    /// # Errors
    /// The first field outside its range, as `<field> must be ...`.
    pub fn validate(&self) -> Result<(), String> {
        const I32: u64 = (1 << 31) - 1;
        let ranges: [(&str, u64, u64, u64); 18] = [
            ("buildTimeoutMs", self.build_timeout_ms, 1, I32),
            ("timeoutMs", self.timeout_ms, 1, I32),
            ("connectTimeoutMs", self.connect_timeout_ms, 1, I32),
            ("screenshotTimeoutMs", self.screenshot_timeout_ms, 1, I32),
            ("axTimeoutMs", self.ax_timeout_ms, 1, I32),
            ("maxAppMatches", self.max_app_matches, 1, 1000),
            ("maxClipboardBytes", self.max_clipboard_bytes, 1024, I32),
            ("pasteReadTimeoutMs", self.paste_read_timeout_ms, 1, I32),
            ("maxRequestBytes", self.max_request_bytes, 1024, I32),
            ("dragDurationMs", self.drag_duration_ms, 1, 5000),
            ("maxClickHoldMs", self.max_click_hold_ms, 0, I32),
            ("dragSteps", self.drag_steps, 1, 240),
            ("maxResponseBytes", self.max_response_bytes, 1024, I32),
            ("graceMs", self.grace_ms, 1, I32),
            ("maxElements", self.max_elements, 1, 10_000),
            ("maxDepth", self.max_depth, 1, 100),
            ("pollIntervalMs", self.poll_interval_ms, 1, I32),
            (
                "maxDiffNotifications",
                self.max_diff_notifications.unwrap_or(1),
                1,
                I32,
            ),
        ];
        for (name, value, min, max) in ranges {
            if value < min || value > max {
                return Err(format!("{name} must be between {min} and {max}"));
            }
        }
        if !(0.0..=1000.0).contains(&self.text_event_interval_ms) {
            return Err("textEventIntervalMs must be between 0 and 1000".into());
        }
        if self.windows_powershell_path.is_empty() {
            return Err("windowsPowerShellPath must not be empty".into());
        }
        if let Some(path) = &self.helper_path {
            if !std::path::Path::new(path).is_absolute() {
                return Err("Windows CUA helperPath must be absolute".into());
            }
        }
        Ok(())
    }
}

impl Default for WindowsCuaConfig {
    fn default() -> Self {
        Self {
            require_system_input_approval: true,
            helper_path: None,
            build_timeout_ms: 300_000,
            timeout_ms: 60_000,
            connect_timeout_ms: 600_000,
            screenshot_timeout_ms: 60_000,
            ax_timeout_ms: 60_000,
            max_app_matches: 20,
            max_clipboard_bytes: 32 * 1024 * 1024,
            paste_read_timeout_ms: 60_000,
            max_request_bytes: 1024 * 1024,
            drag_duration_ms: 400,
            max_click_hold_ms: 5000,
            drag_steps: 20,
            max_response_bytes: 32 * 1024 * 1024,
            text_event_interval_ms: 0.0,
            grace_ms: 60_000,
            max_elements: 2000,
            max_depth: 25,
            windows_powershell_path: "powershell.exe".into(),
            poll_interval_ms: 25,
            max_diff_notifications: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_the_schema_ranges() {
        assert_eq!(WindowsCuaConfig::default().validate(), Ok(()));
        let zero = WindowsCuaConfig {
            connect_timeout_ms: 0,
            ..WindowsCuaConfig::default()
        };
        assert_eq!(
            zero.validate().unwrap_err(),
            "connectTimeoutMs must be between 1 and 2147483647"
        );
        let big = WindowsCuaConfig {
            max_response_bytes: 1 << 31,
            ..WindowsCuaConfig::default()
        };
        assert!(big.validate().is_err());
        let nan = WindowsCuaConfig {
            text_event_interval_ms: f64::NAN,
            ..WindowsCuaConfig::default()
        };
        assert!(nan.validate().is_err());
        let diff = WindowsCuaConfig {
            max_diff_notifications: Some(0),
            ..WindowsCuaConfig::default()
        };
        assert!(diff.validate().is_err());
        let relative = WindowsCuaConfig {
            helper_path: Some("bin/h.exe".into()),
            ..WindowsCuaConfig::default()
        };
        assert_eq!(
            relative.validate().unwrap_err(),
            "Windows CUA helperPath must be absolute"
        );
    }
}
