//! Cases translated from `packages/experimental/environment/tests/*.spec.ts`; expected values were produced by the
//! original at 841f76d (`definitionHash`, zod messages) where noted.

use super::*;
use serde_json::json;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn definition_hash_matches_the_original() {
    // Recorded with protocol.ts `definitionHash` in the checks copy.
    assert_eq!(
        definition_hash("() => 1", &[]),
        "f3eafd2d39cf2dda984a2740c2e8ecdd91448dbf97d4e8701dd20232e6187604"
    );
    assert_eq!(
        definition_hash(
            "async ({ path }, env) => \"\u{e9}\u{2028}\n\u{1}\"",
            &["markRead", "b"]
        ),
        "28d8b7c5dcb28bf281e62ce769a280727d64ed934394f01b0ba50482f49596f8"
    );
    assert!(valid_run_hash(&definition_hash("x", &["a"])));
    assert!(!valid_run_hash("ABC"));
}

fn valid() -> Value {
    json!({ "maxFrameBytes": 1024, "maxMessageBytes": 1024, "maxPending": 1, "cancelGraceMs": 1, "killGraceMs": 1, "connectTimeoutMs": 1000 })
}

fn with(patch: Value) -> Value {
    let mut v = valid();
    for (k, x) in patch.as_object().unwrap() {
        v[k] = x.clone();
    }
    v
}

// loader-composition.spec.ts: 'admits provider handles and rejects invalid connection limits'.
#[test]
fn admits_provider_handles_and_rejects_invalid_connection_limits() {
    assert_eq!(
        environment_handle("ssh-this.is.a.hostname").unwrap(),
        "ssh-this.is.a.hostname"
    );
    assert!(environment_handle("").is_err());
    let registry = EnvironmentRegistry::<()>::from_config(&valid()).unwrap();
    assert_eq!(
        registry.config().limits(),
        json!({ "maxMessageBytes": 1024 })
    );
    for (patch, field) in [
        (json!({ "maxFrameBytes": 0 }), "maxFrameBytes"),
        (json!({ "maxFrameBytes": 1023 }), "maxFrameBytes"),
        (json!({ "maxMessageBytes": 1023 }), "maxMessageBytes"),
    ] {
        let error = Config::parse(&with(patch)).unwrap_err();
        assert!(error.contains(&format!("\"{field}\"")), "{error}");
    }
    assert!(Config::parse(&with(json!({ "maxFrameBytes": 2048 })))
        .unwrap_err()
        .contains("maxFrameBytes must not exceed maxMessageBytes"));
    let mut without = valid();
    without.as_object_mut().unwrap().remove("maxMessageBytes");
    assert!(Config::parse(&without)
        .unwrap_err()
        .contains("\"maxMessageBytes\""));
}

// Exact zod 4 messages, recorded from the original schema in the checks copy.
#[test]
fn config_errors_match_zod_messages() {
    assert_eq!(
        Config::parse(&with(json!({ "maxFrameBytes": 0 }))).unwrap_err(),
        "[\n  {\n    \"origin\": \"number\",\n    \"code\": \"too_small\",\n    \"minimum\": 0,\n    \"inclusive\": false,\n    \"path\": [\n      \"maxFrameBytes\"\n    ],\n    \"message\": \"Too small: expected number to be >0\"\n  },\n  {\n    \"origin\": \"number\",\n    \"code\": \"too_small\",\n    \"minimum\": 1024,\n    \"inclusive\": true,\n    \"path\": [\n      \"maxFrameBytes\"\n    ],\n    \"message\": \"Too small: expected number to be >=1024\"\n  }\n]"
    );
    assert_eq!(
        Config::parse(&with(json!({ "maxMessageBytes": 1023 }))).unwrap_err(),
        "[\n  {\n    \"origin\": \"number\",\n    \"code\": \"too_small\",\n    \"minimum\": 1024,\n    \"inclusive\": true,\n    \"path\": [\n      \"maxMessageBytes\"\n    ],\n    \"message\": \"Too small: expected number to be >=1024\"\n  },\n  {\n    \"code\": \"custom\",\n    \"path\": [\n      \"maxFrameBytes\"\n    ],\n    \"message\": \"maxFrameBytes must not exceed maxMessageBytes\"\n  }\n]"
    );
    assert_eq!(
        Config::parse(&with(json!({ "maxPending": 1.5 }))).unwrap_err(),
        "[\n  {\n    \"expected\": \"int\",\n    \"format\": \"safeint\",\n    \"code\": \"invalid_type\",\n    \"path\": [\n      \"maxPending\"\n    ],\n    \"message\": \"Invalid input: expected int, received number\"\n  }\n]"
    );
    assert_eq!(
        Config::parse(&with(json!({ "maxPending": 2147483648u64 }))).unwrap_err(),
        "[\n  {\n    \"origin\": \"number\",\n    \"code\": \"too_big\",\n    \"maximum\": 2147483647,\n    \"inclusive\": true,\n    \"path\": [\n      \"maxPending\"\n    ],\n    \"message\": \"Too big: expected number to be <=2147483647\"\n  }\n]"
    );
    assert_eq!(
        Config::parse(&with(json!({ "extra": 1 }))).unwrap_err(),
        "[\n  {\n    \"code\": \"unrecognized_keys\",\n    \"keys\": [\n      \"extra\"\n    ],\n    \"path\": [],\n    \"message\": \"Unrecognized key: \\\"extra\\\"\"\n  }\n]"
    );
    assert_eq!(
        environment_handle("").unwrap_err(),
        "[\n  {\n    \"origin\": \"string\",\n    \"code\": \"too_small\",\n    \"minimum\": 1,\n    \"inclusive\": true,\n    \"path\": [],\n    \"message\": \"Too small: expected string to have >=1 characters\"\n  }\n]"
    );
    assert_eq!(Config::default().max_frame_bytes, 1024 * 1024);
}

fn info(handle: &str, name: &str) -> EnvironmentInfo {
    EnvironmentInfo {
        handle: handle.into(),
        display_name: name.into(),
    }
}

