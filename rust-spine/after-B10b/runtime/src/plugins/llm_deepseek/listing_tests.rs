//! listing.spec.ts and listed-catalog.spec.ts against data recorded from the original
//! (fixtures/listing.json, fixtures/catalog.json).
use super::*;
use crate::plugins::llm_deepseek::config::{resolve_models, CatalogModel};
use crate::plugins::llm_deepseek::listed_catalog::{refuse_listed_model, resolve_listed_catalog, CatalogInput, Refusal};

/// The original's `ListingEntry` object.
pub(crate) fn entry_json(entry: &ListingEntry) -> Value {
    let mut out = Map::new();
    out.insert("id".into(), entry.id.clone().into());
    if let Some(name) = &entry.name {
        out.insert("name".into(), name.clone().into());
    }
    out.insert(
        "requirement".into(),
        match &entry.requirement {
            Requirement::None => json!({"kind": "none"}),
            Requirement::MinVersion(version) => json!({"kind": "min-version", "version": version}),
            Requirement::Invalid => json!({"kind": "invalid"}),
        },
    );
    out.insert(
        "capabilities".into(),
        match &entry.capabilities {
            Capabilities::Unusable(reason) => json!({"usable": false, "reason": reason}),
            Capabilities::Usable(facts) => {
                let mut f = Map::new();
                f.insert("inputModalities".into(), json!(facts.input_modalities));
                if let Some(value) = facts.context_window {
                    f.insert("contextWindow".into(), json!(value as u64));
                }
                if let Some(value) = facts.max_output_tokens {
                    f.insert("maxOutputTokens".into(), json!(value as u64));
                }
                if let Some(value) = &facts.system_prompt_update {
                    f.insert("systemPromptUpdate".into(), json!(value));
                }
                if let Some(value) = &facts.tool_update {
                    f.insert("toolUpdate".into(), json!(value));
                }
                json!({"usable": true, "facts": f})
            }
        },
    );
    if let Some(badge) = &entry.badge {
        out.insert(
            "badge".into(),
            match badge {
                ListedBadge::Badge(badge) => json!({"kind": "badge", "badge": badge}),
                ListedBadge::Invalid(reason) => json!({"kind": "invalid", "reason": reason}),
            },
        );
    }
    Value::Object(out)
}

pub(crate) fn listing_json(listing: &ModelListing) -> Value {
    json!({"entries": listing.entries.iter().map(entry_json).collect::<Vec<_>>(), "skipped": listing.skipped})
}

fn error_json(error: &LlmError) -> Value {
    json!({"error": {"message": error.message, "code": error.code, "name": "LlmError"}})
}

#[test]
fn parse_model_listing_matches_the_original() {
    let cases: Vec<Value> = serde_json::from_str(include_str!("fixtures/listing.json")).unwrap();
    assert_eq!(cases.len(), 78);
    for case in &cases {
        let got = match parse_model_listing(&case["body"]) {
            Ok(listing) => listing_json(&listing),
            Err(error) => error_json(&error),
        };
        assert_eq!(got, case["result"], "{}", case["body"]);
    }
}

/// listing.spec.ts "rejects an own __proto__ translation key".
#[test]
fn rejects_an_own_proto_translation_key() {
    let body: Value = serde_json::from_str(
        r#"{"data":[{"id":"m","client_metadata":{"deepseek-harness":{"badge":{"text":{"en":"New","__proto__":"x"}}}}}]}"#,
    )
    .unwrap();
    let listing = parse_model_listing(&body).unwrap();
    assert!(matches!(&listing.entries[0].badge, Some(ListedBadge::Invalid(reason)) if reason.contains(".badge.text is not a string")));
}

fn refusal_json(refusal: &Refusal) -> Value {
    match refusal {
        Refusal::UpgradeRequired(version) => json!({"kind": "upgrade-required", "requiredVersion": version}),
        Refusal::Unsupported => json!({"kind": "unsupported"}),
    }
}

#[test]
fn resolve_listed_catalog_matches_the_original() {
    let fixtures: Value = serde_json::from_str(include_str!("fixtures/catalog.json")).unwrap();
    let supported = resolve_models(None).unwrap();
    let cases = fixtures["catalog"].as_array().unwrap();
    assert_eq!(cases.len(), 31);
    for case in cases {
        let listing = case["rows"].as_array().map(|rows| parse_model_listing(&json!({"data": rows})).unwrap());
        let overrides: Vec<(String, CatalogModel)> = case["overrides"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(id, layer)| {
                let mut model = CatalogModel::from_json(layer, "test").unwrap();
                model.id = id.clone();
                (id.clone(), model)
            })
            .collect();
        let catalog = resolve_listed_catalog(&CatalogInput {
            listing: listing.as_ref().map(|listing| &listing.entries[..]),
            supported: &supported,
            overrides: &overrides,
            route_max_tokens: case["routeMaxTokens"].as_f64().unwrap(),
            client_version: case["clientVersion"].as_str().unwrap(),
        })
        .unwrap();
        let expected = &case["result"];
        let models = |models: &[CatalogModel]| Value::from(models.iter().map(CatalogModel::to_json).collect::<Vec<_>>());
        assert_eq!(models(&catalog.offered), expected["offered"], "{}", case["rows"]);
        assert_eq!(models(&catalog.resolution), expected["resolution"], "{}", case["rows"]);
        let mut refusals: Vec<Value> = catalog.refusals.iter().map(|(id, r)| json!([id, refusal_json(r)])).collect();
        let mut expected_refusals = expected["refusals"].as_array().unwrap().clone();
        refusals.sort_by_key(|pair| pair[0].to_string());
        expected_refusals.sort_by_key(|pair| pair[0].to_string());
        assert_eq!(refusals, expected_refusals, "{}", case["rows"]);
        let badges: Vec<Value> = catalog.badges.iter().map(|(id, badge)| json!([id, badge])).collect();
        assert_eq!(Value::from(badges), expected["badges"], "{}", case["rows"]);
        assert_eq!(json!(catalog.problems), expected["problems"], "{}", case["rows"]);
        assert_eq!(json!(catalog.override_errors), expected["overrideErrors"], "{}", case["rows"]);
    }
    for case in fixtures["refusals"].as_array().unwrap() {
        let refusal = match case["refusal"]["kind"].as_str() {
            None => None,
            Some("unsupported") => Some(Refusal::Unsupported),
            Some(_) => Some(Refusal::UpgradeRequired(case["refusal"]["requiredVersion"].as_str().unwrap().into())),
        };
        let got = match refuse_listed_model("m", refusal.as_ref()) {
            Ok(()) => Value::Null,
            Err(error) => error_json(&error),
        };
        assert_eq!(got, case["result"]);
    }
}

