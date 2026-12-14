//! Windows caption colors follow the product palette (original main.ts
//! `windowsAppearance`). The port keeps the native caption, so the colors
//! Electron gave `setTitleBarOverlay` become the DWM caption and text colors.
use serde_json::Value;
use tauri::Webview;

#[cfg(windows)]
#[path = "shell_caption_windows.rs"]
mod native;

/// Only CSS color values cross IPC, as in the original guard.
fn valid_color(value: &Value) -> Option<&str> {
    let text = value.as_str()?;
    let pattern = regex::Regex::new(r"(?i)^(?:#[\da-f]{3,8}|rgba?\([\d.,%\s]+\))$").ok()?;
    pattern.is_match(text).then_some(text)
}

/// `#rgb[a]`, `#rrggbb[aa]` or `rgb[a](r, g, b[, a])`; alpha is not drawable by DWM.
fn rgb(text: &str) -> Option<(u8, u8, u8)> {
    if let Some(hex) = text.strip_prefix('#') {
        let digit = |i: usize, n: usize| u8::from_str_radix(hex.get(i..i + n)?, 16).ok();
        return match hex.len() {
            3 | 4 => Some((digit(0, 1)? * 17, digit(1, 1)? * 17, digit(2, 1)? * 17)),
            6 | 8 => Some((digit(0, 2)?, digit(2, 2)?, digit(4, 2)?)),
            _ => None,
        };
    }
    let inner = text.get(text.find('(')? + 1..text.rfind(')')?)?;
    let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
    if !(3..=4).contains(&parts.len()) {
        return None;
    }
    let channel = |part: &str| -> Option<u8> {
        let value = match part.strip_suffix('%') {
            Some(percent) => percent.parse::<f64>().ok()? * 255.0 / 100.0,
            None => part.parse::<f64>().ok()?,
        };
        value
            .is_finite()
            .then(|| value.round().clamp(0.0, 255.0) as u8)
    };
    Some((channel(parts[0])?, channel(parts[1])?, channel(parts[2])?))
}

#[tauri::command]
pub(crate) async fn shell_windows_appearance(
    webview: Webview,
    token: String,
    document_id: String,
    color: Value,
    symbol_color: Value,
) -> Result<(), String> {
    // ipcMain.on ignores unowned senders and invalid values without a reply.
    if crate::shell_window::verify_primary_document(&webview, &token, &document_id)
        .await
        .is_err()
    {
        return Ok(());
    }
    let (Some(color), Some(symbol)) = (valid_color(&color), valid_color(&symbol_color)) else {
        return Ok(());
    };
    let (Some(color), Some(symbol)) = (rgb(color), rgb(symbol)) else {
        return Ok(());
    };
    #[cfg(windows)]
    native::apply(&webview.window(), color, symbol);
    #[cfg(not(windows))]
    let _ = (color, symbol);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn caption_colors_accept_only_css_color_values() {
        assert_eq!(
            valid_color(&json!("rgba(1, 2, 3, 1)")),
            Some("rgba(1, 2, 3, 1)")
        );
        assert_eq!(valid_color(&json!("#FfF")), Some("#FfF"));
        for bad in [
            json!(""),
            json!("red"),
            json!("url(x)"),
            json!(3),
            json!("rgb(1,2,3);x"),
        ] {
            assert_eq!(valid_color(&bad), None);
        }
        assert_eq!(rgb("rgba(21, 21, 23, 0.5)"), Some((21, 21, 23)));
        assert_eq!(rgb("#fff"), Some((255, 255, 255)));
        assert_eq!(rgb("#10203040"), Some((16, 32, 48)));
        assert_eq!(rgb("rgb(100%, 0%, 50%)"), Some((255, 0, 128)));
        assert_eq!(rgb("#12345"), None);
    }
}
