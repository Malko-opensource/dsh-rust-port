pub const DEFAULT_BUTTON: usize = 1;
pub const CANCEL_BUTTON: usize = 0;
pub const LEGACY_WORKSPACE: &str = "packages:\u{a}  - .\u{a}\u{a}nodeLinker: hoisted\u{a}autoInstallPeers: false\u{a}strictDepBuilds: true\u{a}allowBuilds:\u{a}  node-pty: true\u{a}  koffi: true\u{a}  fs-ext: true\u{a}  \"@deepseek-ai/dsh-subprocess-local\": true\u{a}  '@google/genai': false\u{a}  protobufjs: false\u{a}  node-addon-require-builtin: false\u{a}";
pub const CURRENT_WORKSPACE: &str = "packages:\u{a}  - .\u{a}\u{a}nodeLinker: hoisted\u{a}autoInstallPeers: false\u{a}";
pub const BACKUP_SEPARATOR: &str = ".bak-";
pub const REPORT_PREFIX: &str = "crash-";
pub const REPORT_PATTERN: &str = "^crash-[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}-[0-9]{2}-[0-9]{2}-[0-9]{3}Z-(?:host|web-boot|renderer|main)\\.log$";
pub const ADDRESS_PATTERN: &str = "(?-u:\\blisten EADDRINUSE\\b)";
pub const CRASH_REPORT_WAIT_MS: usize = 1000;
pub const DETAIL_BUDGET: usize = 1200;
pub const DETAIL_TAIL_LINES: usize = 8;
pub const CRASH_REPORTS_RETAINED: usize = 10;
pub const RENDERER_CONSOLE_MAX_BYTES: usize = 65536;
pub const ERROR_SECTION_MAX_CHARS: usize = 262144;
pub(super) fn buttons(m: &'static super::DesktopMessages, address:bool) -> Vec<(&'static str,super::Action)> {
use super::Action; if address {vec![(m.exitApplication,Action::Exit),(m.restartApplication,Action::Restart)]} else {vec![(m.exitApplication,Action::Exit),(m.restartApplication,Action::Restart),(m.disableThirdPartyPlugins,Action::Disable)]}
}
