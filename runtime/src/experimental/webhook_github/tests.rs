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
    let request = WebhookRequest {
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
        body: body(&[payload.as_bytes()], None, true, false),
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
        &request,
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
    let request = WebhookRequest {
        method: "POST".into(),
        headers: vec![
            ("content-type".into(), "application/json".into()),
            ("x-hub-signature-256".into(), "sha256=unused".into()),
            ("x-github-delivery".into(), "delivery-1".into()),
            ("x-github-event".into(), "pull_request".into()),
            ("x-github-event".into(), "ping".into()),
        ],
        body: body(&[b"{}"], None, true, false),
    };
    let response = handle(
        &HandlerConfig {
            source: "primary".into(),
            max_body_bytes: 1024.0,
        },
        &request,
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
