//! Translations of the original package's vitest cases for the ported modules:
//! `gateway-registration-url.spec.ts`, `relay-url.spec.ts`, `readonly-fork-ceiling.spec.ts`,
//! `readonly-fork-policy.spec.ts`, `owner-identity.client.spec.ts` (label cases),
//! `endpoint-classification.spec.ts`, `host-viewer-principal.spec.ts`,
//! `tunnel-worker-gateway-refusal.spec.ts` (relayRefusal cases).

use serde_json::{json, Value};

use super::base64_url::*;
use super::endpoint_classification::*;
use super::fork_policy::*;
use super::owner_identity::*;
use super::registration_url::registration_url;
use super::relay_url::*;
use super::retry_backoff::*;
use super::shared_tools::*;
use super::viewer_principal::*;
use crate::experimental::liveshare_protocol::{LIVESHARE_CAPABILITIES, LIVESHARE_OWNER_PLATFORMS};

fn minimal() -> Value {
    json!({
        "shareId": "share-one", "sessionId": "session-one", "sessionTitle": "Review the migration",
        "accessMode": "open", "relay": "https://relay.example", "gatewayToken": "token-one",
        "ownerDisplayName": "Owner", "allowedSubjectIds": [],
    })
}

fn with(base: Value, extra: Value) -> Value {
    let mut out = base.as_object().unwrap().clone();
    for (k, v) in extra.as_object().unwrap() {
        out.insert(k.clone(), v.clone());
    }
    Value::Object(out)
}

fn param(url: &url::Url, key: &str) -> Option<String> {
    url.query_pairs()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.into_owned())
}

#[test]
fn registration_handshake() {
    let url = registration_url(&minimal()).unwrap();
    assert_eq!(url.origin().ascii_serialization(), "wss://relay.example");
    assert_eq!(url.scheme(), "wss");
    assert_eq!(url.path(), "/__tunnel_gateway__");
    assert_eq!(param(&url, "protocolVersion").as_deref(), Some("1"));
    assert_eq!(
        param(&url, "capabilities"),
        Some(LIVESHARE_CAPABILITIES.join(","))
    );

    let url = registration_url(&with(
        minimal(),
        json!({"relay": "https://relay.example/liveshare/"}),
    ))
    .unwrap();
    assert_eq!(url.path(), "/liveshare/__tunnel_gateway__");
    let url = registration_url(&with(minimal(), json!({"relay": "http://relay.example"}))).unwrap();
    assert_eq!(
        (url.scheme(), url.origin().ascii_serialization().as_str()),
        ("ws", "ws://relay.example")
    );

    let url = registration_url(&with(minimal(), json!({"accessMode": "selected"}))).unwrap();
    for (key, value) in [
        ("shareId", "share-one"),
        ("sessionId", "session-one"),
        ("sessionTitle", "Review the migration"),
        ("accessMode", "selected"),
        ("ownerDisplayName", "Owner"),
    ] {
        assert_eq!(param(&url, key).as_deref(), Some(value));
    }
    let url = registration_url(&minimal()).unwrap();
    for absent in [
        "sessionMode",
        "allowsFork",
        "dshVersion",
        "platform",
        "ownerInstanceId",
        "expiresAt",
        "ownerProviderId",
        "ownerTenantId",
        "allowedSubjectId",
        "ownerFeishuId",
        "ownerFeishuIdType",
    ] {
        assert_eq!(param(&url, absent), None, "{absent}");
    }
    for platform in LIVESHARE_OWNER_PLATFORMS {
        let url = registration_url(&with(minimal(), json!({"platform": platform}))).unwrap();
        assert_eq!(param(&url, "platform").as_deref(), Some(platform));
    }
    let url = registration_url(&with(minimal(), json!({
        "sessionMode": "write", "allowsFork": true, "dshVersion": "0.2.0-rc.2", "ownerInstanceId": "instance-one",
        "expiresAt": "2026-10-03T00:00:00.000Z", "ownerProviderId": "feishu", "ownerTenantId": "tenant-a",
        "allowedSubjectIds": ["ou_viewer", "feishu:tenant-a:ou_other"],
    }))).unwrap();
    for (key, value) in [
        ("sessionMode", "write"),
        ("allowsFork", "1"),
        ("dshVersion", "0.2.0-rc.2"),
        ("ownerInstanceId", "instance-one"),
        ("expiresAt", "2026-10-03T00:00:00.000Z"),
        ("ownerProviderId", "feishu"),
        ("ownerTenantId", "tenant-a"),
    ] {
        assert_eq!(param(&url, key).as_deref(), Some(value), "{key}");
    }
    let subjects: Vec<String> = url
        .query_pairs()
        .filter(|(k, _)| k == "allowedSubjectId")
        .map(|(_, v)| v.into_owned())
        .collect();
    assert_eq!(subjects, ["ou_viewer", "feishu:tenant-a:ou_other"]);
    let url = registration_url(&with(minimal(), json!({"allowsFork": false}))).unwrap();
    assert_eq!(param(&url, "allowsFork"), None);
}

