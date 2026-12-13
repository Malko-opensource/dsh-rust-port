//! Configuration, model info and route options against data recorded from the original
//! (record/record.ts over packages/llm/llm-deepseek{,-api-key,-account}/src; fixtures/config.json).
use super::*;
use serde_json::json;

fn fixtures() -> Value {
    serde_json::from_str(include_str!("fixtures/config.json")).unwrap()
}

/// The original's `ResolvedDeepSeekOptions` object for a resolved connection.
pub(crate) fn connection_json(connection: &Connection) -> Value {
    let mut defaults = Map::new();
    if let Some(thinking) = &connection.thinking {
        defaults.insert("thinking".into(), thinking.clone().into());
    }
    if let Some(effort) = &connection.reasoning_effort {
        defaults.insert("reasoningEffort".into(), effort.clone().into());
    }
    json!({
        "baseURL": connection.base_url,
        "defaults": defaults,
        "maxTokens": num(connection.max_tokens),
        "defaultContextWindow": num(connection.default_context_window),
        "models": connection.models.iter().map(CatalogModel::to_json).collect::<Vec<_>>(),
        "streamIdleTimeoutMs": num(connection.stream_idle_timeout_ms),
        "maxRequestFilesBytes": num(connection.max_request_files_bytes),
        "maxInlineRequestImageBytes": num(connection.max_inline_request_image_bytes),
        "maxImagesPerRequest": num(connection.max_images_per_request),
        "imageOffloadByteQuantum": num(connection.image_offload_byte_quantum),
        "inlineImageOffloadByteQuantum": num(connection.inline_image_offload_byte_quantum),
        "imageOffloadCountQuantum": num(connection.image_offload_count_quantum),
        "filesApiTimeoutMs": num(connection.files_api_timeout_ms),
        "filePolicy": connection.file_policy,
        "retryPolicy": connection.retry_policy,
    })
}

/// Known difference (shared `crate::llm_retry`): the resolved policy lists `retryableCodes`
/// sorted, the original in configured order. Membership and the policy key agree.
pub(crate) fn sorted_codes(mut value: Value) -> Value {
    for path in ["/retryPolicy/retryableCodes", "/retryableCodes"] {
        if let Some(codes) = value.pointer_mut(path).and_then(Value::as_array_mut) {
            codes.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
        }
    }
    value
}

fn env_of(case: &Value) -> Option<String> {
    case["env"]["DEEPSEEK_BASE_URL"].as_str().map(str::to_owned)
}

/// The original's own resolveRetryPolicy wording differs in one place from the shared
/// `crate::llm_retry` text (empty `retryableCodes`); that case compares the failure only.
fn same_error(case: &Value, got: &str) {
    let expected = case["result"]["error"]["message"].as_str().unwrap_or_else(|| panic!("{} resolved to {got}", case["config"]));
    if expected.contains("retryableCodes must not be empty") {
        assert!(got.contains("retryableCodes"), "{got}");
    } else {
        assert_eq!(got, expected, "{}", case["config"]);
    }
}

#[test]
fn resolve_adapter_options_matches_the_original() {
    let fixtures = fixtures();
    let cases = fixtures["protocol"].as_array().unwrap();
    assert!(cases.len() >= 49);
    for case in cases {
        match resolve_adapter_options(&case["config"], env_of(case).as_deref()) {
            Ok(connection) => assert_eq!(sorted_codes(connection_json(&connection)), sorted_codes(case["result"].clone()), "{}", case["config"]),
            Err(error) => same_error(case, &error),
        }
    }
}

