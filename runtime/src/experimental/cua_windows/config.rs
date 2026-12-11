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
