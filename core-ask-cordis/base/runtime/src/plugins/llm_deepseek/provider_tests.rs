//! llm-deepseek adapter.spec.ts / extensions.spec.ts / provider-hooks.spec.ts cases at the
//! adapter boundary, and one exchange through the real HTTP transport on loopback.
use super::*;
use crate::plugins::core::{DeepseekApiExtensions, PreparedField};
use crate::plugins::llm_deepseek::api_key;
use crate::plugins::llm_deepseek::auth::tests::Planes;
use crate::plugins::llm_deepseek::testkit::*;
use serde_json::json;

fn api_key_route(transport: &Arc<FakeTransport>) -> Route {
    Route { name: "@deepseek-ai/dsh-llm-deepseek-api-key", apply: api_key::apply, transport: transport.clone(), listing: None }
}

fn keyed() -> Planes {
    Planes { environment: vec![("DEEPSEEK_API_KEY", "fixture-api-key")], ..Planes::default() }
}

#[tokio::test]
async fn merges_prepared_extension_fields_and_headers_and_accepts_after_the_answer() {
    let (ctx, llm) = host(keyed());
    let extensions = Arc::new(DeepseekApiExtensions::default());
    ctx.provide("deepseekLlmApiExtensions", extensions.clone(), None).unwrap();
    let accepted = Arc::new(Mutex::new(Vec::<String>::new()));
    let seen = accepted.clone();
    extensions
        .register(
            &ctx,
            "metadata",
            Arc::new(move |request: Arc<ExtensionRequest>| {
                let seen = seen.clone();
                let model = request.body["model"].clone();
                Box::pin(async move {
                    Ok(Some(PreparedField {
                        value: json!({"model": model}),
                        accept: Some(Box::new(move || {
                            Box::pin(async move {
                                seen.lock().unwrap().push("field".into());
                                Ok(())
                            }) as BoxFuture<'static, Result<(), String>>
                        })),
                    }))
                })
            }),
        )
        .unwrap();
    let hooked = accepted.clone();
    extensions
        .on_accept(&ctx, Arc::new(move |session: &str| {
            hooked.lock().unwrap().push(format!("hook {session}"));
            Ok(())
        }))
        .unwrap();
    extensions
        .register_header(
            &ctx,
            "x-deepseek-harness-trace",
            Arc::new(|request: &ExtensionHeaderRequest| Ok(request.session_id.clone())),
        )
        .unwrap();
    let transport = Arc::new(FakeTransport::default());
    mount(&ctx, api_key_route(&transport), json!({"models": [{"id": "m"}]}), None);
    let chunks = collect(&ctx, &llm, "deepseek-official", "m", messages()).await;
    assert_eq!(finish_of(&chunks)["kind"], "stop");
    let sent = transport.sent();
    assert_eq!(sent[0].body["metadata"], json!({"model": "m"}));
    assert_eq!(sent[0].headers, [("x-deepseek-harness-trace".to_owned(), "s-1".to_owned())]);
    assert_eq!(*accepted.lock().unwrap(), ["field", "hook s-1"]);
    // A failed answer commits nothing.
    transport.answer(vec![Err(failure("SERVER", Some(500)))]);
    collect(&ctx, &llm, "deepseek-official", "m", messages()).await;
    assert_eq!(accepted.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn an_extension_field_that_collides_with_the_base_request_fails_the_request() {
    let (ctx, llm) = host(keyed());
    let extensions = Arc::new(DeepseekApiExtensions::default());
    ctx.provide("deepseekLlmApiExtensions", extensions.clone(), None).unwrap();
    extensions
        .register(&ctx, "model", Arc::new(|_| Box::pin(async { Ok(Some(PreparedField { value: json!("x"), accept: None })) })))
        .unwrap();
    let transport = Arc::new(FakeTransport::default());
    mount(&ctx, api_key_route(&transport), json!({"models": [{"id": "m"}]}), None);
    let finish = finish_of(&collect(&ctx, &llm, "deepseek-official", "m", messages()).await);
    assert_eq!(finish["failure"]["code"], "REQUEST_EXTENSION");
    assert_eq!(finish["failure"]["message"], "DeepSeek request extension field \"model\" collides with the base request");
    assert!(transport.sent().is_empty());
}

#[tokio::test]
async fn a_compaction_request_is_marked_and_tools_and_system_are_serialized() {
    let (ctx, llm) = host(keyed());
    let transport = Arc::new(FakeTransport::default());
    mount(&ctx, api_key_route(&transport), json!({"models": [{"id": "m"}], "thinking": "disabled"}), None);
    let mut body = messages();
    body["purpose"] = json!("compaction");
    body["system"] = json!("Be brief.");
    body["maxTokens"] = json!(64);
    body["tools"] = json!([{"name": "read", "description": "Read a file", "parameters": {"type": "object"}}]);
    collect(&ctx, &llm, "deepseek-official", "m", body).await;
    let sent = transport.sent();
    assert!(sent[0].compaction);
    assert_eq!(sent[0].body["max_tokens"], 64);
    assert_eq!(sent[0].body["tools"][0]["name"], "read");
    assert_eq!(sent[0].body["thinking"]["type"], "disabled");
    assert!(sent[0].body.to_string().contains("Be brief."));
}

#[tokio::test]
async fn a_caller_abort_before_the_request_is_aborted_and_sends_nothing() {
    let (ctx, llm) = host(keyed());
    let transport = Arc::new(FakeTransport::default());
    mount(&ctx, api_key_route(&transport), json!({"models": [{"id": "m"}]}), None);
    let (abort, signal) = tokio::sync::watch::channel(false);
    abort.send_replace(true);
    let mut stream = llm.stream(
        &ctx,
        GenerateOptions { provider: "deepseek-official".into(), model: "m".into(), body: messages(), session_id: "s".into(), signal },
    );
    let chunk = stream.next().await.unwrap();
    assert_eq!(chunk["reason"]["kind"], "aborted");
    assert!(stream.next().await.is_none());
    assert!(transport.sent().is_empty());
}

/// Known difference (recorded): request images need the attachments bridge, so an image
/// block for an image-capable model fails loudly instead of being dropped.
#[tokio::test]
async fn request_images_fail_loudly_for_an_image_capable_model() {
    let (ctx, llm) = host(keyed());
    let transport = Arc::new(FakeTransport::default());
    mount(&ctx, api_key_route(&transport), json!({"models": [{"id": "v", "inputModalities": ["text", "image"]}, {"id": "t"}]}), None);
    let body = json!({"messages": [{"role": "user", "content": [{"type": "image", "attachment": {"attachmentId": "sha256:0123456789abcdef", "mediaType": "image/png", "bytes": 1}}]}]});
    let finish = finish_of(&collect(&ctx, &llm, "deepseek-official", "v", body.clone()).await);
    assert_eq!(finish["failure"]["code"], "INVALID_REQUEST");
    assert!(transport.sent().is_empty());
    // A text-only model gets the original's text placeholder.
    collect(&ctx, &llm, "deepseek-official", "t", body).await;
    assert!(transport.sent()[0].body.to_string().contains("image omitted because this model accepts text only"));
}

/// One exchange through [`HttpTransport`] and the existing Messages client on loopback.
#[tokio::test]
async fn the_http_transport_sends_the_route_credential_and_decodes_the_stream() {
    use std::io::{Read, Write};
    let socket = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let base = format!("http://{}/anthropic", socket.local_addr().unwrap());
    #[allow(clippy::disallowed_methods)]
    let server = std::thread::spawn(move || {
        let (mut connection, _) = socket.accept().unwrap();
        connection.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        let mut request = Vec::new();
        while !request.windows(4).any(|bytes| bytes == b"\r\n\r\n") {
            let mut buffer = [0; 4096];
            let count = connection.read(&mut buffer).unwrap();
            assert!(count > 0);
            request.extend_from_slice(&buffer[..count]);
        }
        let body = concat!(
            "data: {\"type\":\"message_start\",\"message\":{\"usage\":{}}}\n\n",
            "data: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"hi\"}}\n\n",
            "data: {\"type\":\"content_block_stop\",\"index\":0}\n\n",
            "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"}}\n\n",
            "data: {\"type\":\"message_stop\"}\n\n",
        );
        write!(
            connection,
            "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        String::from_utf8_lossy(&request).to_ascii_lowercase()
    });
    let (ctx, llm) = host(keyed());
    let config = json!({"baseURL": base, "models": [{"id": "m"}]});
    ctx.plugin(Arc::new(api_key::ApiKeyRoute), config, crate::plugin_host::context::Scope::default()).unwrap();
    let chunks = collect(&ctx, &llm, "deepseek-official", "m", messages()).await;
    assert_eq!(finish_of(&chunks)["kind"], "stop", "{chunks:?}");
    assert!(chunks.iter().any(|chunk| chunk["type"] == "block-end" && chunk["block"]["text"] == "hi"));
    let request = server.join().unwrap();
    assert!(request.starts_with("post /anthropic/v1/messages "), "{request}");
    assert!(request.contains("x-api-key: fixture-api-key"));
    assert!(request.contains("x-deepseek-harness-session-id: s-1"));
    assert!(request.contains("anthropic-version: 2023-06-01"));
}

/// adapter.ts generate(): after a caller abort the idle watchdog's timeout still wins;
/// any other failure is reported as `ABORTED`.
#[tokio::test]
async fn a_caller_abort_reports_aborted_unless_the_idle_watchdog_fired() {
    for (failure, code) in [
        (ProviderFailure::new("TIMEOUT", "DeepSeek Messages stream idle timeout"), "TIMEOUT"),
        (ProviderFailure::new("TIMEOUT", "some other deadline"), "ABORTED"),
        (ProviderFailure::new("SERVER", "boom"), "ABORTED"),
    ] {
        let (ctx, llm) = host(keyed());
        let transport = Arc::new(FakeTransport::default());
        transport.answer(vec![Ok(Some(json!({"type": "block-start", "index": 0, "blockType": "text"}))), Err(failure)]);
        mount(&ctx, api_key_route(&transport), json!({"models": [{"id": "m"}]}), None);
        let (abort, signal) = tokio::sync::watch::channel(false);
        let mut stream = llm.stream(
            &ctx,
            GenerateOptions { provider: "deepseek-official".into(), model: "m".into(), body: messages(), session_id: "s".into(), signal },
        );
        assert_eq!(stream.next().await.unwrap()["type"], "block-start");
        abort.send_replace(true);
        let finish = stream.next().await.unwrap();
        assert_eq!(finish["reason"]["failure"]["code"], code);
    }
}

/// adapter.ts: the idle watchdog starts before `request()`, so a credential release that
/// never settles ends as the idle `TIMEOUT` instead of hanging.
#[tokio::test(start_paused = true)]
async fn a_stalled_credential_release_ends_at_the_idle_timeout() {
    let (ctx, llm) = host(keyed());
    let transport = Arc::new(FakeTransport::default());
    mount(&ctx, api_key_route(&transport), json!({"models": [{"id": "m"}], "streamIdleTimeoutMs": 50}), None);
    let extensions = Arc::new(DeepseekApiExtensions::default());
    ctx.provide("deepseekLlmApiExtensions", extensions.clone(), None).unwrap();
    extensions
        .register(&ctx, "stalled", Arc::new(|_| Box::pin(std::future::pending::<Result<Option<PreparedField>, String>>())))
        .unwrap();
    let chunks = tokio::time::timeout(std::time::Duration::from_secs(600), collect(&ctx, &llm, "deepseek-official", "m", messages()))
        .await
        .expect("the request hung");
    assert_eq!(finish_of(&chunks)["failure"], json!({"message": "DeepSeek Messages stream idle timeout", "code": "TIMEOUT"}));
    assert!(transport.sent().is_empty());
}
