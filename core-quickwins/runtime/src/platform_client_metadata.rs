// Generated from the pinned Platform metadata and cookie functions.
use crate::{js_text, wire::WireText};
use indexmap::IndexMap;
use std::borrow::Cow;

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum DesktopPlatform {
    Windows,
    MacOs,
}

pub fn desktop_client_headers(platform: Option<DesktopPlatform>) -> Option<(&'static str, &'static str)> {
    platform.map(|platform| ("x-client-platform", match platform {
        DesktopPlatform::Windows => "desktop-win",
        DesktopPlatform::MacOs => "desktop-mac",
    }))
}

pub fn platform_wire_locale(locale: &str) -> &'static str {
    let language = locale.split(['-', '_']).next().unwrap_or_default();
    if language.eq_ignore_ascii_case("zh") { "zh_CN" } else { "en_US" }
}

pub fn platform_client_headers<'a>(
    platform: Option<DesktopPlatform>, version: &'a str, locale: &str, offset_seconds: i32,
) -> [(&'static str, Cow<'a, str>); 5] {
    let (platform_key, platform_value) = desktop_client_headers(platform).unwrap_or(("x-client-platform", "web"));
    [
        ("x-client-bundle-id", Cow::Borrowed("")),
        (platform_key, Cow::Borrowed(platform_value)),
        ("x-client-version", Cow::Borrowed(version)),
        ("x-client-locale", Cow::Borrowed(platform_wire_locale(locale))),
        ("x-client-timezone-offset", Cow::Owned(offset_seconds.to_string())),
    ]
}

pub fn merge_platform_cookies(base: &WireText, deployment: &WireText) -> WireText {
    const SEPARATOR: u16 = 59;
    const ASSIGN: u16 = 61;
    let mut cookies = IndexMap::new();
    for header in [base, deployment] {
        for pair in header.0.split(|&unit| unit == SEPARATOR) {
            if let Some(index) = pair.iter().position(|&unit| unit == ASSIGN).filter(|&index| index > 0) {
                cookies.insert(js_text::trim(&pair[..index]), js_text::trim(&pair[index + 1..]));
            }
        }
    }
    let mut result = Vec::new();
    for (index, (name, value)) in cookies.into_iter().enumerate() {
        if index > 0 {
            result.extend_from_slice(&[SEPARATOR, u16::from(b' ')]);
        }
        result.extend_from_slice(name);
        result.push(ASSIGN);
        result.extend_from_slice(value);
    }
    WireText(result)
}
