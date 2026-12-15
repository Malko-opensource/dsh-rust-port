// Generated from crash-report.ts. Native component names identify this build.
use super::CrashReport;
pub(super) const INSPECT_DEPTH: usize = 6;
#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CrashSource { Host, WebBoot, Renderer, Main }
impl CrashSource {
    pub fn name(self) -> &'static str {
        match self { Self::Host => "host", Self::WebBoot => "web-boot", Self::Renderer => "renderer", Self::Main => "main" }
    }
}
#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CrashPhase { Startup, Running }
impl CrashPhase {
    pub fn name(self) -> &'static str {
        match self { Self::Startup => "startup", Self::Running => "running" }
    }
}
pub(super) fn render(input: &CrashReport, iso: &str, error: &str) -> String {
    let header = [format!("time: {}", iso),
        format!("source: {}", input.source.name()),
        format!("phase: {}", input.phase.name()),
        format!("app: {} {}", input.app.name, input.app.version),
        format!("platform: {} {}", input.app.platform, input.app.arch),
        format!("shell: {}", input.app.shell),
        format!("runtime: {}", input.app.runtime),
        format!("locale: {}", input.app.locale),
        format!("shell pid: {}", input.app.pid)].join("\n");
    let console = if input.renderer_console.is_empty() { "(no error-level renderer console output was captured)".to_owned() } else { input.renderer_console.join("\n") };
    let mut lines: Vec<&str> = Vec::new();
    lines.push(&header);
    lines.push("");
    lines.push("--- error ---");
    lines.push(error);
    lines.push("");
    if let Some(host) = input.host_diagnostic {
        lines.push("--- host diagnostic (as reported by the Host process) ---");
        lines.push(host);
        lines.push("");
    }
    lines.push("--- renderer console (error level, oldest first) ---");
    lines.push(&console);
    if input.operation_history_planned {
        lines.push("");
        lines.push("--- auxiliary diagnostics ---");
        lines.push("Operation history is best effort. Without its completion marker below, it is unavailable or incomplete.");
        lines.push("Recent operations are context only. Missing records do not establish that no changes occurred.");
    }
    lines.push("");
    lines.join("\n")
}