// loader-composition.spec.ts: change events once per registration and effective unregistration, after list().
#[test]
fn emits_change_once_per_registration_and_effective_unregistration() {
    let mut registry = EnvironmentRegistry::<&str>::new(Config::default());
    let seen = Rc::new(RefCell::new(Vec::<Vec<String>>::new()));
    let sink = Rc::clone(&seen);
    registry.on_change(move |list| {
        sink.borrow_mut()
            .push(list.iter().map(|i| i.handle.clone()).collect());
        Ok(())
    });
    registry.register(info("local", "local"), "t").unwrap();
    let direct = info("direct", "Direct");
    let dispose = registry.register(direct.clone(), "t").unwrap();
    assert!(registry
        .register(direct.clone(), "t")
        .unwrap_err()
        .contains("already registered"));
    assert!(registry.unregister(dispose).is_some());
    assert!(registry.unregister(dispose).is_none());
    let replacement = registry.register(direct.clone(), "t").unwrap();
    assert!(registry.unregister(dispose).is_none());
    registry.unregister(replacement);
    assert_eq!(
        *seen.borrow(),
        vec![
            vec!["local".to_string()],
            vec!["local".into(), "direct".into()],
            vec!["local".into()],
            vec!["local".into(), "direct".into()],
            vec!["local".into()],
        ]
    );
    let error = registry.get("direct").unwrap_err();
    assert_eq!(
        error.message,
        "Environment \"direct\" is not registered; registered: local"
    );
    assert_eq!(error.code.as_str(), "ENVIRONMENT_UNREACHABLE");
}

// loader-composition.spec.ts: failing listeners are logged without undoing the change or skipping others.
#[test]
fn logs_failing_listeners_without_skipping_others() {
    let mut registry = EnvironmentRegistry::<()>::new(Config::default());
    registry.on_change(|_| Err("listener threw".into()));
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&seen);
    registry.on_change(move |list| {
        sink.borrow_mut().push(list.len());
        Ok(())
    });
    let id = registry.register(info("observed", "Observed"), ()).unwrap();
    registry.unregister(id);
    assert_eq!(*seen.borrow(), vec![1, 0]);
    assert_eq!(
        registry.warnings,
        vec![
            "An environments/change listener failed: listener threw",
            "An environments/change listener failed: listener threw"
        ]
    );
    assert_eq!(
        registry.get("x").unwrap_err().message,
        "Environment \"x\" is not registered; registered: none"
    );
}

// loader-composition.spec.ts: an old disposer does not remove a replacement with the same handle.
#[test]
fn old_disposer_keeps_the_replacement() {
    let mut registry = EnvironmentRegistry::<()>::new(Config::default());
    let i = info("replace", "Replacement");
    let old = registry.register(i.clone(), ()).unwrap();
    registry.unregister(old);
    let replacement = registry.register(i.clone(), ()).unwrap();
    registry.unregister(old);
    assert_eq!(registry.get("replace").unwrap(), i);
    registry.unregister(replacement);
    assert!(registry.get("replace").is_err());
}

fn auth(protocol: Value, mechanisms: Value) -> Value {
    json!({ "protocol": protocol, "mechanisms": mechanisms,
        "limits": { "maxFrameBytes": 1024, "maxMessageBytes": 4096, "maxPending": 2, "cancelGraceMs": 10, "killGraceMs": 5 } })
}

// daemon.spec.ts: protocol and mechanism negotiation of `auth`.
#[test]
fn authenticates_with_protocol_and_mechanism() {
    let session = authenticate(&auth(json!(3), json!(["transport"])), &["transport"]).unwrap();
    assert_eq!(session.mechanism, "transport");
    assert_eq!(session.limits.max_message_bytes, 4096);
    assert_eq!(session.kill_grace_ms, 5);
    assert_eq!(
        authenticate(&auth(json!(2), json!(["transport"])), &["transport"]).unwrap_err(),
        "Execution environment daemon speaks protocol 3; the host speaks 2"
    );
    assert_eq!(
        authenticate(&auth(json!(3), json!(["token"])), &["transport"]).unwrap_err(),
        "Execution environment daemon accepts transport; the host offered token"
    );
    let mut bad = auth(json!(3), json!(["transport"]));
    bad["limits"]["maxFrameBytes"] = json!(8192);
    assert!(authenticate(&bad, &["transport"])
        .unwrap_err()
        .contains("maxFrameBytes must not exceed maxMessageBytes"));
    bad["limits"]["connectTimeoutMs"] = json!(1);
    assert!(authenticate(&bad, &["transport"])
        .unwrap_err()
        .contains("Unrecognized key: \\\"connectTimeoutMs\\\""));
}

#[test]
fn admits_definitions_by_hash() {
    let hash = definition_hash("() => 1", &["a"]);
    assert_eq!(
        admit_definition(&hash, Some(("() => 1", &["a"])), |_| None).unwrap(),
        ("() => 1".to_string(), vec!["a".to_string()])
    );
    assert_eq!(
        admit_definition(&hash, Some(("() => 2", &["a"])), |_| None).unwrap_err(),
        format!("Execution environment definition does not match its hash {hash}")
    );
    assert_eq!(
        admit_definition(&hash, None, |_| None).unwrap_err(),
        format!("Execution environment connection holds no definition with hash {hash}")
    );
}

// protocol.spec.ts: frame boundaries, empty and oversized frames, NDJSON peers and truncated frames.
#[test]
fn reads_frames_across_chunks_and_rejects_bad_sizes() {
    let mut reader = FrameReader::new();
    let mut bytes = frame(b"hello");
    bytes.extend(frame(b"world!"));
    let mut got = Vec::new();
    for byte in &bytes {
        got.extend(reader.push(std::slice::from_ref(byte), 1024).unwrap());
    }
    assert_eq!(got, vec![b"hello".to_vec(), b"world!".to_vec()]);
    reader.end().unwrap();
    assert_eq!(
        FrameReader::new().push(b"{\"type\":1}\n", 1024).unwrap_err(),
        "Execution environment peer sent newline-delimited JSON, which protocol 2 and earlier use; this peer speaks protocol 3"
    );
    assert_eq!(
        FrameReader::new().push(&[0, 0, 0, 0], 1024).unwrap_err(),
        "Execution environment peer sent a frame of 0 bytes; frames hold 1 to 1024 bytes"
    );
    assert_eq!(
        FrameReader::new().push(&[0, 0, 4, 1], 1024).unwrap_err(),
        "Execution environment peer sent a frame of 1025 bytes; frames hold 1 to 1024 bytes"
    );
    let mut partial = FrameReader::new();
    partial.push(&[0, 0], 1024).unwrap();
    assert!(partial
        .end()
        .unwrap_err()
        .contains("disconnected during a frame"));
}