/// listing.spec.ts `requestModelListing`: headers, classification and deadlines against a
/// loopback server (no external network).
mod request {
    use super::*;
    use std::io::{Read, Write};

    fn serve(reply: &'static str) -> (String, std::thread::JoinHandle<String>) {
        let socket = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let url = format!("http://{}/models", socket.local_addr().unwrap());
        #[allow(clippy::disallowed_methods)]
        let server = std::thread::spawn(move || {
            let (mut connection, _) = socket.accept().unwrap();
            connection.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
            let mut request = Vec::new();
            while !request.windows(4).any(|bytes| bytes == b"\r\n\r\n") {
                let mut buffer = [0; 1024];
                let count = connection.read(&mut buffer).unwrap();
                if count == 0 {
                    break;
                }
                request.extend_from_slice(&buffer[..count]);
            }
            if !reply.is_empty() {
                connection.write_all(reply.as_bytes()).unwrap();
            } else {
                std::thread::sleep(std::time::Duration::from_millis(300));
            }
            String::from_utf8(request).unwrap()
        });
        (url, server)
    }

    fn http(status: &str, body: &str) -> &'static str {
        Box::leak(
            format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).into_boxed_str(),
        )
    }

    fn quiet() -> crate::plugin_host::registries::Signal {
        crate::plugin_host::registries::never()
    }

    #[tokio::test]
    async fn sends_attribution_accept_and_authentication_headers() {
        let body = r#"{"data":[{"id":"deepseek-flash","api_capabilities":{"anthropic_messages":{}}},{"id":"deepseek-v4-pro","api_capabilities":{"anthropic_messages":{}}}]}"#;
        let (url, server) = serve(http("200 OK", body));
        let listing = request_model_listing(&url, &[("x-dsh-auth-token".into(), "fixture-token".into())], 5_000.0, quiet())
            .await
            .unwrap();
        assert_eq!(listing.entries.iter().map(|entry| entry.id.as_str()).collect::<Vec<_>>(), ["deepseek-flash", "deepseek-v4-pro"]);
        let request = server.join().unwrap().to_ascii_lowercase();
        assert!(request.contains("accept: application/json"));
        assert!(request.contains("x-dsh-auth-token: fixture-token"));
        assert!(request.contains("user-agent: deepseek-harness/0.2.3-alpha.3"));
    }

    #[tokio::test]
    async fn classifies_answers() {
        for (status, body, code) in [
            ("401 Unauthorized", "Authentication Fails (governor)", "HTTP_401"),
            ("200 OK", "<html>", "INVALID_RESPONSE"),
            ("200 OK", r#"{"data":[]}"#, "INVALID_RESPONSE"),
            ("302 Found", "", "TRANSPORT"),
        ] {
            let reply = if status.starts_with("302") {
                "HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:1/models\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            } else {
                http(status, body)
            };
            let (url, server) = serve(reply);
            let error = request_model_listing(&url, &[], 5_000.0, quiet()).await.unwrap_err();
            assert_eq!(error.code, code, "{status}");
            server.join().unwrap();
        }
    }

    #[tokio::test]
    async fn an_unreachable_endpoint_is_a_transport_failure() {
        let socket = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let url = format!("http://{}/models", socket.local_addr().unwrap());
        drop(socket);
        assert_eq!(request_model_listing(&url, &[], 5_000.0, quiet()).await.unwrap_err().code, "TRANSPORT");
    }

    #[tokio::test]
    async fn the_deadline_is_a_timeout_and_another_abort_is_aborted() {
        let (url, server) = serve("");
        let error = request_model_listing(&url, &[], 20.0, quiet()).await.unwrap_err();
        assert_eq!(error.code, "TIMEOUT");
        assert_eq!(error.message, format!("DeepSeek model listing request to {url} timed out after 20 ms"));
        server.join().unwrap();
        let (url, server) = serve("");
        let (abort, signal) = tokio::sync::watch::channel(false);
        let pending = tokio::spawn(async move { request_model_listing(&url, &[], 5_000.0, signal).await });
        // Let the request reach the server before the caller aborts.
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        abort.send_replace(true);
        assert_eq!(pending.await.unwrap().unwrap_err().code, "ABORTED");
        server.join().unwrap();
    }
}
