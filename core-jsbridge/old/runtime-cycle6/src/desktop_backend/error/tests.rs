use super::*;
use std::error::Error as StdError;
#[derive(Debug)]
struct Fault(std::io::Error);
impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "profile open failed")
    }
}
impl StdError for Fault {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        Some(&self.0)
    }
}
#[test]
fn actual_native_error_retains_source_numeric_os_error_and_private_host_diagnostic() {
    let f = BackendFailure::from_native(&Fault(std::io::Error::from_raw_os_error(5)));
    let detail = String::from_utf16_lossy(&f.format_fatal_diagnostic().0);
    assert!(
        detail.contains("profile open failed")
            && detail.contains("[cause]")
            && detail.contains("osError: 5")
    );
    let wrapped = BackendFailure::host_fatal(f.clone());
    assert_eq!(wrapped.message_string(), "profile open failed");
    assert_eq!(wrapped.host_diagnostic(), Some(f.format_fatal_diagnostic()));
    assert!(!String::from_utf16_lossy(&wrapped.inspect_for_report().0).contains("osError"));
    assert!(f.same_value(&f.clone()) && !wrapped.same_value(&f));
}
#[test]
fn missing_null_false_and_utf16_string_values_use_js_strict_equality_and_coercion() {
    let raw = RawValue::from_string(r#"{"2":2,"1":1,"x":"\ud800"}"#.into()).unwrap();
    let v = BackendFailure::from_json(&raw).unwrap();
    assert_eq!(v.message_string(), "[object Object]");
    assert!(String::from_utf16_lossy(&v.inspect_for_report().0)
        .contains("'1': 1, '2': 2, x: '\\ud800'"));
    assert!(BackendFailure::number(-0.0).same_value(&BackendFailure::number(0.0)));
    let nan = BackendFailure::number(f64::NAN);
    assert!(!nan.same_value(&nan));
    assert!(!BackendFailure::undefined().same_value(&BackendFailure::null()));
    let a = BackendFailure::array(vec![
        text("a"),
        BackendFailure::null(),
        BackendFailure::error("nested"),
    ]);
    assert_eq!(a.message_string(), "a,,Error: nested");
}
#[test]
fn host_bounds_drop_only_a_trailing_high_surrogate_and_keep_configuration_free_snapshot() {
    let msg = WireText("😀".repeat(65_536).encode_utf16().collect());
    let failure = BackendFailure::startup(
        msg,
        vec![],
        Some(WireText::from("profile.yml")),
        Some(capture_startup_composition(&[], &[])),
    );
    let observed = failure.format_fatal_diagnostic();
    assert!(observed.0.len() <= contract::FATAL_CHARS);
    let s = String::from_utf16(&observed.0).unwrap();
    assert!(
        s.contains("original error truncated at 8192 characters")
            && s.contains("Configuration file: profile.yml")
    );
}
