//! First-use workspace policy read from the desktop profile.
use crate::{
    default_workspace::C_DEFAULT_WORKSPACE_DIRECTORY, documents_contract, workspaces::input_path,
};
use serde_json::Value;
use std::{
    path::{Component, Path, PathBuf},
    time::Duration,
};

#[derive(Clone)]
pub struct DocumentsPolicy {
    pub directory: Option<PathBuf>,
    timeout_ms: f64,
}

impl DocumentsPolicy {
    pub fn from_config(config: &Value) -> Result<Self, String> {
        let config = crate::plugin_config::resolve(
            "packages/api/workspace-controller/src/index.ts",
            "WorkspaceController.Config",
            Some(config),
        )?
        .ok_or("Missing workspace controller configuration")?;
        let directory = config
            .get("documentsDirectory")
            .map(|v| {
                validate_directory(Path::new(
                    v.as_str().ok_or("documentsDirectory must be a string")?,
                ))
            })
            .transpose()?;
        let timeout_ms = config["documentsLookupTimeoutMs"].as_f64().ok_or(
            "Workspace controller lookup timeout is missing from the resolved configuration",
        )?;
        Ok(Self {
            directory,
            timeout_ms,
        })
    }

    pub fn lookup_timeout(&self) -> Result<Duration, String> {
        // AbortSignal.timeout validates a uint32, then Node's timer coerces an overflowing signed delay to 1 ms.
        if self.timeout_ms > u32::MAX as f64 {
            return Err("Documents lookup delay exceeds the uint32 range".into());
        }
        Ok(Duration::from_millis(
            if self.timeout_ms > i32::MAX as f64 {
                1
            } else {
                self.timeout_ms as u64
            },
        ))
    }
}

pub fn validate_directory(directory: &Path) -> Result<PathBuf, String> {
    if !directory.is_absolute() {
        return Err(format!(
            "Documents directory must be fully qualified: '{}'",
            directory.display()
        ));
    }
    let mut normalized = PathBuf::new();
    for part in directory.components() {
        match part {
            Component::ParentDir => {
                normalized.pop();
            }
            Component::CurDir => {}
            _ => normalized.push(part),
        }
    }
    let units = crate::workspaces::path_units(directory)?;
    if normalized.parent().is_some()
        && units
            .last()
            .is_some_and(|u| *u == u16::from(b'/') || cfg!(windows) && *u == u16::from(b'\\'))
    {
        normalized.push("");
    }
    Ok(normalized)
}

pub fn lookup_command() -> Result<(&'static str, &'static [&'static str]), String> {
    let platform = match std::env::consts::OS {
        "windows" => "win32",
        "macos" => "darwin",
        other => other,
    };
    documents_contract::lookup(platform)
        .ok_or_else(|| format!("system Documents directory is unavailable on {platform}"))
}

pub fn system_directory(
    stdout: &str,
    home: impl FnOnce() -> Result<PathBuf, String>,
) -> Result<PathBuf, String> {
    let raw = stdout.trim_end_matches(['\r', '\n']);
    if raw.is_empty() {
        return Err("system Documents directory is unavailable".into());
    }
    let normalized = validate_directory(Path::new(raw))?;
    // On Linux xdg-user-dir returns the home path when Documents has been disabled.
    if cfg!(target_os = "linux") && normalized.as_os_str() == home()?.as_os_str() {
        return Err("system Documents directory is unavailable".into());
    }
    Ok(normalized)
}

pub fn workspace_path(directory: &Path) -> Result<PathBuf, String> {
    Ok(directory
        .join(documents_contract::PRODUCT_DIRECTORY)
        .join(input_path(C_DEFAULT_WORKSPACE_DIRECTORY)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn configured_directory_is_lexically_normalized_without_touching_the_filesystem() {
        let root = std::env::temp_dir();
        let config = json!({"documentsDirectory":root.join("unused").join("..").join("文档"),
            "documentsLookupTimeoutMs":75});
        let policy = DocumentsPolicy::from_config(&config).unwrap();
        let directory = policy.directory.as_ref().unwrap();
        assert_eq!(directory, &root.join("文档"));
        assert_eq!(policy.lookup_timeout().unwrap(), Duration::from_millis(75));
        assert_eq!(
            workspace_path(directory).unwrap(),
            directory.join("deepseek-harness").join("default-workspace")
        );
        assert_eq!(
            DocumentsPolicy::from_config(&json!({}))
                .unwrap()
                .lookup_timeout()
                .unwrap(),
            Duration::from_millis(10_000)
        );
        for value in [json!(0), json!(-4), json!(1.5), json!("1000")] {
            assert!(
                DocumentsPolicy::from_config(&json!({"documentsLookupTimeoutMs":value})).is_err()
            );
        }
    }

    #[cfg(windows)]
    #[test]
    fn redirected_documents_use_a_qualified_root_and_keep_whitespace_inside_paths() {
        let path = r"\\server\redirected share\My Documents";
        assert_eq!(
            system_directory(&format!("{path}\r\n"), || unreachable!()).unwrap(),
            Path::new(path)
        );
        for candidate in ["relative", "C:relative", r"\rooted", "/"] {
            assert!(validate_directory(Path::new(candidate)).is_err());
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn disabled_system_documents_are_distinguished_from_explicit_home_overrides() {
        let home = PathBuf::from("/home/a");
        assert!(system_directory("/home/a\n", || Ok(home.clone())).is_err());
        assert_eq!(validate_directory(&home).unwrap(), home);
        assert!(system_directory("\r\n", || unreachable!()).is_err());
    }
}
