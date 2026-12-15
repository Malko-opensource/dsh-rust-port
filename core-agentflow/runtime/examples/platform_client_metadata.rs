use ported_runtime::platform_client_metadata::{
    DesktopPlatform, desktop_client_headers, merge_platform_cookies, platform_client_headers,
    platform_wire_locale,
};
use ported_runtime::wire::WireText;
use serde::Deserialize;
use serde_json::{Value, json};
use std::io;

#[derive(Deserialize)]
enum Platform {
    #[serde(rename = "win32")]
    Windows,
    #[serde(rename = "darwin")]
    MacOs,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Case {
    Headers {
        platform: Option<Platform>,
        version: String,
        locale: String,
        offset: i32,
    },
    Cookies {
        base: Vec<u16>,
        deployment: Vec<u16>,
    },
}

fn run(case: Case) -> Value {
    match case {
        Case::Headers {
            platform,
            version,
            locale,
            offset,
        } => {
            let platform = platform.map(|value| match value {
                Platform::Windows => DesktopPlatform::Windows,
                Platform::MacOs => DesktopPlatform::MacOs,
            });
            json!({
                "desktop": desktop_client_headers(platform).into_iter().collect::<Vec<_>>(),
                "headers": platform_client_headers(platform, &version, &locale, offset),
                "locale": platform_wire_locale(&locale),
            })
        }
        Case::Cookies { base, deployment } => {
            json!(merge_platform_cookies(&WireText(base), &WireText(deployment)).0)
        }
    }
}

fn main() {
    let cases: Vec<Case> = serde_json::from_reader(io::stdin().lock()).unwrap();
    let output: Vec<_> = cases.into_iter().map(run).collect();
    serde_json::to_writer(io::stdout().lock(), &output).unwrap();
}
