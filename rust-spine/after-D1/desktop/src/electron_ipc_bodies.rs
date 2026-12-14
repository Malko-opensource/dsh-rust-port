// Generated from payload-only expressions of fixed Electron IPC handlers.
// Each function applies at its original statement, after the existing owner's
// checks. A generated fragment does not implement or authorize its command.
#![allow(dead_code)]
use serde_json::Value;

fn js_type(arg: Option<&Value>) -> &'static str {
    match arg {
        None => "undefined",
        Some(Value::Null | Value::Array(_) | Value::Object(_)) => "object",
        Some(Value::Bool(_)) => "boolean",
        Some(Value::Number(_)) => "number",
        Some(Value::String(_)) => "string",
    }
}

fn js_round(value: f64) -> f64 {
    if !value.is_finite() || value == 0.0 { return value; }
    if (-0.5..0.0).contains(&value) { return -0.0; }
    let lower = value.floor();
    if value - lower < 0.5 { lower } else { lower + 1.0 }
}

pub(crate) fn ipc_dsh_desktop_boot_failed_guard_2(arg_0: Option<&Value>) -> Result<&str, &'static str> {
    arg_0.and_then(Value::as_str).ok_or_else(|| "dsh desktop: startup failure must be text")
}

pub(crate) fn ipc_dsh_desktop_windows_menu_guard_2(arg_0: Option<&Value>, arg_1: Option<&Value>, arg_2: Option<&Value>) -> Result<(), &'static str> {
    if (((((((((!(arg_0.and_then(Value::as_str) == Some("application")) && !(arg_0.and_then(Value::as_str) == Some("edit"))) || !(js_type(arg_1) == "number")) || !(js_type(arg_2) == "number")) || !(arg_1.and_then(Value::as_f64).is_some_and(f64::is_finite))) || !(arg_2.and_then(Value::as_f64).is_some_and(f64::is_finite))) || (arg_1.and_then(Value::as_f64).unwrap_or(f64::NAN)) < (0.0)) || (arg_2.and_then(Value::as_f64).unwrap_or(f64::NAN)) < (0.0)) || (arg_1.and_then(Value::as_f64).unwrap_or(f64::NAN)) > (100000.0)) || (arg_2.and_then(Value::as_f64).unwrap_or(f64::NAN)) > (100000.0)) { Err("desktop menu: invalid popup request") } else { Ok(()) }
}

pub(crate) fn ipc_dsh_desktop_windows_menu_normalize_0(value_0: f64, value_1: f64) -> f64 {
    js_round((value_0 * value_1))
}

pub(crate) fn ipc_dsh_desktop_windows_menu_normalize_1(value_0: f64, value_1: f64) -> f64 {
    js_round((value_0 * value_1))
}

pub(crate) fn ipc_dsh_desktop_clipboard_image_read_guard_1(arg_0: Option<&Value>) -> Result<&str, &'static str> {
    arg_0.and_then(Value::as_str).ok_or_else(|| "Invalid image URL")
}

pub(crate) fn ipc_dsh_desktop_mandatory_action_guard_2(arg_0: Option<&Value>) -> Result<&str, &'static str> {
    if let Some(valid) = arg_0.and_then(Value::as_str) {
        if !((!(js_type(arg_0) == "string") || !(arg_0.and_then(Value::as_str).is_some_and(|s| ["refresh", "download", "install", "later", "page", "copy"].contains(&s))))) { return Ok(valid); }
    }
    Err("desktop policy: invalid action")
}

pub(crate) fn ipc_dsh_desktop_mandatory_action_guard_3(arg_0: Option<&Value>, arg_1: Option<&Value>) -> Result<(), &'static str> {
    if (arg_0.and_then(Value::as_str).is_some_and(|s| ["download", "install", "later"].contains(&s)) && !(js_type(arg_1) == "string")) { Err("desktop policy: missing confirmed version") } else { Ok(()) }
}

pub(crate) fn ipc_dsh_desktop_mandatory_action_guard_6(arg_0: Option<&Value>) -> Result<(), &'static str> {
    if arg_0.and_then(Value::as_str) == Some("later") { Err("desktop policy: no installation confirmation") } else { Ok(()) }
}

pub(crate) fn ipc_dsh_desktop_shortcuts_edit_guard_1(arg_1: Option<&Value>) -> Result<&str, &'static str> {
    arg_1.and_then(Value::as_str).ok_or_else(|| "desktop shortcuts: invalid revision")
}

pub(crate) fn ipc_dsh_desktop_shortcuts_recording_guard_1(arg_0: Option<&Value>) -> Result<bool, &'static str> {
    arg_0.and_then(Value::as_bool).ok_or_else(|| "desktop shortcuts: invalid recording state")
}

