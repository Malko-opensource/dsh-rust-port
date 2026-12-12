//! Translations of the original package's vitest cases (`tests/protocol-frames.spec.ts`,
//! `share-access-state.spec.ts`, `identity.spec.ts`, `identity-mock.spec.ts`, `entrypoints.spec.ts`).

use serde_json::{json, Map, Value};

use super::identity::*;
use super::*;

const FRAMES: &[(&str, &str)] = &[
    (
        "v1/gateway-to-relay--share-rpc-res",
        include_str!("test_frames/v1/gateway-to-relay--share-rpc-res.json"),
    ),
    (
        "v1/host-to-worker--add-share-minimal",
        include_str!("test_frames/v1/host-to-worker--add-share-minimal.json"),
    ),
    (
        "v1/host-to-worker--add-share",
        include_str!("test_frames/v1/host-to-worker--add-share.json"),
    ),
    (
        "v1/host-to-worker--remove-share",
        include_str!("test_frames/v1/host-to-worker--remove-share.json"),
    ),
    (
        "v1/host-to-worker--share-rpc-response",
        include_str!("test_frames/v1/host-to-worker--share-rpc-response.json"),
    ),
    (
        "v1/relay-to-gateway--share-rpc-cancel",
        include_str!("test_frames/v1/relay-to-gateway--share-rpc-cancel.json"),
    ),
    (
        "v1/relay-to-gateway--share-rpc",
        include_str!("test_frames/v1/relay-to-gateway--share-rpc.json"),
    ),
    (
        "v1/worker-to-host--ready",
        include_str!("test_frames/v1/worker-to-host--ready.json"),
    ),
    (
        "v1/worker-to-host--share-connected",
        include_str!("test_frames/v1/worker-to-host--share-connected.json"),
    ),
    (
        "v1/worker-to-host--share-error",
        include_str!("test_frames/v1/worker-to-host--share-error.json"),
    ),
    (
        "v1/worker-to-host--share-rpc-request",
        include_str!("test_frames/v1/worker-to-host--share-rpc-request.json"),
    ),
    (
        "unknown/gateway-to-relay--status-out-of-range",
        include_str!("test_frames/unknown/gateway-to-relay--status-out-of-range.json"),
    ),
    (
        "unknown/host-to-worker--future-command",
        include_str!("test_frames/unknown/host-to-worker--future-command.json"),
    ),
    (
        "unknown/host-to-worker--unknown-access-mode",
        include_str!("test_frames/unknown/host-to-worker--unknown-access-mode.json"),
    ),
    (
        "unknown/relay-to-gateway--future-frame-type",
        include_str!("test_frames/unknown/relay-to-gateway--future-frame-type.json"),
    ),
    (
        "unknown/relay-to-gateway--id-not-a-positive-integer",
        include_str!("test_frames/unknown/relay-to-gateway--id-not-a-positive-integer.json"),
    ),
    (
        "unknown/relay-to-gateway--share-rpc-without-actor",
        include_str!("test_frames/unknown/relay-to-gateway--share-rpc-without-actor.json"),
    ),
    (
        "unknown/worker-to-host--future-event",
        include_str!("test_frames/unknown/worker-to-host--future-event.json"),
    ),
];

fn frames(directory: &str) -> Vec<Value> {
    FRAMES
        .iter()
        .filter(|(name, _)| name.starts_with(directory))
        .map(|(_, text)| serde_json::from_str(text).unwrap())
        .collect()
}

fn wire_text(recorded: &Value) -> String {
    match recorded.get("text") {
        Some(Value::String(text)) => text.clone(),
        _ => recorded["frame"].to_string(),
    }
}

/// An IPC value as the worker receives it (structured clone of an ordinary object).
fn ipc(value: Value) -> JsJson {
    JsJson::from_plain(value)
}

fn held(frame: Option<JsJson>) -> Option<Value> {
    frame.map(JsJson::into_held)
}

