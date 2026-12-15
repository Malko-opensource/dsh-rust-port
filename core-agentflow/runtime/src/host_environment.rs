use crate::profile_contracts::NODE_PLATFORMS;
use serde_json::Value;
use std::fmt;

pub fn platform() -> &'static str {
    match std::env::consts::OS {
        "windows" => "win32",
        "macos" => "darwin",
        "solaris" | "illumos" => "sunos",
        other => other,
    }
}

#[derive(Default)]
pub struct HostEnvironmentFacts<'a> {
    pub platform: Option<&'a str>,
    /// Values of WSL_DISTRO_NAME and WSL_INTEROP when the environment is injected.
    pub wsl_markers: Option<[Option<&'a str>; 2]>,
    pub os_release: Option<&'a str>,
}

pub fn is_wsl(facts: &HostEnvironmentFacts) -> bool {
    if facts.platform.unwrap_or_else(|| platform()) != "linux" {
        return false;
    }
    let marked = match facts.wsl_markers {
        Some(vars) => vars.iter().flatten().any(|s| !s.is_empty()),
        None => ["WSL_DISTRO_NAME", "WSL_INTEROP"]
            .iter()
            .any(|k| std::env::var_os(k).is_some_and(|s| !s.is_empty())),
    };
    marked
        || match facts.os_release {
            Some(release) => release.to_ascii_lowercase().contains("microsoft"),
            None => std::fs::read_to_string("/proc/sys/kernel/osrelease")
                .is_ok_and(|s| s.to_ascii_lowercase().contains("microsoft")),
        }
}

#[derive(Debug)]
pub enum BundlePlatformError {
    Malformed,
    Unsupported {
        platforms: Vec<String>,
        platform: String,
    },
}
impl fmt::Display for BundlePlatformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed => f.write_str(
                "dsh.bundle.platforms must be a nonempty list of Node platform names or wsl",
            ),
            Self::Unsupported {
                platforms,
                platform,
            } => write!(
                f,
                "Bundle supports Host platforms {}; the DSH Host is running {platform}",
                platforms.join(", ")
            ),
        }
    }
}
impl std::error::Error for BundlePlatformError {}
pub fn assert_bundle_platform(
    platforms: Option<&Value>,
    facts: &HostEnvironmentFacts,
) -> Result<(), BundlePlatformError> {
    let Some(platforms) = platforms else {
        return Ok(());
    };
    let values = platforms
        .as_array()
        .filter(|v| !v.is_empty())
        .and_then(|v| {
            v.iter()
                .map(|x| {
                    x.as_str()
                        .filter(|s| *s == "wsl" || NODE_PLATFORMS.contains(s))
                })
                .collect::<Option<Vec<_>>>()
        })
        .ok_or(BundlePlatformError::Malformed)?;
    let host = facts.platform.unwrap_or_else(|| platform());
    if values.contains(&host) || (values.contains(&"wsl") && is_wsl(facts)) {
        return Ok(());
    }
    Err(BundlePlatformError::Unsupported {
        platforms: values.into_iter().map(String::from).collect(),
        platform: host.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn injected_wsl_facts_and_explicit_platform_restrictions() {
        let mut facts = HostEnvironmentFacts {
            platform: Some("linux"),
            wsl_markers: Some([None, None]),
            os_release: Some("Linux on a MiCrOsOfT kernel"),
        };
        assert!(is_wsl(&facts));
        assert!(assert_bundle_platform(Some(&json!(["wsl"])), &facts).is_ok());
        facts.os_release = Some("vanilla");
        assert!(!is_wsl(&facts));
        facts.wsl_markers = Some([Some("Ubuntu"), None]);
        assert!(is_wsl(&facts));
        facts.platform = Some("win32");
        assert!(!is_wsl(&facts));
        assert!(matches!(
            assert_bundle_platform(Some(&json!(["wsl"])), &facts),
            Err(BundlePlatformError::Unsupported { .. })
        ));
        assert!(matches!(
            assert_bundle_platform(Some(&json!(["win32", "bogus"])), &facts),
            Err(BundlePlatformError::Malformed)
        ));
        assert!(assert_bundle_platform(None, &facts).is_ok());
    }
}
