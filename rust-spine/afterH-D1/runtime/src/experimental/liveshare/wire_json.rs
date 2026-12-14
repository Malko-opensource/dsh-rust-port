//! Port of `src/host/wire-json.ts`: JSON payload helpers for the owner's HTTP adapters and Relay
//! reads.

use serde_json::Value;

use crate::experimental::liveshare_protocol::js_json::{self, JsJson};

/// One JSON answer: `new Response(JSON.stringify(value), { status, headers })`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsonResponse {
    pub status: u16,
    pub content_type: &'static str,
    pub body: String,
}

/// The content type the owner routes answer with.
pub const JSON_CONTENT_TYPE: &str = "application/json; charset=utf-8";

/// `json(value, status)`: the value is held JSON (a viewer or owner request's strings, lone units
/// included, go back out as the escapes they came in as). `new Response(body, { status })` throws for a status outside 200..=599
/// (`RangeError`) and for a null-body status given a body (`TypeError`); the error is
/// `String(error)` as Node writes it.
pub fn json(value: &JsJson, status: u16) -> Result<JsonResponse, String> {
    // `JSON.stringify(value)` is the constructor's argument: its `RangeError` comes first.
    if js_json::stringify_overflows(value, false) {
        return Err(format!("RangeError: {}", js_json::STACK_OVERFLOW));
    }
    if !(200..=599).contains(&status) {
        return Err(
            "RangeError: init[\"status\"] must be in the range of 200 to 599, inclusive.".into(),
        );
    }
    if matches!(status, 204 | 205 | 304) {
        return Err(format!(
            "TypeError: Response constructor: Invalid response status code {status}"
        ));
    }
    Ok(JsonResponse {
        status,
        content_type: JSON_CONTENT_TYPE,
        body: js_json::stringify(value),
    })
}

/// `isRecord(value)`: a non-array object.
pub fn is_record(value: &Value) -> bool {
    value.is_object()
}

/// `readJsonBody(request)`: `request.json()` (UTF-8 decode, a leading BOM dropped, then
/// `JSON.parse`) into held JSON, or `None` when the body is absent or malformed.
pub fn read_json_body(body: Option<&[u8]>) -> Option<JsJson> {
    let text = String::from_utf8_lossy(body?);
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    js_json::parse(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // wire-json.spec.ts
    #[test]
    fn answers_and_reads_json() {
        let held = |value: Value| JsJson::from_plain(value);
        let response = json(&held(json!({"ok": true})), 201).unwrap();
        // Node 26: `new Response(JSON.stringify({a: 1}), { status })`.
        for status in [204, 205, 304] {
            assert_eq!(
                json(&held(json!({})), status).unwrap_err(),
                format!("TypeError: Response constructor: Invalid response status code {status}")
            );
        }
        for status in [199, 600] {
            assert_eq!(
                json(&held(json!({})), status).unwrap_err(),
                "RangeError: init[\"status\"] must be in the range of 200 to 599, inclusive."
            );
        }
        assert_eq!(
            (response.status, response.content_type),
            (201, JSON_CONTENT_TYPE)
        );
        assert_eq!(response.body, r#"{"ok":true}"#);
        assert_eq!(
            read_json_body(Some(br#"{"shareId":"share"}"#)),
            Some(held(json!({"shareId": "share"})))
        );
        assert_eq!(
            read_json_body(Some(b"\xef\xbb\xbf{}")),
            Some(held(json!({})))
        );
        for malformed in [&br#"{"shareId":"#[..], b""] {
            assert_eq!(read_json_body(Some(malformed)), None);
        }
        assert_eq!(read_json_body(None), None);
        // A lone surrogate read from the wire is written back as the escape it came in as.
        let lone = read_json_body(Some(br#"{"t":"\ud83d"}"#)).unwrap();
        assert_eq!(json(&lone, 200).unwrap().body, r#"{"t":"\ud83d"}"#);
        assert!(is_record(&json!({})) && is_record(&json!({"op": "asset"})));
        for refused in [
            Value::Null,
            json!([]),
            json!(["asset"]),
            json!("asset"),
            json!(0),
        ] {
            assert!(!is_record(&refused), "{refused}");
        }
    }
}