fn parse_frame(direction: &str, text: &str) -> Option<Value> {
    held(match direction {
        "relay->gateway" => parse_relay_frame(text),
        "gateway->relay" => parse_gateway_frame(text),
        "host->worker" => parse_tunnel_worker_command(&ipc(serde_json::from_str(text).unwrap())),
        "worker->host" => parse_tunnel_worker_event(&ipc(serde_json::from_str(text).unwrap())),
        other => panic!("{other}"),
    })
}

fn without_field(frame: &Value, field: &str) -> Value {
    let mut copy = frame.as_object().unwrap().clone();
    copy.shift_remove(field);
    Value::Object(copy)
}

fn with_frame(recorded: &Value, frame: Value) -> Value {
    let mut copy = recorded.as_object().unwrap().clone();
    copy.insert("frame".into(), frame);
    Value::Object(copy)
}

#[test]
fn round_trips_every_current_frame() {
    for recorded in frames("v1/") {
        let dir = recorded["dir"].as_str().unwrap();
        assert_eq!(
            parse_frame(dir, &wire_text(&recorded)),
            Some(recorded["frame"].clone()),
            "{}",
            recorded["note"]
        );
    }
}

#[test]
fn keeps_every_recorded_optional_field_optional() {
    for recorded in frames("v1/") {
        let dir = recorded["dir"].as_str().unwrap();
        if parse_frame(dir, &wire_text(&recorded)).is_none() {
            continue;
        }
        for field in recorded
            .get("optional")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
        {
            let field = field.as_str().unwrap();
            let stripped = without_field(&recorded["frame"], field);
            assert_eq!(
                parse_frame(dir, &wire_text(&with_frame(&recorded, stripped.clone()))),
                Some(stripped)
            );
        }
    }
}

#[test]
fn refuses_unknown_frames_and_answers_them() {
    for recorded in frames("unknown/") {
        let dir = recorded["dir"].as_str().unwrap();
        let text = wire_text(&recorded);
        assert_eq!(parse_frame(dir, &text), None, "{}", recorded["note"]);
        if dir != "relay->gateway" {
            continue;
        }
        let refusal = held(unsupported_frame_refusal(&text));
        match recorded.get("refusal") {
            None | Some(Value::Null) => assert_eq!(refusal, None, "{}", recorded["note"]),
            Some(expected) => {
                let refusal = refusal.unwrap();
                assert_eq!(refusal["type"], "share-rpc-res");
                assert_eq!(refusal["status"], expected["status"]);
                assert_eq!(refusal["body"], expected["body"]);
            }
        }
    }
    for recorded in frames("v1/") {
        if recorded["dir"] == "relay->gateway" {
            assert_eq!(held(unsupported_frame_refusal(&wire_text(&recorded))), None);
        }
    }
}

#[test]
fn keeps_request_identity_fields_required() {
    let request = frames("v1/")
        .into_iter()
        .find(|r| r["dir"] == "relay->gateway" && r["frame"]["type"] == "share-rpc")
        .unwrap();
    for field in ["id", "actor"] {
        let stripped = with_frame(&request, without_field(&request["frame"], field));
        assert_eq!(
            parse_frame("relay->gateway", &wire_text(&stripped)),
            None,
            "{field}"
        );
    }
}

#[test]
fn names_the_share_a_refused_command_was_about() {
    assert_eq!(
        rejected_command_share_id(&ipc(
            json!({"type": "set-share-mode", "shareId": "share-one"})
        ))
        .as_deref(),
        Some("share-one")
    );
    assert_eq!(
        rejected_command_share_id(&ipc(
            json!({"type": "add-share", "share": {"shareId": "share-two"}})
        ))
        .as_deref(),
        Some("share-two")
    );
    assert_eq!(
        rejected_command_share_id(&ipc(json!({"type": "set-share-mode"}))),
        None
    );
    assert_eq!(
        rejected_command_share_id(&ipc(json!({"type": "remove-share", "shareId": ""}))),
        None
    );
    assert_eq!(
        rejected_command_share_id(&ipc(
            json!({"type": "add-share", "share": {"sessionId": "session-one"}})
        )),
        None
    );
    assert_eq!(rejected_command_share_id(&ipc(Value::Null)), None);
    assert_eq!(rejected_command_share_id(&ipc(json!("share-one"))), None);
}