#[test]
fn normalizes_relay_urls() {
    assert_eq!(
        normalize_relay_url("https://relay.example.com/team/liveshare/?a=1#x").unwrap(),
        "https://relay.example.com/team/liveshare"
    );
    assert_eq!(
        normalize_relay_url("http://127.0.0.1:37900///").unwrap(),
        "http://127.0.0.1:37900"
    );
    assert!(normalize_relay_url("")
        .unwrap_err()
        .contains("must not be empty"));
    assert!(normalize_relay_url("/relative")
        .unwrap_err()
        .contains("absolute URL"));
    assert!(normalize_relay_url("ftp://relay.example.com")
        .unwrap_err()
        .contains("http or https"));
    assert!(normalize_relay_url("https://user:pass@relay.example.com")
        .unwrap_err()
        .contains("credentials"));
    assert_eq!(
        relay_endpoint("https://relay.example.com/team/").unwrap(),
        RelayEndpoint {
            origin: "https://relay.example.com".into(),
            base_path: "/team".into()
        }
    );
}

fn tool_use(tool: &str) -> ForkToolRequest {
    ForkToolRequest {
        child_session_id: "child-1".into(),
        session_id: "child-1".into(),
        tool: tool.into(),
    }
}

#[test]
fn read_only_fork_ceiling_decides_per_use() {
    let ceiling = read_only_fork_ceiling();
    for tool in ceiling.allowed_tools.clone() {
        assert_eq!(fork_tool_decision(Some(&ceiling), &tool_use(tool)), Ok(()));
    }
    for tool in [
        "bash",
        "write",
        "edit",
        "settings-write",
        "plugin-self-modification",
        "subagent",
    ] {
        assert_eq!(
            fork_tool_decision(Some(&ceiling), &tool_use(tool))
                .unwrap_err()
                .0,
            "fork-tool-not-permitted"
        );
    }
    let other = ForkToolRequest {
        session_id: "other-child".into(),
        ..tool_use("read")
    };
    assert_eq!(
        fork_tool_decision(Some(&ceiling), &other).unwrap_err().0,
        "fork-child-mismatch"
    );
    assert_eq!(
        fork_tool_decision(None, &tool_use("read")).unwrap_err().0,
        "fork-ceiling-uninstalled"
    );
}

fn share() -> ForkShareState {
    ForkShareState {
        share_id: "share-1".into(),
        session_ids: vec!["session-1".into()],
        allows_fork: true,
        viewer_admitted: true,
        session_mode: None,
        stopped: false,
        expires_at: None,
    }
}

fn request() -> ForkRequest {
    ForkRequest {
        share_id: "share-1".into(),
        source_session_id: "session-1".into(),
        at_seq: None,
        request_key: "retry-key".into(),
    }
}

fn refusal(decision: ForkDecision) -> &'static str {
    match decision {
        ForkDecision::Refused { code, .. } => code,
        ForkDecision::Allowed { .. } => "ok",
    }
}

