//! Cases translated from `packages/experimental/webhook-github/tests/{body,handler}.spec.ts`.
//! Requests are built directly instead of through a Node server.

use super::body::{read_bounded_utf8_body, ReceivedBody};
use super::handler::*;

fn body(
    chunks: &[&[u8]],
    content_length: Option<&str>,
    complete: bool,
    errored: bool,
) -> ReceivedBody {
    ReceivedBody {
        content_length: content_length.map(str::to_string),
        chunks: chunks.iter().map(|c| c.to_vec()).collect(),
        errored,
        complete,
    }
}

#[test]
fn bounded_body_intake() {
    assert_eq!(
        read_bounded_utf8_body(&body(&[b"{", b"}"], None, true, false), 2.0)
            .0
            .unwrap(),
        "{}"
    );
    assert_eq!(
        read_bounded_utf8_body(&body(&[], Some("01"), true, false), 10.0)
            .0
            .unwrap_err()
            .status,
        400
    );
    assert_eq!(
        read_bounded_utf8_body(
            &body(&[], Some("999999999999999999999"), true, false),
            9_007_199_254_740_991.0
        )
        .0
        .unwrap_err()
        .status,
        413
    );
    let (oversized, drain) = read_bounded_utf8_body(&body(&[], Some("3"), true, false), 2.0);
    assert_eq!(oversized.unwrap_err().status, 413);
    assert!(drain.0);
    let (streamed, drain) = read_bounded_utf8_body(&body(&[b"ab", b"c"], None, true, false), 2.0);
    assert_eq!(streamed.unwrap_err().status, 413);
    assert!(drain.0);
    for received in [body(&[], None, true, true), body(&[], None, false, false)] {
        let error = read_bounded_utf8_body(&received, 10.0).0.unwrap_err();
        assert_eq!(
            (error.status, error.message.as_str()),
            (400, "request body was aborted")
        );
    }
    let error = read_bounded_utf8_body(&body(&[&[0xff]], None, true, false), 1.0)
        .0
        .unwrap_err();
    assert_eq!(
        (error.status, error.message.as_str()),
        (400, "request body is not valid UTF-8")
    );
}

struct Fake {
    secret: Option<String>,
    dispatched: Vec<GitHubDelivery>,
    dispatch_fails: bool,
    warnings: Vec<String>,
}

fn signature(secret: &str, body: &str) -> String {
    format!(
        "sha256={}",
        hmac_sha256_hex(secret.as_bytes(), body.as_bytes())
    )
}

struct Post<'a> {
    secret: &'a str,
    signature: Option<String>,
    event: &'a str,
    delivery: &'a str,
    content_type: &'a str,
    method: &'a str,
}

impl Default for Post<'_> {
    fn default() -> Self {
        Self {
            secret: "fixture-secret",
            signature: None,
            event: "pull_request",
            delivery: "delivery-1",
            content_type: "application/json",
            method: "POST",
        }
    }
}

fn post(fake: &mut Fake, max: f64, payload: &str, options: Post<'_>) -> WebhookResponse {
    let mut request = WebhookRequest {
        method: options.method.into(),
        headers: vec![
            ("content-type".into(), options.content_type.into()),
            ("content-length".into(), payload.len().to_string()),
            (
                "x-hub-signature-256".into(),
                options
                    .signature
                    .unwrap_or_else(|| signature(options.secret, payload)),
            ),
            ("x-github-event".into(), options.event.into()),
            ("x-github-delivery".into(), options.delivery.into()),
        ],
        body: Box::new(body(&[payload.as_bytes()], None, true, false).into_reader()),
    };
    let config = HandlerConfig {
        source: "primary".into(),
        max_body_bytes: max,
    };
    let secret = fake.secret.clone();
    let fails = fake.dispatch_fails;
    let mut dispatched = Vec::new();
    let mut warnings = Vec::new();
    let response = handle(
        &config,
        &mut request,
        HandlerHost {
            resolve_secret: &mut || Ok(secret.clone()),
            dispatch: &mut |d| {
                if fails {
                    Err("closing".into())
                } else {
                    dispatched.push(d);
                    Ok(())
                }
            },
            warn: &mut |w| warnings.push(w.to_string()),
            now: 1.0,
        },
    );
    fake.dispatched.extend(dispatched);
    fake.warnings.extend(warnings);
    response
}

