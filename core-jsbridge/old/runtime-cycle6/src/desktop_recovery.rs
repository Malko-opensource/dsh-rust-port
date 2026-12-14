//! Windows startup recovery, including profile repair before any plugin is loaded.
use crate::{
    desktop_locale::DesktopMessages,
    desktop_ownership::{with_profile_lock, DesktopPaths},
    wire::{WireMap, WireText},
    wire_json::WireJson,
};
use chrono::Utc;
use regex::Regex;
use serde_json::value::{to_raw_value, RawValue};
use std::{
    fs,
    io,
    path::{Path, PathBuf},
    sync::LazyLock,
};

#[path = "desktop_recovery_contract.rs"]
mod contract;
pub use contract::{CANCEL_BUTTON, CRASH_REPORT_WAIT_MS, DEFAULT_BUTTON};

pub(crate) fn migrate_workspace(dir: &Path) -> Result<(), String> {
    let path = dir.join("pnpm-workspace.yaml");
    if !path.exists() {
        return Ok(());
    }
    let bytes = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    if String::from_utf8_lossy(&bytes).replace("\r\n", "\n") == contract::LEGACY_WORKSPACE {
        fs::write(&path, contract::CURRENT_WORKSPACE)
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

type Object = WireMap<Box<RawValue>>;
fn spread(value: Option<&Box<RawValue>>) -> Result<Object, String> {
    let mut result = Object::default();
    let Some(raw) = value else { return Ok(result) };
    match raw.get().as_bytes()[0] {
        b'{' => return serde_json::from_str(raw.get()).map_err(|e| e.to_string()),
        b'[' => {
            let array: Vec<Box<RawValue>> =
                serde_json::from_str(raw.get()).map_err(|e| e.to_string())?;
            for (idx, item) in array.into_iter().enumerate() {
                result.insert(idx.to_string().as_str().into(), item);
            }
        }
        b'"' => {
            let text: WireText = serde_json::from_str(raw.get()).map_err(|e| e.to_string())?;
            for (idx, unit) in text.0.into_iter().enumerate() {
                result.insert(
                    idx.to_string().as_str().into(),
                    to_raw_value(&WireText(vec![unit])).map_err(|e| e.to_string())?,
                );
            }
        }
        _ => {}
    }
    Ok(result)
}
pub fn sanitize_profile(
    bin: &str,
    dir: &Path,
    bundles: &[String],
    timestamp: i64,
) -> Result<Option<PathBuf>, String> {
    let package = dir.join("package.json");
    let manifest = if package.exists() {
        let bytes = fs::read(&package).map_err(|e| {
            format!(
                "{bin}: failed to read profile manifest {}: {e}",
                package.display()
            )
        })?;
        let parsed: WireJson =
            serde_json::from_str(&String::from_utf8_lossy(&bytes)).map_err(|e| e.to_string())?;
        if parsed.root().keys().is_none() {
            return Err(format!(
                "{bin}: profile manifest {} must hold a JSON object",
                package.display()
            ));
        }
        let raw = to_raw_value(&parsed).map_err(|e| e.to_string())?;
        Some(serde_json::from_str::<Object>(raw.get()).map_err(|e| e.to_string())?)
    } else {
        None
    };
    let patch_name = crate::dump_contracts::PROFILE_PATCH_FILENAME;
    let base = format!("{patch_name}{}{timestamp}", contract::BACKUP_SEPARATOR);
    let mut backup = dir.join(&base);
    let mut ordinal = 0;
    while backup.exists() {
        ordinal += 1;
        backup = dir.join(format!("{base}-{ordinal}"));
    }
    let saved = match fs::rename(dir.join(patch_name), &backup) {
        Ok(()) => Some(backup),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e.to_string()),
    };
    if let Some(mut root) = manifest {
        let mut dsh = spread(root.get(&"dsh".encode_utf16().collect::<Vec<_>>()))?;
        let mut profile = spread(dsh.get(&"profile".encode_utf16().collect::<Vec<_>>()))?;
        profile.insert(
            "bundles".into(),
            to_raw_value(bundles).map_err(|e| e.to_string())?,
        );
        dsh.insert(
            "profile".into(),
            to_raw_value(&profile).map_err(|e| e.to_string())?,
        );
        root.insert("dsh".into(), to_raw_value(&dsh).map_err(|e| e.to_string())?);
        fs::write(&package, crate::wire_json::pretty_object(&root))
            .map_err(|e| format!("{}: {e}", package.display()))?;
    }
    Ok(saved)
}
pub fn disable_desktop_plugins(home: &Path) -> Result<Option<PathBuf>, String> {
    let paths = DesktopPaths::from_home(home);
    with_profile_lock(&paths, || {
        let bundles =
            &crate::package_resources::official_bundles().profile_templates["web"].bundles;
        // Desktop owns the canonical profile lock. The CLI's in-place manifest
        // writers also take the manifest lock, in the same order as startup.
        crate::atomic_write::with_file_lock(
            &paths.profile.join("package.json"),
            Default::default(),
            || {
                sanitize_profile(
                    "dsh",
                    &paths.profile,
                    bundles,
                    Utc::now().timestamp_millis(),
                )
            },
        )
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Report {
    Pending,
    Failed,
    Ready(PathBuf),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum Action {
    Exit,
    Restart,
    Disable,
    Reveal,
}
pub struct Dialog {
    pub title: &'static str,
    pub message: &'static str,
    pub detail: String,
    pub buttons: Vec<(&'static str, Action)>,
}

fn detail_tail(error: &str, advice: &str, report: &str, notice: &str) -> String {
    let normalized = error
        .replace("\r\n", "\n")
        .replace(['\r', '\u{2028}', '\u{2029}'], "\n");
    let lines: Vec<_> = normalized
        .split('\n')
        .rev()
        .take(contract::DETAIL_TAIL_LINES)
        .collect();
    let tail: Vec<u16> = lines
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join("\n")
        .encode_utf16()
        .collect();
    let reserved = advice.encode_utf16().count()
        + report.encode_utf16().count()
        + notice.encode_utf16().count()
        + 1;
    let index = match contract::DETAIL_BUDGET.cmp(&reserved) {
        std::cmp::Ordering::Greater => tail
            .len()
            .saturating_sub(contract::DETAIL_BUDGET - reserved),
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Less => (reserved - contract::DETAIL_BUDGET).min(tail.len()),
    };
    let mut shortened = &tail[index..];
    if shortened
        .first()
        .is_some_and(|u| (0xdc00..=0xdfff).contains(u))
    {
        shortened = &shortened[1..];
    }
    let short = String::from_utf16_lossy(shortened);
    if short == error {
        format!("{error}{report}{advice}")
    } else {
        format!("{notice}\n{short}{report}{advice}")
    }
}

pub fn dialog(
    error: &str,
    m: &'static DesktopMessages,
    message: &'static str,
    state: &Report,
) -> Dialog {
    static ADDRESS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(contract::ADDRESS_PATTERN).expect("source address diagnostic"));
    let line = match state {
        Report::Pending => m.reportPending.to_owned(),
        Report::Failed => m.reportUnavailable.to_owned(),
        Report::Ready(path) => m.reportWrittenTo.replace("{path}", &path.to_string_lossy()),
    };
    let report = format!("\n{line}");
    let address = ADDRESS.is_match(error);
    let mut buttons = contract::buttons(m, address);
    let detail = if address {
        format!("{}{report}", m.startupAddressInUse)
    } else {
        detail_tail(
            error,
            &format!("\n\n{}", m.startupReinstallAdvice),
            &report,
            m.diagnosticTruncated,
        )
    };
    if !matches!(state, Report::Failed) {
        buttons.push((m.getDiagnosticReport, Action::Reveal));
    }
    Dialog {
        title: m.startupFailed,
        message,
        detail,
        buttons,
    }
}

pub fn prune_reports(dir: &Path) -> io::Result<()> {
    prune_reports_to(dir, contract::CRASH_REPORTS_RETAINED)
}

pub fn prune_reports_to(dir: &Path, retained: usize) -> io::Result<()> {
    static NAME: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(contract::REPORT_PATTERN).expect("source crash file syntax"));
    let entries = match fs::read_dir(dir) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        other => other?,
    };
    let mut names = Vec::new();
    for entry in entries {
        let name = entry?.file_name();
        if name.to_str().is_some_and(|s| NAME.is_match(s)) {
            names.push(name);
        }
    }
    names.sort();
    for name in &names[..names.len().saturating_sub(retained)] {
        if let Err(e) = fs::remove_file(dir.join(name)) {
            eprintln!("dsh desktop: stale crash report could not be removed: {e}");
        }
    }
    Ok(())
}

mod crash;
pub use crash::{inspect_native_error, CrashApp, CrashPhase, CrashReport, CrashSource, RendererConsoleTail};

pub fn write_startup_report(dir: &Path, name: &str, version: &str, locale: &str, error: &str) -> io::Result<PathBuf> {
    let platform = match std::env::consts::OS { "windows" => "win32", "macos" => "darwin", other => other };
    let arch = match std::env::consts::ARCH { "x86_64" => "x64", "aarch64" => "arm64", "x86" => "ia32", other => other };
    CrashReport {
        time: Utc::now(), source: CrashSource::Main, phase: CrashPhase::Startup, error, host_diagnostic: None,
        renderer_console: &[], operation_history_planned: false,
        app: CrashApp { name, version, locale, platform, arch, shell: "Tauri", runtime: "Rust", pid: std::process::id() },
    }.write(dir)
}