#[test]
fn read_only_fork_authorization() {
    assert_eq!(
        parse_session_mode(Some(&json!("view"))),
        Some(ViewerSessionMode::View)
    );
    assert_eq!(
        parse_session_mode(Some(&json!("write"))),
        Some(ViewerSessionMode::Write)
    );
    for absent in [
        None,
        Some(json!(null)),
        Some(json!("owner")),
        Some(json!(3)),
    ] {
        assert_eq!(parse_session_mode(absent.as_ref()), None);
    }
    assert!(mode_allows_session_write(ViewerSessionMode::Write));
    assert!(!mode_allows_session_write(ViewerSessionMode::View));

    assert_eq!(
        refusal(decide_fork(None, &request(), 0.0)),
        "share-not-found"
    );
    assert_eq!(
        decide_fork(Some(&share()), &request(), 0.0),
        ForkDecision::Allowed {
            boundary: 0.0,
            ceiling: read_only_fork_ceiling(),
            request_key: "retry-key".into()
        }
    );
    for at in [7.0, 43.0] {
        let ForkDecision::Allowed { boundary, .. } = decide_fork(
            Some(&share()),
            &ForkRequest {
                at_seq: Some(at),
                ..request()
            },
            0.0,
        ) else {
            panic!()
        };
        assert_eq!(boundary, at);
    }
    assert_eq!(
        refusal(decide_fork(
            Some(&ForkShareState {
                allows_fork: false,
                ..share()
            }),
            &request(),
            0.0
        )),
        "fork-not-permitted"
    );
    assert_eq!(
        refusal(decide_fork(
            Some(&ForkShareState {
                viewer_admitted: false,
                ..share()
            }),
            &request(),
            0.0
        )),
        "viewer-not-authorized"
    );
    let multi = ForkShareState {
        session_ids: vec!["session-1".into(), "session-2".into()],
        ..share()
    };
    assert_eq!(
        refusal(decide_fork(
            Some(&multi),
            &ForkRequest {
                source_session_id: "session-2".into(),
                ..request()
            },
            0.0
        )),
        "ok"
    );
    assert_eq!(
        refusal(decide_fork(
            Some(&multi),
            &ForkRequest {
                source_session_id: "session-3".into(),
                ..request()
            },
            0.0
        )),
        "source-session-mismatch"
    );
    assert_eq!(
        refusal(decide_fork(
            Some(&share()),
            &ForkRequest {
                source_session_id: "session-2".into(),
                ..request()
            },
            0.0
        )),
        "source-session-mismatch"
    );
    assert_eq!(
        refusal(decide_fork(
            Some(&ForkShareState {
                stopped: true,
                ..share()
            }),
            &request(),
            0.0
        )),
        "share-stopped"
    );
    let expired = ForkShareState {
        expires_at: Some("2026-09-11T00:00:00.000Z".into()),
        ..share()
    };
    assert_eq!(
        refusal(decide_fork(Some(&expired), &request(), 1_789_084_801_000.0)),
        "share-expired"
    );

    let ceiling = read_only_fork_ceiling();
    assert!(ceiling.read_only);
    assert_eq!(
        ceiling.allowed_tools,
        [
            "read",
            "read_image",
            "glob",
            "grep",
            "present",
            "todo_write",
            "skill",
            "web_search",
            "web_fetch",
            "run_code"
        ]
    );
    let write = write_fork_ceiling();
    assert_eq!(
        write.allowed_tools,
        [ceiling.allowed_tools.clone(), vec!["edit", "write"]].concat()
    );
    for denied in [
        "bash",
        "pwsh",
        "cua",
        "plugin_manager",
        "schedule_create",
        "write",
        "edit",
    ] {
        assert!(ceiling.denied_capabilities.contains(&denied));
        assert!(!ceiling.allowed_tools.contains(&denied));
    }
    assert!(
        !write.denied_capabilities.contains(&"write")
            && !write.denied_capabilities.contains(&"edit")
    );
    assert!(write.denied_capabilities.contains(&"bash"));
}