#[test]
fn refuses_malformed_text() {
    for text in [
        "",
        "{",
        "null",
        "[]",
        "\"share-rpc\"",
        "{\"type\":\"share-rpc\"}",
        "{\"id\":1}",
        "{\"type\":\"share-rpc\",\"id\":\"7\"}",
    ] {
        assert_eq!(held(parse_relay_frame(text)), None, "{text}");
        assert_eq!(held(parse_gateway_frame(text)), None, "{text}");
    }
    assert_eq!(LIVESHARE_PROTOCOL_VERSION, 1);
}

fn actor_request(overrides: Value) -> Option<Value> {
    let mut actor =
        json!({"providerId": "example", "tenantId": "tenant-a", "subjectId": "user-one"});
    for (key, value) in overrides.as_object().unwrap() {
        actor
            .as_object_mut()
            .unwrap()
            .insert(key.clone(), value.clone());
    }
    let text = json!({"type": "share-rpc", "id": 1, "body": {}, "actor": actor}).to_string();
    held(parse_gateway_frame(&text).or_else(|| parse_relay_frame(&text)))
}

#[test]
fn additive_wire_fields_reject_invalid_values() {
    assert_eq!(
        actor_request(json!({})).unwrap()["actor"]["subjectId"],
        "user-one"
    );
    assert_eq!(actor_request(json!({"credential": 123})), None);
    assert_eq!(
        actor_request(json!({"displayName": "许翰翔"})).unwrap()["actor"]["displayName"],
        "许翰翔"
    );
    assert_eq!(actor_request(json!({"displayName": ""})), None);
    assert_eq!(actor_request(json!({"displayName": 7})), None);

    let share = json!({
        "shareId": "share", "sessionId": "session", "sessionTitle": "Source", "accessMode": "selected",
        "relay": "wss://relay.test", "gatewayToken": "token", "ownerDisplayName": "Owner", "allowedSubjectIds": [],
    });
    let token = "12345678-1234-4123-8123-123456789abc";
    let mut bogus = share.clone();
    bogus["connection"] = json!({"mode": "bogus"});
    assert_eq!(
        held(parse_tunnel_worker_command(&ipc(
            json!({"type": "add-share", "registrationToken": token, "share": bogus})
        ))),
        None
    );
    let parsed = parse_tunnel_worker_command(&ipc(
        json!({"type": "add-share", "registrationToken": token, "share": share}),
    ))
    .unwrap();
    assert_eq!(parsed["share"]["connection"], json!({"mode": "relay"}));
}

fn access_state() -> Value {
    json!({"type": "share-access-state", "version": 12, "accessMode": "selected",
        "allowedSubjectIds": ["identity-key"], "sessionMode": "write", "expiresAt": "2026-10-09T00:00:00Z"})
}

fn merged(base: &Value, extra: Value) -> Value {
    let mut out: Map<String, Value> = base.as_object().unwrap().clone();
    for (key, value) in extra.as_object().unwrap() {
        out.insert(key.clone(), value.clone());
    }
    Value::Object(out)
}

#[test]
fn accepts_lifecycle_snapshots_without_an_rpc_id() {
    let state = access_state();
    let token = "12345678-1234-4123-8123-123456789abc";
    assert_eq!(
        held(parse_relay_frame(&state.to_string())),
        Some(state.clone())
    );
    let event = merged(
        &state,
        json!({"registrationToken": token, "shareId": "share"}),
    );
    assert_eq!(
        held(parse_tunnel_worker_event(&ipc(event.clone()))),
        Some(event.clone())
    );
    assert_eq!(held(parse_gateway_frame(&state.to_string())), None);
    assert!(LIVESHARE_CAPABILITIES.contains(&"share-access-state"));
}

