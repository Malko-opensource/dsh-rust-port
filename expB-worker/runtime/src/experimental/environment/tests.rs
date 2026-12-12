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

#[test]
fn validates_frames_and_cuts_error_texts() {
    assert!(validate_frame(
        &json!({ "type": "request", "id": 1, "method": "run", "params": null })
    )
    .is_ok());
    assert!(validate_frame(
        &json!({ "type": "request", "id": 0, "method": "run", "params": null })
    )
    .is_err());
    assert!(validate_frame(
        &json!({ "type": "error", "id": 2, "error": { "name": "E", "message": "m", "code": "X" } })
    )
    .is_ok());
    assert!(validate_frame(&json!({ "type": "cancel", "id": 2, "extra": 1 })).is_err());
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
        "exec output exceeds 1024 bytes"
    );
    assert_eq!(exec(&[], &options).unwrap_err(), "exec requires a command");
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
    assert_eq!(result.unwrap_err(), "This operation was aborted");
    assert!(
        started.elapsed() < std::time::Duration::from_secs(10),
        "{:?}",
        started.elapsed()
    );
}

// protocol.ts `frameSchema`: `part` data must be bytes.
#[test]
fn part_frames_carry_bytes_only() {
    let part =
        |data: Value| json!({ "type": "part", "id": 1, "reply": false, "size": 2, "data": data });
    assert!(validate_frame(&part(json!([0, 255]))).is_ok());
    for data in [
        json!(["a"]),
        json!([256]),
        json!([-1]),
        json!([1.5]),
        json!("ab"),
    ] {
        assert!(validate_frame(&part(data)).is_err());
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
    assert_eq!(result.unwrap_err(), "This operation was aborted");
    assert_eq!(
        exec(&["true"], &options).unwrap_err(),
        "This operation was aborted"
    );
    let fresh = ExecOptions {
        max_bytes: 1024,
        cancel: Some(ExecCancel::new()),
        ..ExecOptions::default()
    };
    assert_eq!(exec(&["true"], &fresh).unwrap().exit_code, Some(0));
}