#[test]
fn shared_tool_paths() {
    let described = describe_shared_tool("read", &json!({"file_path": "a.txt"}));
    assert_eq!(described.paths, Some(vec!["a.txt".to_owned()]));
    assert_eq!(
        describe_shared_tool("read", &json!({"file_path": ""})).paths,
        None
    );
    assert_eq!(describe_shared_tool("bash", &json!({})).paths, None);
    assert_eq!(
        describe_shared_tool("todo_write", &json!(null)),
        SharedToolPaths {
            paths: Some(vec![]),
            no_file_effect: true
        }
    );
    let grep = describe_shared_tool("grep", &json!({"pattern": "x"}));
    assert_eq!(
        with_default_search_root(grep, "grep", "/ws").paths,
        Some(vec!["/ws".to_owned()])
    );
    let present = shared_tool_profile("present").unwrap();
    let args = json!({"files": [{"path": "a", "title": "A"}, {"path": "b"}], "note": 1});
    let call = present.call(args.as_object().unwrap()).unwrap();
    assert_eq!(call.paths, ["a", "b"]);
    assert_eq!(
        Value::Object(call.rewrite(&["/ws/a".into(), "/ws/b".into()])),
        json!({"files": [{"path": "/ws/a", "title": "A"}, {"path": "/ws/b"}], "note": 1})
    );
    assert_eq!(
        shared_edit_arguments(&json!({"file_path": "f", "old_string": "a", "new_string": "a"})),
        None
    );
    assert!(
        shared_edit_arguments(
            &json!({"file_path": "f", "old_string": "a", "new_string": "", "replace_all": true})
        )
        .unwrap()
        .replace_all
    );
}

#[test]
fn identity_labels_and_relay_refusals() {
    assert_eq!(
        identity_subject_label("feishu:tenant:ou_9f2c4d"),
        "ou_9f2c4d"
    );
    assert_eq!(identity_subject_label("short"), "short");
    assert_eq!(identity_subject_label("feishu:tenant:"), "feishu:tenant:");
    assert_eq!(identity_subject_label(""), "");
    for status in [401.0, 403.0, 410.0, 426.0, 404.0] {
        assert_eq!(
            relay_refusal(Some(status)),
            Some(format!("relay refused registration status={status}"))
        );
    }
    for status in [Some(500.0), Some(429.0), None] {
        assert_eq!(relay_refusal(status), None);
    }
    let next = retry_backoff_next(INITIAL_RETRY_BACKOFF, RETRY_BACKOFF_MAX_MS);
    assert_eq!((next.delay_ms, next.attempt), (1000.0, 1.0));
    let capped = retry_backoff_next(
        RetryBackoff {
            delay_ms: 8000.0,
            attempt: 4.0,
        },
        RESTART_BACKOFF_MAX_MS,
    );
    assert_eq!((capped.delay_ms, capped.attempt), (10_000.0, 5.0));
    assert_eq!(retry_backoff_settled(), INITIAL_RETRY_BACKOFF);
    assert_eq!(base64_url(&[0xfb, 0xff]), "-_8");
    assert_eq!(from_base64_url("-_8"), [0xfb, 0xff]);
}

#[test]
fn viewer_endpoint_classification() {
    let classified: Vec<&str> = VIEWER_ENDPOINT_CLASSES.iter().map(|(k, _)| *k).collect();
    assert_eq!(classified.len(), 211);
    assert_eq!(reader_policy_endpoints(&VIEWER_ENDPOINT_CLASSES).len(), 47);
    let incomplete: Vec<&str> = classified
        .iter()
        .copied()
        .filter(|e| *e != "session/prompt")
        .collect();
    assert_eq!(
        assert_same_viewer_actions(incomplete, classified.clone(), "VIEWER_ENDPOINT_CLASSES").unwrap_err(),
        "liveshare: VIEWER_ENDPOINT_CLASSES must name exactly the same actions; missing [\"session/prompt\"]; unexpected []"
    );
    let extra: Vec<&str> = classified
        .iter()
        .copied()
        .chain(["newPlugin/endpoint"])
        .collect();
    assert_eq!(
        assert_same_viewer_actions(extra, classified.clone(), "VIEWER_ENDPOINT_CLASSES").unwrap_err(),
        "liveshare: VIEWER_ENDPOINT_CLASSES must name exactly the same actions; missing []; unexpected [\"newPlugin/endpoint\"]"
    );
    let presets: Vec<_> = VIEWER_ENDPOINT_CLASSES
        .iter()
        .filter(|(e, _)| e.starts_with("permissionPresets/"))
        .collect();
    assert!(!presets.is_empty());
    assert!(presets
        .iter()
        .all(|(_, c)| *c == ViewerEndpointClass::OwnerOnly));
}