#[test]
fn refuses_malformed_authority_fields() {
    let token = "12345678-1234-4123-8123-123456789abc";
    for fields in [
        json!({"version": -1}),
        json!({"version": 0.5}),
        json!({"accessMode": "future"}),
        json!({"sessionMode": "future"}),
        json!({"allowedSubjectIds": [1]}),
        json!({"allowedSubjectIds": [""]}),
        json!({"expiresAt": "not-a-time"}),
    ] {
        let state = merged(&access_state(), fields.clone());
        assert_eq!(
            held(parse_relay_frame(&state.to_string())),
            None,
            "{fields}"
        );
        let event = merged(
            &state,
            json!({"registrationToken": token, "shareId": "share"}),
        );
        assert_eq!(
            held(parse_tunnel_worker_event(&ipc(event))),
            None,
            "{fields}"
        );
    }
}

fn triple(provider: &str, tenant: &str, subject: &str) -> IdentityTriple {
    IdentityTriple {
        provider_id: provider.into(),
        tenant_id: tenant.into(),
        subject_id: subject.into(),
    }
}

#[test]
fn derives_one_stable_encoded_identity_key() {
    let actor = IdentityActor {
        provider_id: "example".into(),
        tenant_id: "tenant/a".into(),
        subject_id: "user:one".into(),
        display_name: "Alice".into(),
        avatar_url: None,
    };
    assert_eq!(identity_key_of(&actor), "example:tenant%2Fa:user%3Aone");
    assert_eq!(
        identity_key_of(&actor),
        identity_key_of(&triple("example", "tenant/a", "user:one"))
    );
    assert_eq!(
        identity_from_key(&identity_key_of(&actor)),
        Some(triple("example", "tenant/a", "user:one"))
    );
    assert_eq!(identity_from_key("example:only-two"), None);
    assert_eq!(identity_from_key("example:%E0%A4%A:user"), None);
    assert_eq!(
        identity_key_of(&triple("example", "", "user")),
        "example::user"
    );
    assert_eq!(identity_from_key("example::user"), None);
    assert_eq!(identity_key_of(&triple("p", "t", "s")), "p:t:s");
    assert_eq!(identity_from_key("p:t:s"), Some(triple("p", "t", "s")));
    assert_eq!(identity_from_key("p:t"), None);
    assert_eq!(identity_from_key("p::s"), None);
}

#[test]
fn fills_the_placeholder_tenant_only_for_a_provider_that_issues_none() {
    let p = IDENTITY_TENANT_PLACEHOLDER;
    assert_eq!(
        normalize_identity(&triple("example", "", "user"), p),
        Some(triple("example", "default", "user"))
    );
    assert_eq!(
        normalize_identity(&triple("example", "tenant-a", "user"), p),
        Some(triple("example", "tenant-a", "user"))
    );
    assert_eq!(normalize_identity(&triple("", "", "user"), p), None);
    assert_eq!(normalize_identity(&triple("example", "", ""), p), None);
    assert_eq!(normalize_identity(&triple("example", "", "user"), ""), None);
    assert_eq!(
        normalize_identity(&triple("example", "", "user"), "tenant-b"),
        Some(triple("example", "tenant-b", "user"))
    );
    assert_eq!(
        require_identity_tenant(&triple("example", "tenant-a", "user")),
        Some(triple("example", "tenant-a", "user"))
    );
    assert_eq!(
        require_identity_tenant(&triple("example", "", "user")),
        None
    );
    assert_eq!(
        require_identity_tenant(&triple("", "tenant-a", "user")),
        None
    );
    assert_eq!(
        require_identity_tenant(&triple("example", "tenant-a", "")),
        None
    );
}

fn persona(id: &str) -> MockIdentityPersona {
    MockIdentityPersona {
        id: id.into(),
        tenant_id: None,
        display_name: None,
        avatar_url: None,
    }
}