fn js(value: Value) -> JsGraph {
    JsGraph::from_json(&value)
}

#[test]
fn validates_frames_and_cuts_error_texts() {
    assert!(validate_frame(&js(
        json!({ "type": "request", "id": 1, "method": "run", "params": null })
    ))
    .is_ok());
    // Zod 4.6.6, recorded with the original's own copy: `{ params: z.unknown() }` rejects a missing `params` and
    // accepts `params: undefined`; likewise `value`. `id` may not be absent either.
    assert!(validate_frame(&js(json!({ "type": "request", "id": 1, "method": "run" }))).is_err());
    assert!(validate_frame(&js(json!({ "type": "result", "id": 1 }))).is_err());
    let with_undefined = |frame: Value, key: &str| {
        let mut graph = js(frame);
        let JsValue::Ref(root) = graph.root.clone() else {
            unreachable!()
        };
        let Some(JsHeap::Object(properties)) = graph.heap.get_mut(root) else {
            unreachable!()
        };
        properties.push((key.into(), JsValue::Undefined));
        graph
    };
    assert!(validate_frame(&with_undefined(
        json!({ "type": "request", "id": 1, "method": "run" }),
        "params"
    ))
    .is_ok());
    assert!(validate_frame(&with_undefined(
        json!({ "type": "result", "id": 1 }),
        "value"
    ))
    .is_ok());
    assert!(validate_frame(&js(json!({ "type": "request", "method": "run" }))).is_err());
    assert!(validate_frame(&js(
        json!({ "type": "request", "id": 0, "method": "run", "params": null })
    ))
    .is_err());
    assert!(validate_frame(&js(
        json!({ "type": "error", "id": 2, "error": { "name": "E", "message": "m", "code": "X" } })
    ))
    .is_ok());
    assert!(validate_frame(&js(json!({ "type": "cancel", "id": 2, "extra": 1 }))).is_err());
    assert!(validate_frame(&js(json!([1]))).is_err());
    assert_eq!(cut_error_text("short", 1024), "short");
    let long = "x".repeat(300);
    let cut = cut_error_text(&long, 1024);
    assert_eq!(cut.encode_utf16().count(), 224);
    assert!(cut.ends_with('\u{2026}'));
}

// daemon.spec.ts: exec output, stdin, exit status and the output byte limit.
#[cfg(unix)]
#[test]
fn exec_runs_processes_with_an_output_limit() {
    let options = ExecOptions {
        max_bytes: 1024,
        kill_grace_ms: 100,
        input: Some("piped".into()),
        ..ExecOptions::default()
    };
    let result = exec(&["sh", "-c", "cat; echo err >&2; exit 3"], &options).unwrap();
    assert_eq!(result.exit_code, Some(3));
    assert_eq!(result.stdout, "piped");
    assert_eq!(result.stderr, "err\n");
    assert_eq!(
        exec(&["sh", "-c", "yes"], &options).unwrap_err(),
        WorkerFailure::error("exec output exceeds 1024 bytes")
    );
    let no_command = exec(&[], &options).unwrap_err();
    assert_eq!(
        (no_command.name.as_str(), no_command.message.as_str()),
        ("TypeError", "exec requires a command")
    );
    let missing = exec(&["/nonexistent/dsh-exec-probe"], &options).unwrap_err();
    assert_eq!(missing.message, "spawn /nonexistent/dsh-exec-probe ENOENT");
    assert_eq!(missing.code.as_deref(), Some("ENOENT"));
    let killed = exec(&["sh", "-c", "kill -TERM $$"], &options).unwrap();
    assert_eq!(killed.signal.as_deref(), Some("SIGTERM"));
    assert_eq!(killed.exit_code, None);
}

// daemon.ts `exec`: the abort escalation runs on its own timer, so a descendant that ignores SIGTERM and holds the
// output pipes open after the direct child exited is killed after the grace period.
#[cfg(unix)]
#[test]
fn exec_escalates_an_abort_past_a_descendant_holding_the_pipes() {
    let cancel = ExecCancel::new();
    let options = ExecOptions {
        max_bytes: 1024,
        kill_grace_ms: 200,
        cancel: Some(cancel.clone()),
        ..ExecOptions::default()
    };
    let setter = cancel.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        setter.cancel();
    });
    let started = std::time::Instant::now();
    let result = exec(&["sh", "-c", "(trap '' TERM; sleep 30) & exit 0"], &options);
    let reason = result.unwrap_err();
    assert_eq!(
        (reason.name.as_str(), reason.message.as_str()),
        ("AbortError", "This operation was aborted")
    );
    assert!(
        started.elapsed() < std::time::Duration::from_secs(10),
        "{:?}",
        started.elapsed()
    );
}

// protocol.ts `frameSchema`: `part` data must be `instanceof Uint8Array` (a `Buffer` is one; other views are not).
#[test]
fn part_frames_carry_bytes_only() {
    let part = |data: Option<JsHeap>, json_data: Value| {
        let mut graph =
            js(json!({ "type": "part", "id": 1, "reply": false, "size": 2, "data": json_data }));
        if let Some(data) = data {
            let data = graph.alloc(data);
            let JsValue::Ref(root) = graph.root.clone() else {
                unreachable!()
            };
            let Some(JsHeap::Object(properties)) = graph.heap.get_mut(root) else {
                unreachable!()
            };
            properties
                .iter_mut()
                .find(|(k, _)| k.eq_str("data"))
                .unwrap()
                .1 = data;
        }
        graph
    };
    let view = |kind: js_value::ViewType| JsHeap::View {
        kind,
        bytes: vec![0, 255],
    };
    assert!(validate_frame(&part(Some(view(js_value::ViewType::UINT8)), json!(null))).is_ok());
    assert!(validate_frame(&part(Some(view(js_value::ViewType::BUFFER)), json!(null))).is_ok());
    for data in [
        Some(view(js_value::ViewType::INT8)),
        Some(view(js_value::ViewType::UINT8_CLAMPED)),
        Some(JsHeap::ArrayBuffer(vec![0, 255])),
        None,
    ] {
        assert!(validate_frame(&part(data, json!([0, 255]))).is_err());
    }
}

