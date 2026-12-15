//! `shells.ts`: shell selection and executable verification through the target execution provider.
use super::types::TerminalShell;
use crate::plugin_host::BoxFuture;

/// Which platform family the execution environment runs (`SubprocessTerminalEnvironment.platform`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Posix,
    Windows,
}

/// `subprocess.terminalEnvironment()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellEnvironment {
    pub platform: Platform,
    pub default_shell: Option<String>,
}

/// A provider failure: its error `name` (`SubprocessExecutableNotFoundError` marks a missing executable) and message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderError {
    pub name: String,
    pub message: String,
}

pub const EXECUTABLE_NOT_FOUND: &str = "SubprocessExecutableNotFoundError";

/// The two provider reads shell selection needs.
pub trait ShellProvider: Send + Sync {
    fn terminal_environment(&self) -> BoxFuture<'_, Result<ShellEnvironment, ProviderError>>;
    /// `resolveExecutable(path, undefined, signal)`: the verified absolute path.
    fn resolve_executable<'a>(
        &'a self,
        path: &'a str,
    ) -> BoxFuture<'a, Result<String, ProviderError>>;
}

/// `resolveShell`: the configured profile or the environment's default, with its path verified.
pub async fn resolve_shell(
    provider: &dyn ShellProvider,
    configured: Option<&TerminalShell>,
) -> Result<TerminalShell, ProviderError> {
    let shell =
        match configured {
            Some(shell) => shell.clone(),
            None => {
                let environment = provider.terminal_environment().await?;
                profile(environment.default_shell.as_deref().unwrap_or(
                    match environment.platform {
                        Platform::Windows => "cmd.exe",
                        Platform::Posix => "/bin/sh",
                    },
                ))
            }
        };
    let path = provider.resolve_executable(&shell.path).await?;
    Ok(TerminalShell { path, ..shell })
}

/// The default profile of an executable: `cmd` takes no arguments, PowerShell `-NoLogo`, others `-i`.
pub fn profile(path: &str) -> TerminalShell {
    let kind = shell_kind(path);
    let args: Vec<String> = match kind.as_str() {
        "cmd" => Vec::new(),
        "pwsh" | "powershell" => vec!["-NoLogo".into()],
        _ => vec!["-i".into()],
    };
    TerminalShell {
        path: path.into(),
        name: executable_name(path).into(),
        args,
    }
}

/// `findShell`: the first shell whose executable name matches, ignoring letter case and `.exe`.
pub fn find_shell<'a>(shells: &'a [TerminalShell], name: &str) -> Option<&'a TerminalShell> {
    let kind = shell_kind(name);
    shells.iter().find(|shell| shell_kind(&shell.path) == kind)
}

fn executable_name(path: &str) -> &str {
    let cut = match (path.rfind('/'), path.rfind('\\')) {
        (None, None) => 0,
        (a, b) => a.max(b).unwrap() + 1,
    };
    &path[cut..]
}

/// `toLowerCase()` (Rust's full mapping, final sigma included, as V8's) then strip one trailing `.exe`.
fn shell_kind(path: &str) -> String {
    let lower = executable_name(path).to_lowercase();
    lower
        .strip_suffix(".exe")
        .map(str::to_owned)
        .unwrap_or(lower)
}

/// `discoverShells`: verified candidates after the configured or default shell, one per executable name. Every
/// candidate is probed, as the original's `Promise.all` starts them all; the first failure in candidate order other
/// than a missing executable rejects.
pub async fn discover_shells(
    provider: &dyn ShellProvider,
    configured: Option<&TerminalShell>,
    candidates: &[String],
) -> Result<Vec<TerminalShell>, ProviderError> {
    let preferred = resolve_shell(provider, configured).await?;
    let mut found = Vec::with_capacity(candidates.len());
    for candidate in candidates {
        found.push(
            match resolve_shell(provider, Some(&profile(candidate))).await {
                Ok(shell) => Ok(Some(shell)),
                Err(error) if error.name == EXECUTABLE_NOT_FOUND => Ok(None),
                Err(error) => Err(error),
            },
        );
    }
    let mut shells: Vec<TerminalShell> = vec![preferred];
    for result in found {
        if let Some(shell) = result? {
            if !shells
                .iter()
                .any(|known| shell_kind(&known.path) == shell_kind(&shell.path))
            {
                shells.push(shell);
            }
        }
    }
    Ok(shells)
}