#[test]
fn mock_identity_provider() {
    assert!(MockIdentityProvider::new("", vec![persona("a")]).is_err());
    assert!(MockIdentityProvider::new("mock", vec![]).is_err());
    let provider = MockIdentityProvider::new(
        "mock",
        vec![
            MockIdentityPersona {
                display_name: Some("Alice".into()),
                avatar_url: Some("https://a.test/a.png".into()),
                ..persona("alice")
            },
            persona("bob"),
        ],
    )
    .unwrap();
    let url = provider
        .authorization_url(&IdentityAuthorizationRequest {
            state: "s 1".into(),
            redirect_uri: "https://relay.test/cb?code=x&keep=1&code=y".into(),
            scopes: vec![],
            login_hint: None,
        })
        .unwrap();
    assert_eq!(
        url.as_str(),
        "https://relay.test/cb?code=alice&keep=1&state=s+1"
    );
    let actor = provider
        .exchange(&IdentityExchangeRequest {
            code: "alice".into(),
            redirect_uri: String::new(),
        })
        .unwrap();
    assert_eq!(
        (actor.tenant_id.as_str(), actor.display_name.as_str()),
        ("mock", "Alice")
    );
    assert_eq!(actor.avatar_url.as_deref(), Some("https://a.test/a.png"));
    let bob = provider
        .exchange(&IdentityExchangeRequest {
            code: "bob".into(),
            redirect_uri: String::new(),
        })
        .unwrap();
    assert_eq!((bob.display_name.as_str(), bob.avatar_url), ("bob", None));
    assert_eq!(
        provider
            .exchange(&IdentityExchangeRequest {
                code: "eve".into(),
                redirect_uri: String::new()
            })
            .unwrap_err(),
        "mock identity callback code is unknown"
    );
}

#[test]
fn viewer_states_and_carrier_script() {
    assert_eq!(
        viewer_state_reach(ViewerState::OwnerOffline),
        ViewerStateReach::Retryable
    );
    assert_eq!(
        viewer_state_reach(ViewerState::ShareStopped),
        ViewerStateReach::Terminal
    );
    assert_eq!(
        ViewerState::from_name("relay-unreachable"),
        Some(ViewerState::RelayUnreachable)
    );
    let options = ViewerCarrierOptions {
        base_path: "/r".into(),
        share_id: "</script><b>".into(),
        session_id: "s".into(),
        read_timeout_ms: 30000.0,
    };
    let script = viewer_carrier_script("function f(o){}", &options);
    assert_eq!(
        script,
        r#"(function f(o){})({"basePath":"/r","shareId":"\u003c/script>\u003cb>","sessionId":"s","readTimeoutMs":30000});"#
    );
    assert_eq!(
        viewer_request_fields(&ipc(json!({"op": "call", "id": 7}))),
        ("call".into(), "7".into())
    );
    assert_eq!(
        viewer_request_fields(&ipc(json!({"id": 1.5}))),
        ("unknown".into(), "1.5".into())
    );
    assert_eq!(
        viewer_request_fields(&ipc(json!(null))),
        ("unknown".into(), "-".into())
    );
}

#[test]
fn mock_identity_provider_original_cases() {
    let personas = || {
        vec![
            MockIdentityPersona {
                id: "alice".into(),
                tenant_id: Some("tenant-a".into()),
                display_name: Some("Alice".into()),
                avatar_url: Some("https://avatar.example/alice.png".into()),
            },
            persona("bob"),
        ]
    };
    assert_eq!(
        MockIdentityProvider::new("", personas()).unwrap_err(),
        "mock identity provider id must not be empty"
    );
    let provider = MockIdentityProvider::new("mock", personas()).unwrap();
    assert!(provider.scopes.is_empty());
    let url = provider
        .authorization_url(&IdentityAuthorizationRequest {
            redirect_uri: "https://relay.example/__liveshare/auth/callback?existing=1".into(),
            state: "state-7".into(),
            scopes: vec![],
            login_hint: Some("bob".into()),
        })
        .unwrap();
    assert_eq!(url.path(), "/__liveshare/auth/callback");
    let pairs: Vec<(String, String)> = url.query_pairs().into_owned().collect();
    assert_eq!(
        pairs,
        [("existing", "1"), ("code", "bob"), ("state", "state-7")]
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
    );
    let exchanged = provider
        .exchange(&IdentityExchangeRequest {
            code: "alice".into(),
            redirect_uri: String::new(),
        })
        .unwrap();
    assert_eq!(
        exchanged,
        IdentityActor {
            provider_id: "mock".into(),
            tenant_id: "tenant-a".into(),
            subject_id: "alice".into(),
            display_name: "Alice".into(),
            avatar_url: Some("https://avatar.example/alice.png".into()),
        }
    );
    let empty = MockIdentityProvider::new("mock", vec![persona("")]).unwrap();
    assert_eq!(
        empty
            .exchange(&IdentityExchangeRequest {
                code: String::new(),
                redirect_uri: String::new()
            })
            .unwrap_err(),
        "mock identity persona id must not be empty"
    );
}