fn fake(secret: &str) -> Fake {
    Fake {
        secret: Some(secret.into()),
        dispatched: vec![],
        dispatch_fails: false,
        warnings: vec![],
    }
}

#[test]
fn verifies_projects_dispatches_and_answers_202() {
    let mut f = fake("fixture-secret");
    let payload = r#"{"action":"ready_for_review","number":1}"#;
    let response = post(
        &mut f,
        1024.0,
        payload,
        Post {
            content_type: "application/json; charset=utf-8",
            ..Post::default()
        },
    );
    assert_eq!((response.status, response.body.as_str()), (202, ""));
    assert_eq!(f.dispatched.len(), 1);
    let d = &f.dispatched[0];
    assert_eq!(
        (
            d.source.as_str(),
            d.delivery_id.as_str(),
            d.event_name.as_str()
        ),
        ("primary", "delivery-1", "pull_request")
    );
    assert_eq!(
        d.payload,
        serde_json::json!({ "action": "ready_for_review", "number": 1 })
    );
}

#[test]
fn resolves_the_secret_for_each_request() {
    let mut f = fake("first");
    let payload = r#"{"ping":true}"#;
    assert_eq!(
        post(
            &mut f,
            1024.0,
            payload,
            Post {
                secret: "first",
                delivery: "first",
                ..Post::default()
            }
        )
        .status,
        202
    );
    f.secret = Some("second".into());
    assert_eq!(
        post(
            &mut f,
            1024.0,
            payload,
            Post {
                secret: "first",
                delivery: "stale",
                ..Post::default()
            }
        )
        .status,
        401
    );
    assert_eq!(
        post(
            &mut f,
            1024.0,
            payload,
            Post {
                secret: "second",
                delivery: "second",
                ..Post::default()
            }
        )
        .status,
        202
    );
    assert_eq!(f.dispatched.len(), 2);
}

#[test]
fn rejects_invalid_requests_before_dispatch() {
    let cases: Vec<(Post, u16)> = vec![
        (
            Post {
                method: "GET",
                ..Post::default()
            },
            405,
        ),
        (
            Post {
                content_type: "text/plain",
                ..Post::default()
            },
            415,
        ),
        (
            Post {
                content_type: "application/json; boundary=x",
                ..Post::default()
            },
            415,
        ),
        (
            Post {
                content_type: "application/json; charset=utf-8; boundary=x",
                ..Post::default()
            },
            415,
        ),
        (
            Post {
                signature: Some("sha256=bad".into()),
                ..Post::default()
            },
            401,
        ),
        (
            Post {
                event: "",
                ..Post::default()
            },
            400,
        ),
        (
            Post {
                delivery: "",
                ..Post::default()
            },
            400,
        ),
    ];
    for (options, status) in cases {
        let mut f = fake("fixture-secret");
        let response = post(&mut f, 1024.0, "{}", options);
        assert_eq!(response.status, status);
        if status == 405 {
            assert!(response.headers.contains(&("allow".into(), "POST".into())));
        }
        assert!(f.dispatched.is_empty());
    }
}