#[test]
fn api_key_options_match_the_original() {
    let fixtures = fixtures();
    for case in fixtures["apiKey"].as_array().unwrap() {
        match super::super::api_key::resolve_options(&case["config"], env_of(case).as_deref()) {
            Ok(options) => {
                let mut expected = case["result"].clone();
                let api_key_env = expected.as_object_mut().unwrap().remove("apiKeyEnv").unwrap();
                let listing = expected.as_object_mut().unwrap().remove("listing");
                assert_eq!(connection_json(&options.protocol), expected, "{}", case["config"]);
                assert_eq!(api_key_env, json!(options.api_key_env));
                let got = options.listing.map(|listing| {
                    json!({"url": listing.url, "timeoutMs": num(listing.timeout_ms), "maxAgeMs": num(listing.max_age_ms)})
                });
                assert_eq!(got, listing, "{}", case["config"]);
            }
            Err(error) => same_error(case, &error),
        }
    }
}

#[test]
fn account_options_match_the_original() {
    let fixtures = fixtures();
    for case in fixtures["account"].as_array().unwrap() {
        match super::super::account::resolve_options(&case["config"], env_of(case).as_deref()) {
            Ok(options) => {
                let expected = &case["result"];
                assert_eq!(connection_json(&options.protocol), expected["protocol"], "{}", case["config"]);
                let listing = &options.catalog;
                assert_eq!(
                    json!({"url": listing.url, "timeoutMs": num(listing.timeout_ms), "maxAgeMs": num(listing.max_age_ms)}),
                    expected["catalog"]
                );
                let overrides: Map<String, Value> = options
                    .overrides
                    .iter()
                    .map(|(id, layer)| {
                        let mut layer = layer.to_json();
                        layer.as_object_mut().unwrap().remove("id");
                        (id.clone(), layer)
                    })
                    .collect();
                assert_eq!(Value::Object(overrides), expected["modelOverrides"], "{}", case["config"]);
            }
            Err(error) => same_error(case, &error),
        }
    }
}

#[test]
fn model_info_and_catalog_entries_match_the_original() {
    let fixtures = fixtures();
    for case in fixtures["info"].as_array().unwrap() {
        let connection = resolve_adapter_options(&case["config"], None).unwrap();
        let model = case["model"].as_str().unwrap();
        assert_eq!(model_info_json(&connection, "p", model), case["result"], "{}", case["config"]);
        let listed: Vec<Value> = connection.models.iter().map(|entry| catalog_model_info("p", entry, None)).collect();
        assert_eq!(Value::from(listed), case["listed"]);
        // The registry form carries the same facts.
        let info = model_info(&connection, model);
        let expected = &case["result"];
        assert_eq!(info.context_window, expected["context"]["contextWindow"].as_u64());
        assert_eq!(info.default_max_tokens, expected["defaultMaxTokens"].as_u64());
        assert_eq!(info.tool_update.as_deref(), expected["toolUpdate"].as_str());
        assert_eq!(info.system_updates_in_history, expected["systemPromptUpdate"].is_string());
        let reasoning = info.reasoning.unwrap();
        assert_eq!(Some(reasoning.default_effort.unwrap().as_str()), expected["reasoning"]["defaultEffort"].as_str());
        let efforts: Vec<&str> =
            expected["reasoning"]["efforts"].as_array().unwrap().iter().map(|e| e["id"].as_str().unwrap()).collect();
        assert_eq!(reasoning.efforts, efforts);
        assert_eq!(info.retry_policy, Some(connection.retry_policy.clone()));
    }
}

/// built-in-catalog.spec.ts: the resolved built-in catalog is recognised, a customised one
/// is not.
#[test]
fn built_in_catalog_is_recognised() {
    let built_in = resolve_models(None).unwrap();
    assert!(is_built_in_catalog(&built_in));
    let mut changed = built_in.clone();
    changed[1].context_window = Some(7.0);
    assert!(!is_built_in_catalog(&changed));
    assert!(!is_built_in_catalog(&built_in[..1]));
}

#[test]
fn listing_timing_and_url() {
    assert_eq!(resolve_listing_timing(&json!({}), "o").unwrap(), (5_000.0, 600_000.0));
    assert_eq!(model_listing_url("https://api.deepseek.com/anthropic").unwrap(), "https://api.deepseek.com/models");
    assert_eq!(model_listing_url("http://127.0.0.1:9/a/b/").unwrap(), "http://127.0.0.1:9/models");
}