/// Review fix: the served carrier is the pinned installer, byte-equal to Node's
/// `viewerCarrierScript` for the recorded options, and (when Node is on PATH) it installs the
/// viewer global plus a transport with `fetch` and `openStream`.
#[test]
fn pinned_viewer_carrier_matches_node_and_installs_a_working_transport() {
    let cases: Value =
        serde_json::from_str(include_str!("test_frames/viewer_carrier_scripts.json")).unwrap();
    let cases = cases.as_array().unwrap();
    assert_eq!(cases.len(), 3);
    for case in cases {
        let o = &case["options"];
        let options = ViewerCarrierOptions {
            base_path: o["basePath"].as_str().unwrap().into(),
            share_id: o["shareId"].as_str().unwrap().into(),
            session_id: o["sessionId"].as_str().unwrap().into(),
            read_timeout_ms: o["readTimeoutMs"].as_f64().unwrap(),
        };
        let script = pinned_viewer_carrier_script(&options);
        assert_eq!(script, case["script"].as_str().unwrap());
        assert!(!script.contains("</script>"));
    }
    let options = ViewerCarrierOptions {
        base_path: String::new(),
        share_id: "</script><b>".into(),
        session_id: "fx-alpha".into(),
        read_timeout_ms: 30000.0,
    };
    let script = pinned_viewer_carrier_script(&options);
    let check = format!(
        "globalThis.fetch = async () => {{ throw new Error('unused') }};\n{script}\n\
         const v = globalThis.__DSH_LIVESHARE_VIEWER__; const t = globalThis.__DSH_TRANSPORT__;\n\
         process.stdout.write(JSON.stringify([v, typeof t?.fetch, typeof t?.openStream]));"
    );
    let Ok(output) = std::process::Command::new("node")
        .args(["-e", &check])
        .output()
    else {
        eprintln!("node is not on PATH; skipped executing the carrier");
        return;
    };
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let seen: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        seen,
        json!([{"basePath": "", "shareId": "</script><b>", "sessionId": "fx-alpha"}, "function", "function"])
    );
}