#[test]
fn rejects_duplicate_required_headers() {
    let mut request = WebhookRequest {
        method: "POST".into(),
        headers: vec![
            ("content-type".into(), "application/json".into()),
            ("x-hub-signature-256".into(), "sha256=unused".into()),
            ("x-github-delivery".into(), "delivery-1".into()),
            ("x-github-event".into(), "pull_request".into()),
            ("x-github-event".into(), "ping".into()),
        ],
        body: Box::new(body(&[b"{}"], None, true, false).into_reader()),
    };
    let response = handle(
        &HandlerConfig {
            source: "primary".into(),
            max_body_bytes: 1024.0,
        },
        &mut request,
        HandlerHost {
            resolve_secret: &mut || Ok(Some("s".into())),
            dispatch: &mut |_| Ok(()),
            warn: &mut |_| {},
            now: 0.0,
        },
    );
    assert_eq!(response.status, 400);
}

#[test]
fn rejects_signed_bodies_that_are_not_lossless_json_objects() {
    for payload in ["{", "[]", r#"{"value":1e400}"#, r#"{"value":-0}"#] {
        let mut f = fake("fixture-secret");
        assert_eq!(
            post(&mut f, 1024.0, payload, Post::default()).status,
            400,
            "{payload}"
        );
        assert!(f.dispatched.is_empty());
    }
    let mut f = fake("fixture-secret");
    assert_eq!(post(&mut f, 2.0, "{} ", Post::default()).status, 413);
}

#[test]
fn answers_503_when_the_credential_or_runtime_is_unavailable() {
    let mut missing = fake("x");
    missing.secret = None;
    assert_eq!(
        post(&mut missing, 1024.0, "{}", Post::default()).status,
        503
    );
    let mut closing = fake("fixture-secret");
    closing.dispatch_fails = true;
    assert_eq!(
        post(&mut closing, 1024.0, "{}", Post::default()).status,
        503
    );
    assert_eq!(closing.warnings.len(), 1);
}

#[test]
fn checks_config() {
    assert!(assert_config("primary", "/hooks/github").is_ok());
    assert!(assert_config(" primary", "/hooks/github").is_err());
    assert!(assert_config("primary", "/").is_err());
    assert!(assert_config("primary", "/a/").is_err());
    assert!(assert_config("primary", "/a?b").is_err());
}

#[test]
fn hmac_matches_rfc_4231_case_1() {
    assert_eq!(
        hmac_sha256_hex(&[0x0b; 20], b"Hi There"),
        "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
    );
    assert_eq!(
        verify_signature("", "{}", "sha256=x").unwrap_err(),
        "[@octokit/webhooks-methods] secret, eventPayload & signature required"
    );
}

#[test]
fn signature_comparison_is_exact_and_lowercase() {
    let good = signature("fixture-secret", "{}");
    assert_eq!(verify_signature("fixture-secret", "{}", &good), Ok(true));
    assert_eq!(
        verify_signature("fixture-secret", "{}", &good.to_uppercase()),
        Ok(false)
    );
    let upper_hex = format!("sha256={}", good[7..].to_uppercase());
    assert_eq!(
        verify_signature("fixture-secret", "{}", &upper_hex),
        Ok(false)
    );
    assert_eq!(
        verify_signature("fixture-secret", "{}", &good[..good.len() - 1]),
        Ok(false)
    );
    assert!(constant_time_eq(b"abc", b"abc"));
    assert!(!constant_time_eq(b"abc", b"abd"));
}

// body.ts: the declared length refuses before reading; the running count refuses at the chunk that crosses
// the limit without keeping it.
#[test]
fn intake_counts_bytes_as_they_arrive() {
    use super::body::BodyIntake;
    let (error, drain) = BodyIntake::start(Some("11"), 10.0).unwrap_err();
    assert_eq!((error.status, drain.0), (413, true));
    let mut intake = BodyIntake::start(None, 4.0).unwrap();
    intake.push(b"ab").unwrap();
    intake.push(b"cd").unwrap();
    let (error, drain) = intake.push(b"e").unwrap_err();
    assert_eq!((error.status, drain.0), (413, true));
    let mut intake = BodyIntake::start(Some("4"), 4.0).unwrap();
    intake.push(b"\xef\xbb\xbf{").unwrap();
    assert_eq!(intake.finish(true, false).unwrap(), "{");
}