// daemon.ts `exec`: the abort listener is removed only at `close`, so a cancellation that lands while the child is
// finishing still fails the exec; a cancellation before the start refuses it.
#[cfg(unix)]
#[test]
fn exec_honours_a_cancellation_until_close() {
    let cancel = ExecCancel::new();
    let options = ExecOptions {
        max_bytes: 1024,
        kill_grace_ms: 10,
        cancel: Some(cancel.clone()),
        ..ExecOptions::default()
    };
    // The child closes its output, then lingers briefly: the cancellation arrives before close.
    let setter = cancel.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(100));
        setter.cancel();
    });
    let result = exec(&["sh", "-c", "exec >/dev/null 2>&1; sleep 0.3"], &options);
    assert_eq!(result.unwrap_err().message, "This operation was aborted");
    assert_eq!(
        exec(&["true"], &options).unwrap_err().message,
        "This operation was aborted"
    );
    let fresh = ExecOptions {
        max_bytes: 1024,
        cancel: Some(ExecCancel::new()),
        ..ExecOptions::default()
    };
    assert_eq!(exec(&["true"], &fresh).unwrap().exit_code, Some(0));
    // A cancellation after close leaves the settled exec alone.
    let late = fresh.cancel.clone().unwrap();
    late.cancel();
    assert_eq!(
        exec(&["true"], &fresh).unwrap_err().message,
        "This operation was aborted"
    );
}

// daemon.ts `exec`: `failure ??= asError(signal.reason)`, so the exec fails with the caller's reason (a run's end
// aborts with "Execution environment run finished"), and the first reason stays.
#[cfg(unix)]
#[test]
fn exec_fails_with_the_cancellations_reason() {
    let cancel = ExecCancel::new();
    let options = ExecOptions {
        max_bytes: 1024,
        kill_grace_ms: 10,
        cancel: Some(cancel.clone()),
        ..ExecOptions::default()
    };
    let setter = cancel.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(100));
        setter.cancel_with(WorkerFailure {
            name: "RunEnded".into(),
            message: "Execution environment run finished".into(),
            code: Some("E_RUN".into()),
        });
        setter.cancel_with("ignored");
    });
    let result = exec(&["sleep", "5"], &options);
    // The reason keeps its name, message and code.
    let reason = WorkerFailure {
        name: "RunEnded".into(),
        message: "Execution environment run finished".into(),
        code: Some("E_RUN".into()),
    };
    assert_eq!(result.unwrap_err(), reason);
    assert_eq!(cancel.reason(), Some(reason.clone()));
    assert_eq!(exec(&["true"], &options).unwrap_err(), reason);
    // Subscribing to a cancelled signal returns its reason instead of registering.
    assert_eq!(cancel.on_cancel(|_| {}), Err(reason));
}