pub(crate) fn ipc_dsh_welcome_analytics_guard_1(arg_1: Option<&Value>) -> Result<&serde_json::Map<String, Value>, &'static str> {
    if let Some(valid) = arg_1.and_then(Value::as_object) {
        if !(((!(js_type(arg_1) == "object") || matches!(arg_1, Some(Value::Null))) || matches!(arg_1, Some(Value::Array(_))))) { return Ok(valid); }
    }
    Err("desktop welcome: invalid analytics attributes")
}

pub(crate) fn ipc_dsh_welcome_save_api_key_guard_1(arg_0: Option<&Value>) -> Result<&str, Value> {
    static MATCH_0: std::sync::LazyLock<ported_runtime::scalar_pattern::Pattern> = std::sync::LazyLock::new(|| ported_runtime::scalar_pattern::Pattern::new(r"\A[\x01]+\z", &[0, 33, 127], false));
    arg_0.and_then(Value::as_str).filter(|text| MATCH_0.test_str(text)).ok_or_else(|| serde_json::json!({"ok": false}))
}

pub(crate) fn ipc_dsh_welcome_cancel_guard_1(arg_0: Option<&Value>) -> Result<&str, &'static str> {
    arg_0.and_then(Value::as_str).ok_or_else(|| "desktop welcome: invalid attempt")
}

pub(crate) fn ipc_dsh_welcome_copy_link_guard_1(arg_0: Option<&Value>) -> Result<&str, &'static str> {
    arg_0.and_then(Value::as_str).ok_or_else(|| "desktop welcome: invalid attempt")
}

