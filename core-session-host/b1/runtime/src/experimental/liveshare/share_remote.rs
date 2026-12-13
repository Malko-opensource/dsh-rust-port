//! Port of `src/host/share-remote.ts`: the `liveshareShares` Remote service (`LiveshareShares`),
//! as a dispatch table over [`OwnerShareOperations`]. Each `@Remote` method takes its one
//! request object (positional argument 0) and forwards it unchanged in the original; here the
//! request is read into the operation's request type first.
//!
//! Known differences (the original forwards whatever JSON arrived; these only matter for a
//! request that breaks the declared types):
//! - A missing request reads as `{}`; a missing or non-string id reads as `""` (so it is
//!   refused as missing), and non-string entries of an id list are dropped.
//! - `accessMode` other than `open`/`selected`, and `sessionMode` other than `view`/`write`,
//!   read as absent (the defaults apply).
//! - `allowsFork` other than a boolean reads as absent.
//! - A `ttlMinutes` that is present but not a number (`null` included for `create`) reads as an
//!   invalid lifetime, which the original also refuses.
//! - `reconnect`'s `undefined` result is `null`.
//! - An unknown method is refused with `"<method>() is not a liveshareShares method"`.

use serde_json::Value;

use super::fork_policy::ViewerSessionMode;
use super::owner_share_operations::{
    CreateShareRequest, OpResult, OperationError, OwnerShareOperations, SetShareCapabilitiesRequest,
    UpdateSharePermissionsRequest,
};
use super::owner_types::AccessMode;
use crate::experimental::liveshare_protocol::js_json::{js_number, js_str, JsJson};

/// The Remote service name (`super(ctx, 'liveshareShares')`).
pub const SERVICE: &str = "liveshareShares";

/// The `@Remote` methods, in the original's declaration order.
pub const METHODS: [&str; 14] = [
    "create",
    "addSessions",
    "list",
    "reconnect",
    "stop",
    "updatePermissions",
    "setCapabilities",
    "capabilities",
    "relay",
    "setRelay",
    "identity",
    "audit",
    "testRelay",
    "testPublish",
];

fn text(request: &Value, key: &str) -> String {
    request.get(key).and_then(js_str).unwrap_or_default().to_owned()
}

fn optional_text(request: &Value, key: &str) -> Option<String> {
    request.get(key).and_then(js_str).map(str::to_owned)
}

fn texts(request: &Value, key: &str) -> Option<Vec<String>> {
    request
        .get(key)?
        .as_array()
        .map(|list| list.iter().filter_map(js_str).map(str::to_owned).collect())
}

fn session_mode(request: &Value) -> Option<ViewerSessionMode> {
    match request.get("sessionMode").and_then(js_str) {
        Some("view") => Some(ViewerSessionMode::View),
        Some("write") => Some(ViewerSessionMode::Write),
        _ => None,
    }
}

/// A present lifetime: its number, or NaN (refused as invalid) for any other value.
fn lifetime(value: &Value) -> f64 {
    js_number(value).unwrap_or(f64::NAN)
}

/// `CreateShareRequest` from the request object.
pub fn create_request(request: &Value) -> CreateShareRequest {
    CreateShareRequest {
        session_id: text(request, "sessionId"),
        session_title: optional_text(request, "sessionTitle"),
        access_mode: match request.get("accessMode").and_then(js_str) {
            Some("open") => Some(AccessMode::Open),
            Some("selected") => Some(AccessMode::Selected),
            _ => None,
        },
        ttl_minutes: request.get("ttlMinutes").map(lifetime),
        allowed_subject_ids: texts(request, "allowedSubjectIds"),
        session_mode: session_mode(request),
        allows_fork: request.get("allowsFork").and_then(Value::as_bool),
    }
}

/// `UpdateSharePermissionsRequest` from the request object.
pub fn update_request(request: &Value) -> UpdateSharePermissionsRequest {
    UpdateSharePermissionsRequest {
        share_id: text(request, "shareId"),
        session_mode: session_mode(request),
        allows_fork: request.get("allowsFork").and_then(Value::as_bool),
        ttl_minutes: request.get("ttlMinutes").map(|v| match v {
            Value::Null => None,
            other => Some(lifetime(other)),
        }),
    }
}