// index.ts Config: maxBodyBytes is a positive safe integer (schemastery messages).
#[test]
fn validates_the_body_limit() {
    use super::body::validate_max_body_bytes;
    assert!(HandlerConfig::new("primary", 1.0).is_ok());
    assert_eq!(
        HandlerConfig::new("primary", 0.0).unwrap_err(),
        "$.maxBodyBytes expected number >= 1 but got 0"
    );
    assert_eq!(
        validate_max_body_bytes(1.5).unwrap_err(),
        "$.maxBodyBytes expected number multiple of 1 but got 1.5"
    );
    assert_eq!(
        validate_max_body_bytes(9_007_199_254_740_992.0).unwrap_err(),
        "$.maxBodyBytes expected number <= 9007199254740991 but got 9007199254740992"
    );
    assert_eq!(
        validate_max_body_bytes(f64::NAN).unwrap_err(),
        "$.maxBodyBytes expected number multiple of 1 but got NaN"
    );
}

// handler.spec.ts:116 'verifies, projects, dispatches, and answers 202', through the real webhook runtime: the
// registered rule sees the projected delivery and its Session request reaches the session starter.
#[test]
fn verified_delivery_reaches_a_rule_and_starts_its_session() {
    use crate::experimental::webhook::*;
    use serde_json::{json, Value};
    use std::sync::{Arc, Mutex};
    struct Starter(Mutex<Vec<(String, ResolvedSessionRequest)>>);
    impl SessionStarter for Starter {
        fn default_model(&self) -> Value {
            json!({ "provider": "p", "model": "m" })
        }
        fn create_session(
            &self,
            d: &VerifiedWebhookDelivery,
            rule: &str,
            r: &ResolvedSessionRequest,
            _: &AbortSignal,
        ) -> Result<(), String> {
            self.0
                .lock()
                .unwrap()
                .push((format!("{}:{}:{rule}", d.source, d.delivery_id), r.clone()));
            Ok(())
        }
    }
    let starter = Arc::new(Starter(Mutex::new(Vec::new())));
    let runtime = WebhookRuntime::new(starter.clone(), |_, line| panic!("unexpected log: {line}"));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&seen);
    runtime
        .register("ready", "github", Arc::new(move |d: &VerifiedWebhookDelivery, _: &AbortSignal| {
            sink.lock().unwrap().push(d.event.clone());
            Ok(Some(json!({ "workspacePath": "/repo", "title": "Review", "prompt": format!("PR {}", d.event["payload"]["number"]), "agentPreset": "a", "permissionPreset": "x" })))
        }))
        .unwrap();
    let payload = r#"{"action":"ready_for_review","number":1}"#;
    let mut request = WebhookRequest {
        method: "POST".into(),
        headers: vec![
            (
                "content-type".into(),
                "application/json; charset=utf-8".into(),
            ),
            (
                "x-hub-signature-256".into(),
                signature("fixture-secret", payload),
            ),
            ("x-github-event".into(), "pull_request".into()),
            ("x-github-delivery".into(), "delivery-1".into()),
        ],
        body: Box::new(body(&[payload.as_bytes()], None, true, false).into_reader()),
    };
    let response = handle(
        &HandlerConfig::new("primary", 1024.0).unwrap(),
        &mut request,
        HandlerHost {
            resolve_secret: &mut || Ok(Some("fixture-secret".into())),
            dispatch: &mut runtime_dispatch(&runtime),
            warn: &mut |w| panic!("{w}"),
            now: 5.0,
        },
    );
    assert_eq!((response.status, response.body.as_str()), (202, ""));
    runtime.settle();
    assert_eq!(
        *seen.lock().unwrap(),
        [
            json!({ "name": "pull_request", "payload": { "action": "ready_for_review", "number": 1 } })
        ]
    );
    let sessions = starter.0.lock().unwrap();
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].0, "primary:delivery-1:ready");
    assert_eq!(sessions[0].1.prompt, "PR 1");
    assert_eq!(
        sessions[0].1.agent_options,
        json!({ "provider": "p", "model": "m" })
    );
}