// `node:v8` `serialize`/`deserialize` recorded with Node 24.22.3 (v8_fixtures.json, from exp-scripts/environment/
// v8-fixtures.mjs; Node 26.13.1 writes the same bytes): every recorded encoding decodes and encodes back to the same
// bytes, and the refused inputs fail with Node's messages.
#[test]
fn the_v8_codec_reads_and_writes_what_node_does() {
    let record: Value = serde_json::from_str(include_str!("v8_fixtures.json")).unwrap();
    assert_eq!(record["node"], "v24.22.3");
    let hex = |text: &str| -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
            .collect()
    };
    let cases = record["cases"].as_array().unwrap();
    assert!(cases.len() >= 90);
    for case in cases {
        let (expr, bytes) = (case[0].as_str().unwrap(), hex(case[1].as_str().unwrap()));
        let graph = js_value::deserialize(&bytes).unwrap_or_else(|e| panic!("{expr}: {e}"));
        assert_eq!(
            js_value::serialize(&graph).unwrap(),
            bytes,
            "{expr}: {graph:?}"
        );
    }
    for case in record["refused"].as_array().unwrap() {
        let (input, expected) = (hex(case[0].as_str().unwrap()), case[1].as_str().unwrap());
        match js_value::deserialize(&input) {
            Ok(_) => assert!(expected.starts_with("ok: "), "{case}"),
            Err(message) => assert_eq!(message, expected, "{case}"),
        }
    }
    let decode = |expr: &str| {
        let case = cases.iter().find(|c| c[0] == expr).unwrap();
        js_value::deserialize(&hex(case[1].as_str().unwrap())).unwrap()
    };
    // Identity: one `Uint8Array` reached three ways is one object.
    let shared =
        decode("(() => { const u = new Uint8Array([7]); return { a: u, b: u, c: [u] } })()");
    let a = shared.property(&shared.root, "a").unwrap();
    assert_eq!(shared.property(&shared.root, "b"), Some(a));
    let Some(JsHeap::Array { items, .. }) =
        shared.object(shared.property(&shared.root, "c").unwrap())
    else {
        panic!()
    };
    assert_eq!(&items[0], a);
    assert_eq!(
        shared.object(a),
        Some(&JsHeap::View {
            kind: js_value::ViewType::UINT8,
            bytes: vec![7]
        })
    );
    // A cycle, `undefined`, `-0`, bigints and a lone surrogate survive.
    let cycle = decode("(() => { const o = { name: \"self\" }; o.self = o; return o })()");
    assert_eq!(cycle.property(&cycle.root, "self"), Some(&cycle.root));
    let request = decode("({ type: \"request\", id: 1, method: \"run\", params: { run: 1, hash: \"ab\", args: [1, { x: undefined }] } })");
    let args = request
        .property(request.property(&request.root, "params").unwrap(), "args")
        .unwrap();
    let Some(JsHeap::Array { items, .. }) = request.object(args) else {
        panic!()
    };
    assert_eq!(request.property(&items[1], "x"), Some(&JsValue::Undefined));
    assert!(matches!(decode("-0").root, JsValue::Number(n) if n == 0.0 && n.is_sign_negative()));
    assert_eq!(
        decode("-1n").root,
        JsValue::BigInt(js_value::JsBigInt::from_i128(-1))
    );
    assert_eq!(
        decode("18446744073709551616n").root,
        JsValue::BigInt(js_value::JsBigInt::from_i128(1 << 64))
    );
    assert_eq!(
        decode("'a\\ud800b'").root,
        JsValue::String(JsString(vec![0x61, 0xD800, 0x62]))
    );
    let holes = decode("[1, , 3]");
    assert_eq!(
        holes.object(&holes.root),
        Some(&JsHeap::SparseArray {
            length: 3,
            items: vec![(0, JsValue::Number(1.0)), (2, JsValue::Number(3.0))],
            properties: vec![],
        })
    );
    // `extract` keeps sharing inside the extracted value.
    let params = request.extract(request.property(&request.root, "params").unwrap());
    assert_eq!(params.heap.len(), 3);
    let inner = shared.extract(&shared.root);
    assert_eq!(
        js_value::serialize(&inner).unwrap(),
        js_value::serialize(&shared).unwrap()
    );
    // Canonical index keys only: "+1", "01", "1.0" stay string keys, as the recording shows.
    assert_eq!(js_value::array_index(&JsString::from("+1")), None);
    assert_eq!(js_value::array_index(&JsString::from("01")), None);
    assert_eq!(
        js_value::array_index(&JsString::from("4294967294")),
        Some(4_294_967_294)
    );
    assert_eq!(js_value::array_index(&JsString::from("4294967295")), None);
    // A resizable buffer keeps its maximum.
    let rab = decode("(() => { const b = new ArrayBuffer(3, { maxByteLength: 12 }); new Uint8Array(b).set([1, 2, 3]); return b })()");
    assert_eq!(
        rab.object(&rab.root),
        Some(&JsHeap::ResizableArrayBuffer {
            bytes: vec![1, 2, 3],
            max_byte_length: 12
        })
    );
    // No depth bound either way, on this thread's own stack: 200,000 nested arrays and errors.
    let mut deep = JsGraph::default();
    for i in 0..200_000 {
        let inner = std::mem::replace(&mut deep.root, JsValue::Null);
        deep.root = deep.alloc(if i % 2 == 0 {
            JsHeap::Array {
                items: vec![inner],
                properties: vec![],
            }
        } else {
            JsHeap::Error {
                prototype: js_value::ErrorPrototype::Error,
                message: None,
                stack: None,
                cause: Some(inner),
            }
        });
    }
    let bytes = js_value::serialize(&deep).unwrap();
    let back = js_value::deserialize(&bytes).unwrap();
    assert_eq!(back.heap.len(), 200_000);
    assert_eq!(js_value::serialize(&back).unwrap(), bytes);
    assert_eq!(
        js_value::serialize(&back.extract(&back.root)).unwrap(),
        bytes
    );
    // Nested arrays each declaring 100,000 elements against the same remaining bytes are refused without reserving
    // them (75,000 open arrays would otherwise ask for hundreds of gigabytes).
    let mut nested = vec![0xFF, 0x0F];
    for _ in 0..100_000 {
        nested.extend_from_slice(&[b'A', 0xA0, 0x8D, 0x06]);
    }
    assert!(js_value::deserialize(&nested).is_err());
    // Node 24.22.3: a length past V8's `FixedArray::kMaxLength` (134,217,728) is refused even with the bytes
    // there, and a length is read into 32 bits, so `8080808010` is 0 and the array is empty.
    let mut huge = vec![0xFF, 0x0F, b'A', 0x81, 0x80, 0x80, 0x40];
    huge.resize(huge.len() + 134_217_737, b'_');
    assert_eq!(
        js_value::deserialize(&huge).unwrap_err(),
        "Unable to deserialize cloned data."
    );
    drop(huge);
    // At most five bytes are read, so after `8080808080` the `$` is the end tag; one byte more is refused.
    for bytes in [
        &[
            0xFF, 0x0F, b'A', 0x80, 0x80, 0x80, 0x80, 0x10, b'$', 0x00, 0x00,
        ][..],
        &[
            0xFF, 0x0F, b'A', 0x80, 0x80, 0x80, 0x80, 0x80, b'$', 0x00, 0x00,
        ][..],
    ] {
        let empty = js_value::deserialize(bytes).unwrap();
        assert!(matches!(
            &empty.heap[..],
            [JsHeap::Array { items, properties }] if items.is_empty() && properties.is_empty()
        ));
    }
    assert!(js_value::deserialize(&[
        0xFF, 0x0F, b'A', 0x80, 0x80, 0x80, 0x80, 0x80, 0x01, b'$', 0x00, 0x00
    ])
    .is_err());
    // Truncated deep input is refused, not overflowed.
    assert!(js_value::deserialize(&bytes[..bytes.len() / 2]).is_err());
}

struct Scripted {
    terminated: Mutex<Vec<u64>>,
    script: Box<dyn Fn(&JsGraph, &RunScope) -> Result<JsGraph, WorkerFailure> + Send + Sync>,
}

impl DefinitionRunner for Scripted {
    fn run(
        &self,
        _hash: &str,
        _definition: &RunDefinition,
        args: &JsGraph,
        scope: &RunScope,
    ) -> Result<JsGraph, WorkerFailure> {
        (self.script)(args, scope)
    }

    fn terminate(&self, run: u64) {
        self.terminated.lock().unwrap().push(run);
    }
}

struct Echo;

