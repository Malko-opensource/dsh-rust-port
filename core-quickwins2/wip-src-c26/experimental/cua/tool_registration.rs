//! `src/tool-registration.ts`, data part: the `cua_run_code` registration data,
//! the raw-tool prompt section text, the program environment initializer, the
//! per-Agent mode choice and `fixedScreenshotTarget`. Installing the tools
//! (per-Agent scopes, the dedicated persistent PTC runtime, `ctx.cuaPrograms`)
//! is host integration; this module only supplies what those registrations carry.

use crate::raster::long_edge_dimensions;

/// The persistent program tool's name.
pub const CUA_RUN_CODE_NAME: &str = "cua_run_code";

/// `programDescription`.
pub const PROGRAM_DESCRIPTION: &str = "Run a TypeScript program to observe and operate desktop applications. The global cua object is ready to use; retain application and window objects across calls. Call other session tools directly outside cua_run_code. Use inspect(...values) to display selected text and images.";

/// The prompt section's retirement text.
pub const PROMPT_RETIREMENT: &str = "The CUA instructions no longer apply.";

/// The system-prompt order key the section uses (`getSectionOrder('TOOL_COMPUTER_USE')`).
pub const PROMPT_ORDER_KEY: &str = "TOOL_COMPUTER_USE";

/// `JSON.stringify` of a URL string.
fn quoted(url: &str) -> String {
    serde_json::to_string(url).expect("string")
}

/// The raw-tool section text. `runtime` is `Some(retainsState)` when a PTC runtime is mounted.
pub fn raw_prompt_text(guidance: &str, runtime: Option<bool>, ptc_bridge_url: &str) -> String {
    let Some(retains_state) = runtime else {
        return guidance.to_owned();
    };
    let usage = if retains_state {
        "In persistent PTC, use the host-provided bridge initialization once and retain the returned objects; cua comes from that bridge and is not a preinstalled global."
    } else {
        "If using per-call PTC, include the bridge initialization at the start of every program before using cua; variables and objects do not persist between calls."
    };
    let kind = if retains_state {
        "Persistent"
    } else {
        "Per-call"
    };
    format!(
        "{guidance}\n\n{usage}\n\n{kind} PTC initialization:\n\n```ts\nvar {{ connectCua }} = await import({});\nvar cua = connectCua(() => tools.cua);\n```",
        quoted(ptc_bridge_url)
    )
}

/// The dedicated runtime's environment initializer source.
pub fn program_environment_initializer(program_bridge_url: &str) -> String {
    format!(
        "globalThis.cua = (await import({})).connectCua(() => tools.cua);",
        quoted(program_bridge_url)
    )
}

/// Which registration an Agent receives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolMode {
    /// The native `cua` tool with the raw prompt section.
    Raw,
    /// `cua_run_code` with the program guidance.
    Program,
}

/// `config.agentPreset`: `false` registers raw CUA for every Agent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AgentPreset {
    Disabled,
    Named(String),
}

/// `modeOf`: raw for Agents on the configured preset (or everyone when disabled), program otherwise.
/// `composed` is the Agent's composed preset, `None` without a preset registry.
pub fn mode_of(config: &AgentPreset, composed: Option<&str>) -> ToolMode {
    match config {
        AgentPreset::Disabled => ToolMode::Raw,
        AgentPreset::Named(name) if composed == Some(name.as_str()) => ToolMode::Raw,
        AgentPreset::Named(_) => ToolMode::Program,
    }
}

/// `ImageRequestTarget` from `fixedScreenshotTarget`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenshotRequestTarget {
    pub width: f64,
    pub height: f64,
    pub max_image_bytes: f64,
    pub image_target_bytes: f64,
}

/// `fixedScreenshotTarget(configured, image)`.
pub fn fixed_screenshot_target(
    long_edge: f64,
    max_bytes: f64,
    image_width: f64,
    image_height: f64,
) -> ScreenshotRequestTarget {
    let size = long_edge_dimensions(image_width, image_height, long_edge);
    ScreenshotRequestTarget {
        width: size.width,
        height: size.height,
        max_image_bytes: max_bytes,
        image_target_bytes: max_bytes,
    }
}

/// `CuaPrograms.release` failure text when both the environment and input cleanup fail.
pub fn release_failure_message(environment: &str, cleanup: &str) -> String {
    format!("Environment release failed: {environment}. Held-input cleanup failed: {cleanup}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_prompt_text_modes_and_targets() {
        assert_eq!(raw_prompt_text("G", None, "file:///b.js"), "G");
        assert_eq!(
            raw_prompt_text("G", Some(false), "file:///b.js"),
            "G\n\nIf using per-call PTC, include the bridge initialization at the start of every program before using cua; variables and objects do not persist between calls.\n\nPer-call PTC initialization:\n\n```ts\nvar { connectCua } = await import(\"file:///b.js\");\nvar cua = connectCua(() => tools.cua);\n```"
        );
        assert!(raw_prompt_text("G", Some(true), "u").contains("Persistent PTC initialization:"));
        assert_eq!(
            program_environment_initializer("file:///x/bridge.ts"),
            "globalThis.cua = (await import(\"file:///x/bridge.ts\")).connectCua(() => tools.cua);"
        );
        let ptc = AgentPreset::Named("ptc".into());
        assert_eq!(mode_of(&ptc, Some("ptc")), ToolMode::Raw);
        assert_eq!(mode_of(&ptc, None), ToolMode::Program);
        assert_eq!(mode_of(&AgentPreset::Disabled, None), ToolMode::Raw);
        let target = fixed_screenshot_target(1000.0, 4096.0, 2000.0, 1001.0);
        assert_eq!(
            (target.width, target.height, target.image_target_bytes),
            (1000.0, 501.0, 4096.0)
        );
    }
}