#[cfg(test)]
mod source_vectors {
    use super::*;
    use serde_json::json;
    #[test]
    fn original_vectors() {
        let Some(path) = std::env::var_os("DSH_IPC_BODY_VECTORS") else { return; };
        let fixture: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        for (i, case) in fixture["ipc_dsh_desktop_boot_failed_guard_2"].as_array().unwrap().iter().enumerate() {
            let args = &case["args"];
            let actual = match super::ipc_dsh_desktop_boot_failed_guard_2(args.get("0")) { Ok(value) => json!({"continued": value}), Err(value) => json!({"thrown": value}) };
            assert_eq!(actual, case["expected"], "ipc_dsh_desktop_boot_failed_guard_2 case {i}");
        }
        for (i, case) in fixture["ipc_dsh_desktop_windows_menu_guard_2"].as_array().unwrap().iter().enumerate() {
            let args = &case["args"];
            let actual = match super::ipc_dsh_desktop_windows_menu_guard_2(args.get("0"), args.get("1"), args.get("2")) { Ok(()) => json!({"continued": true}), Err(value) => json!({"thrown": value}) };
            assert_eq!(actual, case["expected"], "ipc_dsh_desktop_windows_menu_guard_2 case {i}");
        }
        for (i, case) in fixture["ipc_dsh_desktop_windows_menu_normalize_0"].as_array().unwrap().iter().enumerate() {
            let args = &case["args"];
            let actual = { let number = super::ipc_dsh_desktop_windows_menu_normalize_0(f64::from_bits(u64::from_str_radix(args[0].as_str().unwrap(), 16).unwrap()), f64::from_bits(u64::from_str_radix(args[1].as_str().unwrap(), 16).unwrap())); if number.is_nan() { json!("nan") } else { json!(format!("{:016x}", number.to_bits())) } };
            assert_eq!(actual, case["expected"], "ipc_dsh_desktop_windows_menu_normalize_0 case {i}");
        }
        for (i, case) in fixture["ipc_dsh_desktop_windows_menu_normalize_1"].as_array().unwrap().iter().enumerate() {
            let args = &case["args"];
            let actual = { let number = super::ipc_dsh_desktop_windows_menu_normalize_1(f64::from_bits(u64::from_str_radix(args[0].as_str().unwrap(), 16).unwrap()), f64::from_bits(u64::from_str_radix(args[1].as_str().unwrap(), 16).unwrap())); if number.is_nan() { json!("nan") } else { json!(format!("{:016x}", number.to_bits())) } };
            assert_eq!(actual, case["expected"], "ipc_dsh_desktop_windows_menu_normalize_1 case {i}");
        }
        for (i, case) in fixture["ipc_dsh_desktop_clipboard_image_read_guard_1"].as_array().unwrap().iter().enumerate() {
            let args = &case["args"];
            let actual = match super::ipc_dsh_desktop_clipboard_image_read_guard_1(args.get("0")) { Ok(value) => json!({"continued": value}), Err(value) => json!({"thrown": value}) };
            assert_eq!(actual, case["expected"], "ipc_dsh_desktop_clipboard_image_read_guard_1 case {i}");
        }
        for (i, case) in fixture["ipc_dsh_desktop_mandatory_action_guard_2"].as_array().unwrap().iter().enumerate() {
            let args = &case["args"];
            let actual = match super::ipc_dsh_desktop_mandatory_action_guard_2(args.get("0")) { Ok(value) => json!({"continued": value}), Err(value) => json!({"thrown": value}) };
            assert_eq!(actual, case["expected"], "ipc_dsh_desktop_mandatory_action_guard_2 case {i}");
        }
        for (i, case) in fixture["ipc_dsh_desktop_mandatory_action_guard_3"].as_array().unwrap().iter().enumerate() {
            let args = &case["args"];
            let actual = match super::ipc_dsh_desktop_mandatory_action_guard_3(args.get("0"), args.get("1")) { Ok(()) => json!({"continued": true}), Err(value) => json!({"thrown": value}) };
            assert_eq!(actual, case["expected"], "ipc_dsh_desktop_mandatory_action_guard_3 case {i}");
        }
        for (i, case) in fixture["ipc_dsh_desktop_mandatory_action_guard_6"].as_array().unwrap().iter().enumerate() {
            let args = &case["args"];
            let actual = match super::ipc_dsh_desktop_mandatory_action_guard_6(args.get("0")) { Ok(()) => json!({"continued": true}), Err(value) => json!({"thrown": value}) };
            assert_eq!(actual, case["expected"], "ipc_dsh_desktop_mandatory_action_guard_6 case {i}");
        }
        for (i, case) in fixture["ipc_dsh_desktop_shortcuts_edit_guard_1"].as_array().unwrap().iter().enumerate() {
            let args = &case["args"];
            let actual = match super::ipc_dsh_desktop_shortcuts_edit_guard_1(args.get("1")) { Ok(value) => json!({"continued": value}), Err(value) => json!({"thrown": value}) };
            assert_eq!(actual, case["expected"], "ipc_dsh_desktop_shortcuts_edit_guard_1 case {i}");
        }
        for (i, case) in fixture["ipc_dsh_desktop_shortcuts_recording_guard_1"].as_array().unwrap().iter().enumerate() {
            let args = &case["args"];
            let actual = match super::ipc_dsh_desktop_shortcuts_recording_guard_1(args.get("0")) { Ok(value) => json!({"continued": value}), Err(value) => json!({"thrown": value}) };
            assert_eq!(actual, case["expected"], "ipc_dsh_desktop_shortcuts_recording_guard_1 case {i}");
        }
        for (i, case) in fixture["ipc_dsh_welcome_analytics_guard_1"].as_array().unwrap().iter().enumerate() {
            let args = &case["args"];
            let actual = match super::ipc_dsh_welcome_analytics_guard_1(args.get("1")) { Ok(value) => json!({"continued": value}), Err(value) => json!({"thrown": value}) };
            assert_eq!(actual, case["expected"], "ipc_dsh_welcome_analytics_guard_1 case {i}");
        }
        for (i, case) in fixture["ipc_dsh_welcome_save_api_key_guard_1"].as_array().unwrap().iter().enumerate() {
            let args = &case["args"];
            let actual = match super::ipc_dsh_welcome_save_api_key_guard_1(args.get("0")) { Ok(value) => json!({"continued": value}), Err(value) => json!({"returned": value}) };
            assert_eq!(actual, case["expected"], "ipc_dsh_welcome_save_api_key_guard_1 case {i}");
        }
        for (i, case) in fixture["ipc_dsh_welcome_cancel_guard_1"].as_array().unwrap().iter().enumerate() {
            let args = &case["args"];
            let actual = match super::ipc_dsh_welcome_cancel_guard_1(args.get("0")) { Ok(value) => json!({"continued": value}), Err(value) => json!({"thrown": value}) };
            assert_eq!(actual, case["expected"], "ipc_dsh_welcome_cancel_guard_1 case {i}");
        }
        for (i, case) in fixture["ipc_dsh_welcome_copy_link_guard_1"].as_array().unwrap().iter().enumerate() {
            let args = &case["args"];
            let actual = match super::ipc_dsh_welcome_copy_link_guard_1(args.get("0")) { Ok(value) => json!({"continued": value}), Err(value) => json!({"thrown": value}) };
            assert_eq!(actual, case["expected"], "ipc_dsh_welcome_copy_link_guard_1 case {i}");
        }
    }
}