/// `SetShareCapabilitiesRequest` from the request object.
pub fn capabilities_request(request: &Value) -> SetShareCapabilitiesRequest {
    SetShareCapabilitiesRequest {
        share_id: text(request, "shareId"),
        viewer_plugins: request.get("viewerPlugins").cloned().map(JsJson::from_held),
        viewer_plugin_access: request.get("viewerPluginAccess").cloned().map(JsJson::from_held),
    }
}

/// Call one Remote method with its positional arguments (held JSON).
pub async fn call(ops: &OwnerShareOperations, method: &str, args: &[JsJson]) -> OpResult<JsJson> {
    let empty = Value::Object(Default::default());
    let request = args.first().map_or(&empty, JsJson::as_held);
    match method {
        "create" => ops.create(create_request(request)).await,
        "addSessions" => {
            let ids = texts(request, "sessionIds").unwrap_or_default();
            ops.add_sessions(&text(request, "shareId"), &ids).await
        }
        "list" => ops.list().await,
        "reconnect" => ops
            .reconnect(&text(request, "shareId"))
            .await
            .map(|()| JsJson::from_held(Value::Null)),
        "stop" => ops.stop(&text(request, "shareId")).await,
        "updatePermissions" => ops.update_permissions(update_request(request)).await,
        "setCapabilities" => ops.set_capabilities(capabilities_request(request)).await,
        "capabilities" => Ok(ops.capabilities()),
        "relay" => Ok(ops.relay()),
        "setRelay" => match request.get("relayUrl") {
            None => Err(OperationError::Thrown(
                "TypeError: Cannot read properties of undefined (reading 'trim')".into(),
            )),
            Some(Value::Null) => ops.set_relay(None).await,
            Some(value) => match js_str(value) {
                Some(url) => ops.set_relay(Some(url)).await,
                None => Err(OperationError::Thrown(
                    "TypeError: request.relayUrl.trim is not a function".into(),
                )),
            },
        },
        "identity" => ops.identity(optional_text(request, "relay").as_deref()).await,
        "audit" => ops.audit(&text(request, "shareId")).await,
        "testRelay" => ops.test_relay().await,
        "testPublish" => ops.test_publish(&text(request, "sessionId")).await,
        other => Err(OperationError::Thrown(format!(
            "{other}() is not a {SERVICE} method"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_requests_at_their_declared_types() {
        let create = create_request(&json!({"sessionId": "s", "sessionTitle": "T", "accessMode": "selected",
            "ttlMinutes": 10, "allowedSubjectIds": ["a", 1, "b"], "sessionMode": "write", "allowsFork": true}));
        assert_eq!(create, CreateShareRequest {
            session_id: "s".into(), session_title: Some("T".into()), access_mode: Some(AccessMode::Selected),
            ttl_minutes: Some(10.0), allowed_subject_ids: Some(vec!["a".into(), "b".into()]),
            session_mode: Some(ViewerSessionMode::Write), allows_fork: Some(true),
        });
        assert_eq!(create_request(&json!({})), CreateShareRequest::default());
        assert!(create_request(&json!({"ttlMinutes": null})).ttl_minutes.unwrap().is_nan());
        assert_eq!(update_request(&json!({"shareId": "x", "ttlMinutes": null})).ttl_minutes, Some(None));
        assert_eq!(update_request(&json!({"shareId": "x"})).ttl_minutes, None);
        assert!(update_request(&json!({"ttlMinutes": "5"})).ttl_minutes.unwrap().unwrap().is_nan());
        let caps = capabilities_request(&json!({"shareId": "x", "viewerPlugins": null}));
        assert_eq!(caps.viewer_plugins.map(JsJson::into_plain), Some(Value::Null));
        assert_eq!(caps.viewer_plugin_access, None);
        assert_eq!(METHODS.len(), 14);
    }
}
