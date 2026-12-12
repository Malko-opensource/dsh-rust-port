//! `src/windows-host.ts` and `src/native-build.ts`: where the helper runs and
//! which payload it is.

use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::experimental::cua::native_error::NativeError;

/// DSH execution environment, independently of the Windows desktop it controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowsHost {
    Windows,
    Wsl,
}

/// `isWsl` of dsh-native-command.
pub fn is_wsl(platform: &str, env: &dyn Fn(&str) -> Option<String>, os_release: &str) -> bool {
    platform == "linux"
        && (env("WSL_DISTRO_NAME").is_some_and(|v| !v.is_empty())
            || env("WSL_INTEROP").is_some_and(|v| !v.is_empty())
            || os_release.to_lowercase().contains("microsoft"))
}

/// `windowsHost`.
///
/// # Errors
/// `UNSUPPORTED` on ordinary Linux and other platforms.
pub fn windows_host(
    platform: &str,
    env: &dyn Fn(&str) -> Option<String>,
    os_release: &str,
) -> Result<WindowsHost, NativeError> {
    if platform == "win32" {
        return Ok(WindowsHost::Windows);
    }
    if is_wsl(platform, env, os_release) {
        return Ok(WindowsHost::Wsl);
    }
    Err(NativeError::new(
        "UNSUPPORTED",
        "Windows Computer Use requires native Windows or WSL; ordinary Linux is unsupported",
    ))
}

/// `nativeHostArchitecture`, with Node's platform and arch names.
///
/// # Errors
/// Anything but Windows on x64 or ARM64.
pub fn native_host_architecture(
    platform: &str,
    architecture: &str,
) -> Result<&'static str, String> {
    match (platform, architecture) {
        ("win32", "arm64") => Ok("arm64"),
        ("win32", "x64") => Ok("x64"),
        _ => Err("The Windows Computer Use provider requires Windows on x64 or ARM64".into()),
    }
}

/// Node's platform/arch names for the running Rust target.
pub fn current_platform_arch() -> (&'static str, &'static str) {
    let platform = if cfg!(windows) {
        "win32"
    } else if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    };
    let arch = if cfg!(target_arch = "aarch64") {
        "arm64"
    } else if cfg!(target_arch = "x86_64") {
        "x64"
    } else {
        "unknown"
    };
    (platform, arch)
}

/// `nativeExecutablePath`: `<root>/native/bin/win-<arch>/dsh-cua-windows.exe`,
/// using Electron's unpacked payload when the root is inside `app.asar`.
pub fn native_executable_path(package_root: &str, architecture: &str) -> PathBuf {
    let root = regex::Regex::new(r"([\\/])app\.asar([\\/])")
        .expect("pattern")
        .replace(package_root, "${1}app.asar.unpacked${2}")
        .into_owned();
    Path::new(&root)
        .join("native")
        .join("bin")
        .join(format!("win-{architecture}"))
        .join("dsh-cua-windows.exe")
}

/// SHA-256 of the helper bytes: the runtime key the helper must echo.
pub fn runtime_key(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// `retainWslHelper`: content-addressed copy on the Windows filesystem.
///
/// # Errors
/// IO failures and `NATIVE_STARTUP` when a cached copy differs.
pub fn retain_wsl_helper(helper_path: &Path, cache_directory: &Path) -> Result<PathBuf, String> {
    let bytes = std::fs::read(helper_path).map_err(|e| e.to_string())?;
    let directory = cache_directory.join(runtime_key(&bytes));
    let retained = directory.join("dsh-cua-windows.exe");
    std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
    match std::fs::read(&retained) {
        Ok(existing) if existing != bytes => {
            return Err(NativeError::new(
                "NATIVE_STARTUP",
                "The cached Windows helper does not match its executable digest",
            )
            .to_string());
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let mut file =
                tempfile::NamedTempFile::new_in(&directory).map_err(|e| e.to_string())?;
            std::io::Write::write_all(&mut file, &bytes).map_err(|e| e.to_string())?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                file.as_file()
                    .set_permissions(std::fs::Permissions::from_mode(0o755))
                    .map_err(|e| e.to_string())?;
            }
            file.persist(&retained).map_err(|e| e.to_string())?;
        }
        Err(error) => return Err(error.to_string()),
    }
    Ok(retained)
}

#[cfg(test)]
mod tests {
    use super::*;

    // tests/windows-host.spec.ts
    #[test]
    fn distinguishes_windows_wsl_and_linux() {
        let wsl_env = |k: &str| (k == "WSL_DISTRO_NAME").then(|| "Ubuntu".to_owned());
        let empty = |_: &str| None;
        assert_eq!(
            windows_host("win32", &wsl_env, "").unwrap(),
            WindowsHost::Windows
        );
        assert_eq!(
            windows_host("linux", &empty, "6.6.87-microsoft-standard-WSL2").unwrap(),
            WindowsHost::Wsl
        );
        assert!(windows_host("linux", &empty, "6.8.0-generic")
            .unwrap_err()
            .message
            .contains("ordinary Linux"));
    }

    #[test]
    fn retains_exact_bytes_once_and_refuses_changed_copies() {
        let directory = tempfile::tempdir().unwrap();
        let helper = directory.path().join("helper.exe");
        std::fs::write(&helper, b"helper").unwrap();
        let cache = directory.path().join("cache");
        let retained = retain_wsl_helper(&helper, &cache).unwrap();
        assert_eq!(
            retained,
            cache
                .join("e81d3b0e9d82feaaf5f6e55bdff24731d7eee08632ffa63801e6397290c5d20a")
                .join("dsh-cua-windows.exe")
        );
        assert_eq!(std::fs::read(&retained).unwrap(), b"helper");
        assert_eq!(retain_wsl_helper(&helper, &cache).unwrap(), retained);
        std::fs::write(&retained, b"changed").unwrap();
        assert!(retain_wsl_helper(&helper, &cache)
            .unwrap_err()
            .contains("NATIVE_STARTUP"));
    }

    #[test]
    fn resolves_installed_payloads() {
        assert_eq!(
            native_executable_path("/opt/app/resources/app.asar/node_modules/x", "x64"),
            PathBuf::from("/opt/app/resources/app.asar.unpacked/node_modules/x/native/bin/win-x64/dsh-cua-windows.exe")
        );
        assert_eq!(native_host_architecture("win32", "arm64").unwrap(), "arm64");
        assert!(native_host_architecture("linux", "x64").is_err());
    }
}