impl OriginCaller for Echo {
    fn call(
        &self,
        run: u64,
        method: &str,
        params: &JsGraph,
        signal: &ExecCancel,
    ) -> Result<JsGraph, WorkerFailure> {
        if method == "wait" {
            while !signal.is_cancelled() {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            return Err(signal.reason().unwrap());
        }
        let mut out = params.clone();
        let echoed = out.root.clone();
        out.root = out.alloc(JsHeap::Array {
            items: vec![
                JsValue::Number(run as f64),
                JsValue::String(method.into()),
                echoed,
            ],
            properties: vec![],
        });
        Ok(out)
    }
}

fn run_with(
    script: impl Fn(&JsGraph, &RunScope) -> Result<JsGraph, WorkerFailure> + Send + Sync + 'static,
    signal: &ExecCancel,
    processes: &daemon::ProcessSet,
) -> (Result<JsGraph, WorkerFailure>, Arc<Scripted>) {
    let scripted = Arc::new(Scripted {
        terminated: Mutex::new(Vec::new()),
        script: Box::new(script),
    });
    let runner: Arc<dyn DefinitionRunner> = scripted.clone();
    let origin: Arc<dyn OriginCaller> = Arc::new(Echo);
    let limits = RunLimits {
        max_message_bytes: 1024,
        kill_grace_ms: 50,
        cancel_grace_ms: 400,
    };
    let definition = RunDefinition {
        source: "async () => 1".into(),
        methods: vec!["echo".into()],
    };
    let args = JsGraph::primitive(JsValue::String("arg".into()));
    let result = execute(
        &runner,
        &origin,
        processes,
        limits,
        7,
        "h",
        &definition,
        &args,
        signal,
    );
    (result, scripted)
}

// daemon.ts `execute`: a worker's `exec` runs under the session's limits and `call` reaches the host with the run id;
// the run's end aborts what it left running, and later requests through its scope are refused with that end.
#[cfg(unix)]
#[test]
fn a_run_reaches_exec_and_the_origin_within_its_limits() {
    let processes = daemon::ProcessSet::default();
    let kept: Arc<Mutex<Option<RunScope>>> = Arc::default();
    let keep = Arc::clone(&kept);
    let (result, _) = run_with(
        move |args, scope| {
            assert_eq!(args.root, JsValue::String("arg".into()));
            assert_eq!(scope.limits().max_message_bytes, 1024);
            let out = scope.exec(&["sh", "-c", "printf hi"], None, None)?;
            assert_eq!(out.stdout, "hi");
            assert_eq!(
                scope
                    .exec(&["sh", "-c", "yes"], None, None)
                    .unwrap_err()
                    .message,
                "exec output exceeds 1024 bytes"
            );
            let missing = scope.exec(&["/nonexistent/x"], None, None).unwrap_err();
            assert_eq!(
                (missing.name.as_str(), missing.code.as_deref()),
                ("Error", Some("ENOENT"))
            );
            assert_eq!(scope.exec(&[], None, None).unwrap_err().name, "TypeError");
            // A process still running when the run settles is ended by the run's end.
            let lingering = scope.clone();
            std::thread::spawn(move || lingering.exec(&["sleep", "30"], None, None));
            *keep.lock().unwrap() = Some(scope.clone());
            let answer = scope.call("echo", &JsGraph::primitive(JsValue::Number(5.0)))?;
            Ok(answer)
        },
        &ExecCancel::new(),
        &processes,
    );
    let answer = result.unwrap();
    let Some(JsHeap::Array { items, .. }) = answer.object(&answer.root) else {
        panic!()
    };
    assert_eq!(
        items,
        &vec![
            JsValue::Number(7.0),
            JsValue::String("echo".into()),
            JsValue::Number(5.0)
        ]
    );
    let started = std::time::Instant::now();
    while processes.active() > 0 && started.elapsed() < std::time::Duration::from_secs(1) {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    processes.wait_idle();
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
    let scope = kept.lock().unwrap().take().unwrap();
    assert_eq!(
        scope.exec(&["true"], None, None).unwrap_err().message,
        "Execution environment run finished"
    );
    assert_eq!(
        scope.call("echo", &JsGraph::default()).unwrap_err().message,
        "Execution environment run finished"
    );
}

// daemon.ts `execute`: the caller's cancellation reaches the worker and its origin calls with the caller's reason; a
// worker that does not settle within half the cancel grace fails the run and is terminated.
#[test]
fn a_cancelled_run_settles_or_is_terminated() {
    let processes = daemon::ProcessSet::default();
    let signal = ExecCancel::new();
    let setter = signal.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(50));
        setter.cancel_with(CANCELLED);
    });
    let (result, scripted) = run_with(
        |_, scope| scope.call("wait", &JsGraph::default()),
        &signal,
        &processes,
    );
    assert_eq!(result.unwrap_err().message, CANCELLED);
    assert!(scripted.terminated.lock().unwrap().is_empty());

    let signal = ExecCancel::new();
    let setter = signal.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(50));
        setter.cancel();
    });
    let started = std::time::Instant::now();
    let (result, scripted) = run_with(
        |_, _| {
            std::thread::sleep(std::time::Duration::from_secs(3));
            Ok(JsGraph::default())
        },
        &signal,
        &processes,
    );
    assert_eq!(
        result.unwrap_err().message,
        "Execution environment run did not stop within 200 ms of its cancellation; its worker was terminated"
    );
    assert!(started.elapsed() < std::time::Duration::from_secs(2));
    assert_eq!(*scripted.terminated.lock().unwrap(), vec![7]);
    // The run's listener is gone: a later cancellation of the caller's signal reaches nothing.
    assert!(signal.on_cancel(|_| {}).is_err());

    // A cancellation already there at subscription arms the same half-grace stop.
    let signal = ExecCancel::new();
    signal.cancel();
    let started = std::time::Instant::now();
    let (result, scripted) = run_with(
        |_, _| {
            std::thread::sleep(std::time::Duration::from_secs(3));
            Ok(JsGraph::default())
        },
        &signal,
        &processes,
    );
    assert_eq!(
        result.unwrap_err().message,
        "Execution environment run did not stop within 200 ms of its cancellation; its worker was terminated"
    );
    assert!(started.elapsed() < std::time::Duration::from_secs(2));
    assert_eq!(*scripted.terminated.lock().unwrap(), vec![7]);
}

