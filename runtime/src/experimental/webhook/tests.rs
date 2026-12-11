//! Cases translated from `packages/experimental/webhook/tests/{runtime,session}.spec.ts`.

use super::*;
use serde_json::json;

fn delivery(kind: &str) -> VerifiedWebhookDelivery {
    VerifiedWebhookDelivery {
        kind: kind.into(),
        source: "primary".into(),
        delivery_id: "d-1".into(),
        event: json!({ "action": "opened" }),
        received_at: 1.0,
    }
}

#[test]
fn rejects_malformed_registrations_and_duplicate_ids() {
    let mut rules = WebhookRules::default();
    assert!(rules
        .register("", "fixture")
        .unwrap_err()
        .contains("id must be a non-empty string"));
    assert!(rules
        .register("bad-kind", "")
        .unwrap_err()
        .contains("kind must be a non-empty string"));
    rules.register("same", "fixture").unwrap();
    assert!(rules
        .register("same", "fixture")
        .unwrap_err()
        .contains("already registered"));
    rules.unregister("same");
    assert!(rules.register("same", "fixture").is_ok());
}

#[test]
fn starts_matching_rules_in_registration_order_and_repeats_for_a_repeated_delivery() {
    let mut rules = WebhookRules::default();
    rules.register("a", "fixture").unwrap();
    rules.register("other", "github").unwrap();
    rules.register("b", "fixture").unwrap();
    assert_eq!(
        rules.dispatch(&delivery("fixture")).unwrap(),
        vec!["a", "b"]
    );
    assert_eq!(
        rules.dispatch(&delivery("fixture")).unwrap(),
        vec!["a", "b"]
    );
    rules.close();
    assert_eq!(
        rules.dispatch(&delivery("fixture")).unwrap_err(),
        "webhook runtime is closing"
    );
    assert_eq!(
        rules.register("c", "fixture").unwrap_err(),
        "webhook runtime is closing"
    );
}

#[test]
fn checks_deliveries() {
    let rules = WebhookRules::default();
    let mut bad = delivery(" ");
    assert_eq!(
        rules.dispatch(&bad).unwrap_err(),
        "webhook delivery kind must be a non-empty string"
    );
    bad = delivery("k");
    bad.received_at = -1.0;
    assert_eq!(
        check_delivery(&bad).unwrap_err(),
        "webhook delivery receivedAt must be a non-negative safe integer"
    );
    bad.received_at = 1.5;
    assert!(check_delivery(&bad).is_err());
    let mut lossy = delivery("k");
    lossy.event = json!({ "n": -0.0 });
    assert_eq!(
        check_delivery(&lossy).unwrap_err(),
        "webhook delivery must be lossless JSON"
    );
    assert_eq!(
        invocation_label(&delivery("k"), "r"),
        r#"webhook: provider="k" source="primary" delivery="d-1" rule="r""#
    );
}

#[test]
fn rejects_malformed_rule_results_before_side_effects() {
    let absolute = |p: &str| p.starts_with('/');
    let base = json!({ "workspacePath": "/w", "title": "t", "prompt": "p", "agentPreset": "a", "permissionPreset": "x" });
    let with = |key: &str, value: serde_json::Value| {
        let mut v = base.clone();
        v[key] = value;
        v
    };
    let cases = [
        (json!({}), "workspacePath"),
        (with("workspacePath", json!("relative")), "must be absolute"),
        (with("title", json!(" ")), "title"),
        (with("prompt", json!("")), "prompt"),
        (with("agentPreset", json!("")), "agentPreset"),
        (with("permissionPreset", json!("")), "permissionPreset"),
        (with("model", json!(null)), "model must be an object"),
        (with("model", json!({})), "provider"),
        (
            with(
                "model",
                json!({ "provider": "p", "model": "m", "maxTokens": 0 }),
            ),
            "maxTokens",
        ),
        (json!([1]), "must be null or a Session request object"),
    ];
    for (input, message) in cases {
        let err = resolve_request(&input, absolute).unwrap_err();
        assert!(err.contains(message), "{input}: {err}");
    }
    let ok = resolve_request(
        &with(
            "model",
            json!({ "provider": "p", "model": "m", "maxTokens": 8 }),
        ),
        absolute,
    )
    .unwrap();
    assert_eq!(
        ok.model,
        Some(ModelSelection {
            provider: "p".into(),
            model: "m".into(),
            max_tokens: Some(8.0)
        })
    );
    assert_eq!(resolve_request(&base, absolute).unwrap().model, None);
}