// parsePayload: JSON.parse numbers, and the order syntax -> shape -> losslessness (recorded with node:
// JSON.parse('{"n":9007199254740993}').n === 9007199254740992).
#[test]
fn payload_numbers_follow_json_parse_and_checks_run_in_order() {
    let parsed =
        parse_payload(r#"{"n":9007199254740993,"f":1.5,"e":1e2,"big":18446744073709551617}"#)
            .unwrap();
    assert_eq!(parsed["n"].as_i64(), Some(9_007_199_254_740_992));
    assert_eq!(parsed["e"].as_i64(), Some(100));
    assert_eq!(parsed["f"].as_f64(), Some(1.5));
    assert_eq!(parsed["big"].as_f64(), Some(18446744073709551616.0));
    let message = |body: &str| parse_payload(body).unwrap_err().message;
    assert_eq!(message(r#"{"a":1e400"#), "request body is not valid JSON");
    assert_eq!(
        message("[1e400]"),
        "GitHub webhook payload must be a JSON object"
    );
    assert_eq!(
        message(r#"{"a":1e400}"#),
        "GitHub webhook payload is not lossless JSON"
    );
    assert_eq!(
        message(r#"{"a":-0}"#),
        "GitHub webhook payload is not lossless JSON"
    );
    assert_eq!(
        message(r#"{"a":-0.0e5}"#),
        "GitHub webhook payload is not lossless JSON"
    );
    assert_eq!(
        parse_payload(r#"{"s":"-0 1e400 \" -0"}"#).unwrap()["s"],
        "-0 1e400 \" -0"
    );
    assert_eq!(message(r#"{"a":01}"#), "request body is not valid JSON");
    // The check reads the parsed object, where a repeated key keeps its last value (JSON.parse).
    let kept = parse_payload(r#"{"a":1e400,"b":{"c":-0,"c":2},"a":1}"#).unwrap();
    assert_eq!(kept["a"].as_i64(), Some(1));
    assert_eq!(kept["b"]["c"].as_i64(), Some(2));
    assert_eq!(
        message(r#"{"a":1,"a":-0}"#),
        "GitHub webhook payload is not lossless JSON"
    );
    assert_eq!(
        message(r#"{"a":[1,{"b":1e400}],"c":1}"#),
        "GitHub webhook payload is not lossless JSON"
    );
    // The syntax is judged before any rewrite: an unquoted numeric key stays malformed.
    for body in [
        r#"{1e400:1}"#,
        r#"{-0:1}"#,
        r#"{"a":1,-0:2}"#,
        r#"{"a":1e400,}"#,
    ] {
        assert_eq!(message(body), "request body is not valid JSON", "{body}");
    }
}

/// An endless chunked body: the route reads at most one read buffer past the limit and keeps nothing beyond it.
#[test]
fn refuses_an_endless_body_at_the_reader() {
    struct Endless(usize);
    impl std::io::Read for Endless {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            buf.fill(b' ');
            self.0 += buf.len();
            Ok(buf.len())
        }
    }
    let mut source = Endless(0);
    let (result, drain) = super::body::read_bounded_body(None, &mut source, 100_000.0);
    assert_eq!(
        result.unwrap_err(),
        super::body::WebhookHttpError::new(413, "request body is too large")
    );
    assert!(drain.0);
    assert!(
        source.0 <= 100_000 + super::body::READ_CHUNK_BYTES,
        "read {}",
        source.0
    );
    let mut never = Endless(0);
    let (result, _) = super::body::read_bounded_body(Some("100001"), &mut never, 100_000.0);
    assert_eq!(result.unwrap_err().status, 413);
    assert_eq!(never.0, 0);
}
