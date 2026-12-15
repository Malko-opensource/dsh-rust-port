//! Release admission for the packaged feed (copied from desktop/src/update_eligibility.rs, which retires with the Tauri shell).
use ported_runtime::scalar_ops::number_text;
use semver::Version;
use uuid::Uuid;
use yaml_rust2::Yaml;

#[path = "eligibility_contract.rs"]
mod source;
pub(crate) const STAGING_HEADER: &str = source::STAGING_HEADER;

pub(crate) fn version(value: &str) -> Option<Version> {
    if value.encode_utf16().count() > 256 {
        return None;
    }
    let value =
        value.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}');
    let parsed = Version::parse(value.strip_prefix('v').unwrap_or(value)).ok()?;
    let max_safe = (1_u64 << 53) - 1;
    [parsed.major, parsed.minor, parsed.patch]
        .into_iter()
        .all(|part| part <= max_safe)
        .then_some(parsed)
}

fn rollout_text(value: &Yaml) -> String {
    match value {
        Yaml::String(text) => text.clone(),
        Yaml::Integer(number) => number_text(*number as f64),
        Yaml::Real(text) => text.parse::<f64>().map(number_text).unwrap_or_default(),
        Yaml::Array(items) => items.iter().map(rollout_text).collect::<Vec<_>>().join(","),
        _ => String::new(),
    }
}

fn parse_percent(value: &Yaml) -> Option<f64> {
    let text = rollout_text(value);
    let text =
        text.trim_start_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}');
    let mut end = usize::from(text.starts_with(['+', '-']));
    for byte in text.as_bytes().iter().skip(end) {
        if !byte.is_ascii_digit() {
            break;
        }
        end += 1;
    }
    text[..end].parse().ok()
}

pub(crate) fn allows(doc: &Yaml, release: Option<&Version>, device: Uuid) -> bool {
    if let (Some(actual), Some(minimum)) = (
        release,
        doc["minimumSystemVersion"].as_str().and_then(version),
    ) {
        if actual.cmp_precedence(&minimum).is_lt() {
            return false;
        }
    }
    let Some(percent) = parse_percent(&doc["stagingPercentage"]) else {
        return true;
    };
    let offset = source::UUID_OFFSET;
    let bytes: [u8; 4] = device.as_bytes()[offset..offset + 4]
        .try_into()
        .expect("staging UUID word");
    let fraction = f64::from(u32::from_be_bytes(bytes)) / f64::from(source::UUID_MAX);
    fraction < percent / source::PERCENT_SCALE
}

#[cfg(windows)]
pub(crate) fn windows_release() -> Result<Option<Version>, String> {
    use windows_sys::{
        Wdk::System::SystemServices::RtlGetVersion,
        Win32::System::SystemInformation::OSVERSIONINFOW,
    };
    let mut raw = OSVERSIONINFOW {
        dwOSVersionInfoSize: std::mem::size_of::<OSVERSIONINFOW>() as u32,
        ..Default::default()
    };
    // The pointer and size field both describe an initialized OSVERSIONINFOW.
    let result = unsafe { RtlGetVersion(&mut raw) };
    if result < 0 {
        return Err(format!(
            "Could not read the Windows version (0x{:08x})",
            result as u32
        ));
    }
    Ok(Some(Version::new(
        u64::from(raw.dwMajorVersion),
        u64::from(raw.dwMinorVersion),
        u64::from(raw.dwBuildNumber),
    )))
}

#[cfg(not(windows))]
pub(crate) fn windows_release() -> Result<Option<Version>, String> {
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use yaml_rust2::YamlLoader;

    #[test]
    #[cfg_attr(not(windows), ignore = "Windows updater compatibility comparison")]
    fn admitted_release_matches_the_pinned_rollout_and_minimum_version() {
        #[derive(serde::Deserialize)]
        struct Case {
            minimum: serde_json::Value,
            percentage: Option<serde_json::Value>,
            release: String,
            uuid: String,
            accepted: bool,
        }
        let cases: Vec<Case> = serde_json::from_str(include_str!(
            "../../../tools/desktop-release-eligibility-cases.json"
        ))
        .unwrap();
        for case in cases {
            let content = serde_json::json!({
                "minimumSystemVersion": case.minimum,
                "stagingPercentage": case.percentage,
            });
            let doc = YamlLoader::load_from_str(&content.to_string()).unwrap();
            let release = version(&case.release).unwrap();
            let device = Uuid::parse_str(&case.uuid).unwrap();
            assert_eq!(
                allows(&doc[0], Some(&release), device),
                case.accepted,
                "{content}"
            );
        }
    }

    #[test]
    #[cfg(windows)]
    fn installed_windows_release_has_a_native_build_number() {
        let release = windows_release().unwrap().unwrap();
        assert!(release.major > 0);
        assert!(release.patch > 0);
    }
}