// environment-local/-ssh `open`: one thread blocks reading the daemon while another writes, closes its input, waits
// or terminates it; stderr keeps its tail up to the cap.
#[cfg(unix)]
#[test]
fn a_daemon_connection_reads_while_others_write_and_terminate() {
    use daemon::{DaemonSpawn, DaemonSpawner, LocalDaemonSpawner};
    let argv: Vec<String> = ["sh", "-c", "cat; printf 0123456789 >&2; exit 4"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let spec = DaemonSpawn {
        argv: &argv,
        cwd: None,
        env: &[],
        grace_ms: 200,
        max_stderr_bytes: 4,
    };
    let connection = LocalDaemonSpawner.spawn(&spec).unwrap();
    let (mut reader, mut writer, control) =
        (connection.reader, connection.writer, connection.control);
    let reading = std::thread::spawn(move || {
        let mut all = Vec::new();
        let mut buffer = [0u8; 16];
        loop {
            match reader.receive(&mut buffer).unwrap() {
                0 => return all,
                n => all.extend_from_slice(&buffer[..n]),
            }
        }
    });
    writer.send(&frame_bytes(b"ping")).unwrap();
    drop(writer);
    assert_eq!(reading.join().unwrap(), frame_bytes(b"ping"));
    assert_eq!(control.wait().unwrap(), (Some(4), None));
    assert_eq!(control.stderr(), "6789");
    control.terminate();

    // Termination while a reader is blocked: SIGTERM is ignored, SIGKILL follows after the grace.
    let argv: Vec<String> = ["sh", "-c", "trap '' TERM; while :; do sleep 1; done"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let spec = DaemonSpawn {
        argv: &argv,
        cwd: None,
        env: &[],
        grace_ms: 100,
        max_stderr_bytes: 64,
    };
    let connection = LocalDaemonSpawner.spawn(&spec).unwrap();
    let mut reader = connection.reader;
    let blocked = std::thread::spawn(move || reader.receive(&mut [0u8; 8]).unwrap());
    std::thread::sleep(std::time::Duration::from_millis(100));
    let started = std::time::Instant::now();
    connection.control.terminate();
    connection.control.terminate();
    assert_eq!(
        connection.control.wait().unwrap(),
        (None, Some("SIGKILL".to_string()))
    );
    assert_eq!(blocked.join().unwrap(), 0);
    assert!(started.elapsed() < std::time::Duration::from_secs(3));
    let missing = vec!["/nonexistent/daemon".to_string()];
    let spec = DaemonSpawn {
        argv: &missing,
        ..spec
    };
    assert_eq!(
        LocalDaemonSpawner.spawn(&spec).err().unwrap(),
        "spawn /nonexistent/daemon ENOENT"
    );
}

// subprocess-local `spawn.ts`: termination owns the process group, so a descendant that ignores SIGTERM is killed
// after the grace even though the daemon itself already exited; and stderr stops at the wait boundary, so a survivor
// holding it cannot add to the tail afterwards.
#[cfg(unix)]
#[test]
fn a_daemon_termination_reaches_the_whole_group_and_stderr_stops_at_the_wait() {
    use daemon::{DaemonSpawn, DaemonSpawner, LocalDaemonSpawner};
    let script =
        "trap 'exit 0' TERM; (trap '' TERM; exec sleep 30) </dev/null >/dev/null 2>&1 & echo $!; \
                  while :; do sleep 0.05; done";
    let argv: Vec<String> = vec!["sh".into(), "-c".into(), script.into()];
    let spec = DaemonSpawn {
        argv: &argv,
        cwd: None,
        env: &[],
        grace_ms: 200,
        max_stderr_bytes: 64,
    };
    let connection = LocalDaemonSpawner.spawn(&spec).unwrap();
    let mut reader = connection.reader;
    let mut line = Vec::new();
    let mut buffer = [0u8; 32];
    while !line.contains(&b'\n') {
        let n = reader.receive(&mut buffer).unwrap();
        assert!(n > 0, "the daemon printed its child");
        line.extend_from_slice(&buffer[..n]);
    }
    let pid: i32 = String::from_utf8_lossy(&line).trim().parse().unwrap();
    let alive = |pid: i32| unsafe { libc::kill(pid, 0) == 0 };
    assert!(alive(pid));
    connection.control.terminate();
    assert_eq!(connection.control.wait().unwrap(), (Some(0), None));
    let started = std::time::Instant::now();
    while alive(pid) && started.elapsed() < std::time::Duration::from_secs(5) {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(!alive(pid), "the descendant outlived the escalation");

    // A first termination after the daemon's own exit still reaches the descendant it left, and none follows the
    // group's observed exit.
    let script = "(trap '' TERM; exec sleep 30) </dev/null >/dev/null 2>&1 & echo $!; exit 0";
    let argv: Vec<String> = vec!["sh".into(), "-c".into(), script.into()];
    let spec = DaemonSpawn {
        argv: &argv,
        cwd: None,
        env: &[],
        grace_ms: 200,
        max_stderr_bytes: 64,
    };
    let connection = LocalDaemonSpawner.spawn(&spec).unwrap();
    let mut reader = connection.reader;
    let mut line = Vec::new();
    while !line.contains(&b'\n') {
        let n = reader.receive(&mut buffer).unwrap();
        assert!(n > 0, "the daemon printed its child");
        line.extend_from_slice(&buffer[..n]);
    }
    let pid: i32 = String::from_utf8_lossy(&line).trim().parse().unwrap();
    assert_eq!(connection.control.wait().unwrap(), (Some(0), None));
    assert!(alive(pid));
    connection.control.terminate();
    let started = std::time::Instant::now();
    while alive(pid) && started.elapsed() < std::time::Duration::from_secs(5) {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(
        !alive(pid),
        "a termination after the outcome left the descendant"
    );
    std::thread::sleep(std::time::Duration::from_millis(300));
    connection.control.terminate();

    let argv: Vec<String> = vec![
        "sh".into(),
        "-c".into(),
        "(sleep 0.4; printf late >&2) & printf early >&2; exit 0".into(),
    ];
    let spec = DaemonSpawn {
        argv: &argv,
        grace_ms: 100,
        ..spec
    };
    let connection = LocalDaemonSpawner.spawn(&spec).unwrap();
    assert_eq!(connection.control.wait().unwrap(), (Some(0), None));
    std::thread::sleep(std::time::Duration::from_millis(700));
    assert_eq!(connection.control.stderr(), "early");
}

// The atomic subscription: a cancellation racing `on_cancel` either runs the listener or is returned, never lost.
#[test]
fn a_cancellation_racing_the_subscription_is_never_lost() {
    for _ in 0..500 {
        let signal = ExecCancel::new();
        let setter = signal.clone();
        let racing = std::thread::spawn(move || setter.cancel_with("raced"));
        let heard = Arc::new(AtomicBool::new(false));
        let ran = Arc::clone(&heard);
        let subscribed = signal.on_cancel(move |reason| {
            assert_eq!(reason.message, "raced");
            ran.store(true, Ordering::SeqCst);
        });
        racing.join().unwrap();
        match subscribed {
            Ok(_) => assert!(heard.load(Ordering::SeqCst)),
            Err(reason) => {
                assert_eq!(reason.message, "raced");
                assert!(!heard.load(Ordering::SeqCst));
            }
        }
    }
}

fn frame_bytes(payload: &[u8]) -> Vec<u8> {
    super::frame(payload)
}

// subprocess-local `parseProcStat`, recorded with Node 24.22.3 (`exp-scripts/tmp/c6/stat7.mjs`), and
// `linuxProcessGroupLiveMember` proving nothing without a readable `/proc`.
#[test]
fn proc_stat_entries_parse_like_the_original() {
    let tail = " 0 0 0 0 0 0 0 0 0 0 0 0 0 0 4242";
    let rows: [(&str, Option<(i64, &str)>); 10] = [
        ("12 (sh) S 1 12 12 34816 12", Some((12, "S"))),
        ("13 (a b) c)) Z 12 12 12 0 -1", Some((12, "Z"))),
        ("14 (x) x 12 77 12 0 -1", Some((77, "x"))),
        ("15 (x) R 12 77 12 0 -1 0 0", None),
        ("(x) R 12 77 12 0 -1", None),
        (" (x) R 12 77 12 0 -1", Some((77, "R"))),
        ("16 (x) RR 12 77 12 0 -1", None),
        ("17 (x) R 12 9007199254740992 12 0 -1", None),
        ("18 (\u{FFFD}\u{FFFD}) S 1 9 9 0 -1", Some((9, "S"))),
        ("19 x) S 1 9 9 0 -1", None),
    ];
    for (row, expected) in rows {
        let text = if row.starts_with("15 ") {
            row.to_string()
        } else {
            format!("{row}{tail}")
        };
        let parsed = daemon::parse_proc_stat(&text);
        assert_eq!(
            parsed.as_ref().map(|(pgrp, state)| (*pgrp, state.as_str())),
            expected,
            "{text}"
        );
    }
    // `Number(field)`, recorded with Node 24.22.3 (`exp-scripts/tmp/c6/stat8.mjs`).
    let numbers: [(&str, Option<i64>); 16] = [
        ("1e2", Some(100)),
        ("0x10", Some(16)),
        ("0o17", Some(15)),
        ("0b101", Some(5)),
        ("+7", Some(7)),
        ("-0", Some(0)),
        ("12.0", Some(12)),
        ("1.5", None),
        ("Infinity", None),
        ("0x", None),
        (".5e1", Some(5)),
        ("5.", Some(5)),
        ("1e", None),
        ("-0x10", None),
        ("9007199254740991", Some(9007199254740991)),
        ("1E+2", Some(100)),
    ];
    for (pgrp, expected) in numbers {
        let text = format!("20 (x) S 1 {pgrp} 9 0 -1{tail}");
        assert_eq!(
            daemon::parse_proc_stat(&text).map(|(pgrp, _)| pgrp),
            expected,
            "{pgrp}"
        );
    }
    // JavaScript's whitespace separates fields (`exp-scripts/tmp/c6/stat9.mjs`): U+FEFF does, U+0085 does not.
    let spaces: [(&str, Option<i64>); 9] = [
        ("21 (x) S\u{FEFF}1 9 9 0 -1", Some(9)),
        ("22 (x) S\u{0085}1 9 9 0 -1", None),
        ("23 (x) S\u{00A0}1 9 9 0 -1", Some(9)),
        ("24 (x) S\u{3000}1 9 9 0 -1", Some(9)),
        ("25 (x)\u{FEFF}S 1 9 9 0 -1", Some(9)),
        ("\u{FEFF}26 (x) S 1 9 9 0 -1", Some(9)),
        // One UTF-16 unit is skipped after `)` (`stat10.mjs`): an astral character leaves its low surrogate.
        ("27 (x)\u{1F600}S 1 9 9 0 -1", None),
        ("29 (x)\u{1F600} 1 9 9 0 -1 0", Some(9)),
        ("30 (x)\u{00E9}S 1 9 9 0 -1", Some(9)),
    ];
    for (row, expected) in spaces {
        let text = format!("{row}{tail}");
        assert_eq!(
            daemon::parse_proc_stat(&text).map(|(pgrp, _)| pgrp),
            expected,
            "{row:?}"
        );
    }
    if !std::path::Path::new("/proc").exists() {
        assert_eq!(
            daemon::linux_group_live_member(1, None),
            daemon::GroupMember::Unknown
        );
    }
}

// The waiter awaits the exit outside the owner's lock, so a termination of a daemon that only ends when terminated
// gets its signal through: `terminate` returns at once (bounded from this thread) and the wait ends with the kill.
// POSIX: a daemon that ignores SIGTERM, ended by the SIGKILL after the grace (it would end by itself after about
// 10 s). Windows: `taskkill /F` of a child that would run for about 30 s.
#[test]
fn terminating_a_daemon_that_only_ends_when_terminated_completes() {
    use daemon::{DaemonSpawn, DaemonSpawner, LocalDaemonSpawner};
    use std::time::Duration;
    #[cfg(unix)]
    let argv: Vec<String> = vec![
        "sh".into(),
        "-c".into(),
        "trap '' TERM; echo ready; i=0; while [ $i -lt 200 ]; do sleep 0.05; i=$((i+1)); done"
            .into(),
    ];
    #[cfg(windows)]
    let argv: Vec<String> = vec![
        "cmd".into(),
        "/c".into(),
        "echo ready& ping -n 30 127.0.0.1 >nul".into(),
    ];
    let spec = DaemonSpawn {
        argv: &argv,
        cwd: None,
        env: &[],
        grace_ms: 200,
        max_stderr_bytes: 64,
    };
    let connection = LocalDaemonSpawner.spawn(&spec).unwrap();
    // Ready once the trap is installed.
    let mut reader = connection.reader;
    let mut line = Vec::new();
    let mut buffer = [0u8; 32];
    while !line.contains(&b'\n') {
        let n = reader.receive(&mut buffer).unwrap();
        assert!(n > 0, "the daemon announced readiness");
        line.extend_from_slice(&buffer[..n]);
    }
    assert!(String::from_utf8_lossy(&line).starts_with("ready"));
    let (terminated, returned) = std::sync::mpsc::channel();
    let control = std::sync::Arc::clone(&connection.control);
    std::thread::spawn(move || {
        control.terminate();
        let _ = terminated.send(());
    });
    returned
        .recv_timeout(Duration::from_secs(2))
        .expect("terminate returned");
    let (done, waited) = std::sync::mpsc::channel();
    let control = std::sync::Arc::clone(&connection.control);
    std::thread::spawn(move || {
        let _ = done.send(control.wait());
    });
    let outcome = waited
        .recv_timeout(Duration::from_secs(5))
        .expect("the wait completed")
        .unwrap();
    #[cfg(unix)]
    assert_eq!(outcome, (None, Some("SIGKILL".to_string())));
    #[cfg(windows)]
    assert_ne!(
        outcome.0,
        Some(0),
        "the child was terminated, not left to finish"
    );
}