#[test]
fn share_viewer_principal_identity() {
    let actor = json!({"providerId": "example", "tenantId": "tenant-a", "subjectId": "user-one", "credential": "secret"});
    let principal = share_viewer_principal("share-one", &actor);
    assert_eq!(
        principal.to_value(),
        json!({"kind": "share-viewer", "shareId": "share-one", "actor": {"providerId": "example", "tenantId": "tenant-a", "subjectId": "user-one"}})
    );
    let named = share_viewer_principal(
        "share-one",
        &with(actor.clone(), json!({"displayName": "Alice"})),
    );
    assert_eq!(named.to_value()["actor"]["displayName"], "Alice");
    let tagged = principal.to_value();
    assert_eq!(share_viewer_of(&tagged), Some(&tagged));
    assert_eq!(read_share_viewer(&tagged), Ok(principal.clone()));
    assert_eq!(share_viewer_of(&json!({"kind": "owner"})), None);
    // The tagged value is returned as received, extra or invalid fields included.
    let odd = json!({"kind": "share-viewer", "shareId": 7, "extra": true});
    assert_eq!(share_viewer_of(&odd), Some(&odd));
    // A share-viewer value without its share or identity stays a viewer: the host must refuse it.
    for (bad, field) in [
        (
            json!({"kind": "share-viewer", "actor": actor.clone()}),
            "shareId",
        ),
        (
            json!({"kind": "share-viewer", "shareId": "share-one"}),
            "actor",
        ),
        (
            json!({"kind": "share-viewer", "shareId": "share-one", "actor": "x"}),
            "actor",
        ),
        (
            json!({"kind": "share-viewer", "shareId": "share-one", "actor": {"providerId": "p", "tenantId": "t"}}),
            "actor.subjectId",
        ),
        (
            json!({"kind": "share-viewer", "shareId": "share-one", "actor": {"providerId": "p", "tenantId": 1, "subjectId": "s"}}),
            "actor.tenantId",
        ),
    ] {
        assert_eq!(share_viewer_of(&bad), Some(&bad));
        assert_eq!(
            read_share_viewer(&bad),
            Err(MalformedShareViewer(field)),
            "{bad}"
        );
    }
    assert!(is_share_viewer(&principal, "share-one", &actor));
    assert!(!is_share_viewer(&principal, "share-two", &actor));
    assert!(!is_share_viewer(
        &principal,
        "share-one",
        &with(actor.clone(), json!({"providerId": "other"}))
    ));
    assert!(!is_share_viewer(
        &principal,
        "share-one",
        &with(actor, json!({"tenantId": "tenant-b"}))
    ));
    assert_eq!(primary_session_id_of(&["a".into(), "b".into()]), Ok("a"));
    assert!(primary_session_id_of(&[]).is_err());
}

/// Review fix: every (endpoint, class) pair, in order, equals the pinned source's
/// `VIEWER_ENDPOINT_CLASSES` (recorded by `tests/rust-port/record-endpoints.spec.ts`), and the
/// endpoint set equals the Client face's `COMPLETE_VIEWER_ENDPOINT_CLASSES`, which the original
/// type-checks against every production Remote endpoint.
#[test]
fn viewer_endpoint_classes_match_the_pinned_source_pair_by_pair() {
    let recorded: Value =
        serde_json::from_str(include_str!("test_frames/viewer_endpoint_classes.json")).unwrap();
    let pairs: Vec<(String, String)> = recorded["pairs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|pair| {
            (
                pair[0].as_str().unwrap().to_owned(),
                pair[1].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    let ported: Vec<(String, String)> = VIEWER_ENDPOINT_CLASSES
        .iter()
        .map(|(endpoint, class)| ((*endpoint).to_owned(), class.name().to_owned()))
        .collect();
    assert_eq!(ported.len(), 211);
    assert_eq!(ported, pairs);
    let complete: Vec<&str> = recorded["complete"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e.as_str().unwrap())
        .collect();
    let classified: Vec<&str> = VIEWER_ENDPOINT_CLASSES.iter().map(|(e, _)| *e).collect();
    assert_eq!(
        assert_same_viewer_actions(
            complete.clone(),
            classified.clone(),
            "VIEWER_ENDPOINT_CLASSES"
        ),
        Ok(())
    );
    for (endpoint, class) in &pairs {
        assert_eq!(
            viewer_endpoint_class(endpoint).map(|c| c.name()),
            Some(class.as_str()),
            "{endpoint}"
        );
    }
}