/// Review fix: an unknown request whose ignored extension nests past serde's recursion limit is
/// still refused with 501 (the original's `JSON.parse` has no nesting limit).
#[test]
fn deep_ignored_fields_still_get_the_unsupported_frame_refusal() {
    let depth = 5000;
    let deep = format!("{}{}", "[".repeat(depth), "]".repeat(depth));
    let text = format!(r#"{{"type":"share-future","id":7,"extension":{deep}}}"#);
    let refusal = unsupported_frame_refusal(&text).expect("refused");
    assert_eq!(
        *refusal,
        json!({"type": "share-rpc-res", "id": 7, "status": 501, "body": {"error": "unsupported-frame"}})
    );
    let deep_object = format!("{}1{}", r#"{"a":"#.repeat(depth), "}".repeat(depth));
    let text = format!(r#"{{"id":8,"x":{deep_object},"type":"share-future"}}"#);
    assert_eq!(unsupported_frame_refusal(&text).unwrap()["id"], 8);
    // A deep request of a type this build answers or cancels, or deep non-JSON, gets no refusal.
    let text = format!(r#"{{"type":"share-rpc-cancel","id":7,"extension":{deep}}}"#);
    assert_eq!(held(unsupported_frame_refusal(&text)), None);
    let broken = format!(
        r#"{{"type":"share-future","id":7,"extension":{}}}"#,
        "[".repeat(depth)
    );
    assert_eq!(held(unsupported_frame_refusal(&broken)), None);
    assert_eq!(
        held(unsupported_frame_refusal(
            r#"{"type":"share-future","id":7,}"#
        )),
        None
    );
    // Codex a3: an ignored `1e400` member neither drops the frame nor the refusal, and a refusal
    // reads the frame itself, not an empty stand-in.
    let big = r#"{"type":"share-rpc-cancel","id":7,"extension":1e400}"#;
    assert_eq!(parse_relay_frame(big).unwrap()["id"], 7);
    let big = r#"{"type":"share-future","id":9,"extension":[1e400,"\ud83d"]}"#;
    assert_eq!(unsupported_frame_refusal(big).unwrap()["id"], 9);
    // A repeated key keeps its last value, as JSON.parse does.
    let text = format!(r#"{{"type":"share-rpc-cancel","id":7,"x":{deep},"type":"share-future"}}"#);
    assert_eq!(unsupported_frame_refusal(&text).unwrap()["status"], 501);
}

/// Review fix: integers at the i64 lower bound are refused like any other unsafe integer, without
/// overflowing.
#[test]
fn refuses_unsafe_integers_at_the_signed_lower_bound() {
    for min in ["-9223372036854775808", "-9007199254740992"] {
        assert_eq!(
            held(parse_relay_frame(&format!(
                r#"{{"type":"share-rpc-cancel","id":{min}}}"#
            ))),
            None
        );
        assert_eq!(
            safe_integer(Some(&serde_json::from_str(min).unwrap())),
            None
        );
    }
    assert_eq!(
        safe_integer(Some(&json!(-9_007_199_254_740_991i64))),
        Some(-9_007_199_254_740_991)
    );
}

/// Review fix: frames leave with JavaScript number semantics, as
/// `JSON.stringify(JSON.parse(text))` writes them in Node.
#[test]
fn sends_frames_with_javascript_number_semantics() {
    struct Socket(Vec<String>);
    impl FrameSocket for Socket {
        fn ready_state(&self) -> u16 {
            SOCKET_OPEN
        }
        fn send(&mut self, data: String) {
            self.0.push(data);
        }
    }
    let frame = super::js_json::parse(
        r#"{"type":"share-rpc-res","id":1,"status":200,"body":{"a":9007199254740993,"b":1e21,"c":2.0,"d":-0,"e":0.1,"f":[1.5e-7,123456789012345678901234567890,"<"]}}"#,
    )
    .unwrap();
    let mut socket = Socket(Vec::new());
    send_frame(&mut socket, &frame).unwrap();
    // Node: JSON.stringify(JSON.parse(<same text>))
    assert_eq!(
        socket.0,
        [
            r#"{"type":"share-rpc-res","id":1,"status":200,"body":{"a":9007199254740992,"b":1e+21,"c":2,"d":0,"e":0.1,"f":[1.5e-7,1.2345678901234568e+29,"<"]}}"#
        ]
    );
}

#[test]
fn deep_ignored_extensions_do_not_drop_served_frames() {
    // The pinned package accepts a 160-level ignored extension on a cancel and a response.
    let deep = format!("{}{}", "[".repeat(160), "]".repeat(160));
    let cancel = format!(r#"{{"type":"share-rpc-cancel","id":7,"extension":{deep}}}"#);
    let frame = parse_relay_frame(&cancel).expect("cancel kept");
    assert_eq!(frame["type"], "share-rpc-cancel");
    assert_eq!(frame["id"], 7);
    let body = format!("{}1{}", r#"{"a":"#.repeat(160), "}".repeat(160));
    let response = format!(
        r#"{{"type":"share-rpc-res","id":7,"status":200,"body":{body},"extension":{deep}}}"#
    );
    let frame = parse_gateway_frame(&response).expect("response kept");
    assert_eq!(frame["status"], 200);
    assert_eq!(super::js_json::stringify_held(&frame["body"]), body);
    // Text that is not JSON is still dropped, however deep.
    let broken = format!(
        r#"{{"type":"share-rpc-cancel","id":7,"extension":{}}}"#,
        "[".repeat(160)
    );
    assert_eq!(held(parse_relay_frame(&broken)), None);
}

/// Codex a4: a retained `share-rpc-res` body of any depth round-trips as in Node (2,200 levels,
/// then 42), and plain text built in Rust is never sent as a lone unit.
#[test]
fn deep_bodies_and_plain_text_leave_as_node_writes_them() {
    struct Socket(Vec<String>);
    impl FrameSocket for Socket {
        fn ready_state(&self) -> u16 {
            SOCKET_OPEN
        }
        fn send(&mut self, data: String) {
            self.0.push(data);
        }
    }
    let body = format!("{}42{}", "[".repeat(2_200), "]".repeat(2_200));
    let response = format!(r#"{{"type":"share-rpc-res","id":7,"status":200,"body":{body}}}"#);
    let frame = parse_gateway_frame(&response).expect("response kept");
    let mut socket = Socket(Vec::new());
    send_frame(&mut socket, &frame).unwrap();
    assert_eq!(socket.0, [response]);
    drop(frame);

    let literal = "\u{FDD0}\u{F0000}";
    let command = ipc(
        json!({"type": "share-rpc-response", "registrationToken": "12345678-1234-4123-8123-123456789abc",
        "token": "t", "id": 3, "shareId": "s", "status": 200, "body": {"title": literal}}),
    );
    let parsed = parse_tunnel_worker_command(&command).unwrap();
    assert_eq!(
        super::js_json::stringify(&parsed),
        format!(
            r#"{{"type":"share-rpc-response","registrationToken":"12345678-1234-4123-8123-123456789abc","token":"t","id":3,"shareId":"s","status":200,"body":{{"title":"{literal}"}}}}"#
        )
    );
    // A lone unit read from the wire still leaves as its escape.
    let lone =
        parse_gateway_frame(r#"{"type":"share-rpc-res","id":1,"status":200,"body":"\ud800"}"#)
            .unwrap();
    assert!(super::js_json::stringify(&lone).ends_with(r#""body":"\ud800"}"#));
}

/// Codex a5: a refused gateway frame with a deep body drops it without recursion, and a held
/// `Infinity` is not a string to the frame checks (`typeof credential === 'string'`).
#[test]
fn refused_deep_frames_and_infinite_strings() {
    let body = format!("{}1{}", "[".repeat(100_000), "]".repeat(100_000));
    for status in ["99", "600", "\"200\""] {
        let text = format!(r#"{{"type":"share-rpc-res","id":7,"status":{status},"body":{body}}}"#);
        assert!(parse_gateway_frame(&text).is_none(), "{status}");
    }
    let request = |credential: &str| {
        format!(
            r#"{{"type":"share-rpc","id":1,"body":{{}},"actor":{{"providerId":"example","tenantId":"tenant-a","subjectId":"user-one","credential":{credential}}}}}"#
        )
    };
    assert!(parse_relay_frame(&request(r#""token""#)).is_some());
    assert!(parse_relay_frame(&request("1e400")).is_none());
    assert_eq!(
        held(unsupported_frame_refusal(r#"{"type":1e400,"id":3}"#)),
        None
    );
}

/// Codex a4: `1e400` is `Infinity`, so a viewer request with that id logs stream `Infinity`.
#[test]
fn an_infinite_stream_id_logs_as_infinity() {
    let body = super::js_json::parse(r#"{"op":"call","id":1e400}"#).unwrap();
    assert_eq!(
        viewer_request_fields(&body),
        ("call".into(), "Infinity".into())
    );
    let body = super::js_json::parse(r#"{"op":1e400,"id":-1e400}"#).unwrap();
    assert_eq!(
        viewer_request_fields(&body),
        ("unknown".into(), "-Infinity".into())
    );
}
