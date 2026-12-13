use super::*;

#[test]
fn only_the_exact_packaged_document_is_welcome() {
    assert!(document(
        &Url::parse("http://tauri.localhost/welcome.html").unwrap(),
        Some("http")
    ));
    assert!(document(
        &Url::parse("tauri://localhost/welcome.html").unwrap(),
        None
    ));
    for url in [
        "tauri://localhost/welcome.html",
        "http://tauri.localhost/index.html",
        "http://tauri.localhost/welcome.html?x",
        "https://tauri.localhost/welcome.html",
        "http://tauri.localhost/welcome.html#frame",
        "http://example.test/welcome.html",
        "http://user@tauri.localhost/welcome.html",
        "http://tauri.localhost:123/welcome.html",
    ] {
        assert!(!document(&Url::parse(url).unwrap(), Some("http")));
    }
}

#[test]
fn one_programmatic_navigation_after_native_handlers_are_attached() {
    let url = Url::parse("http://tauri.localhost/welcome.html").unwrap();
    let mut gate = Navigation::default();
    assert!(!gate.allow(&url));
    assert_eq!(gate.waiting.as_ref(), Some(&url));
    gate.armed = true;
    assert!(gate.allow(&url));
    assert!(!gate.allow(&url));
}
#[test]
fn accepts_only_the_public_analytics_fields_defined_by_the_original() {
    for (event, attrs) in [
        ("auth_page_click", json!({"button_name":"sign_in"})),
        ("auth_page_click", json!({"button_name":"api-key"})),
        ("auth_page_view", json!({})),
        ("api_key_save_click", json!({})),
    ] {
        assert!(matches!(
            analytics(&[json!(event), attrs]),
            Ok(Action::Analytics { .. })
        ));
    }
    assert_eq!(
        analytics(&[json!("auth_page_view"), json!(null)])
            .err()
            .as_deref(),
        Some(source::ATTRIBUTES)
    );
    assert_eq!(
        analytics(&[json!("auth_page_view"), json!([])])
            .err()
            .as_deref(),
        Some(source::ATTRIBUTES)
    );
    assert_eq!(
        analytics(&[
            json!("auth_page_click"),
            json!({"button_name":"api-key","extra":1})
        ])
        .err()
        .as_deref(),
        Some(source::EVENT)
    );
}

fn candidate(label: &str) -> (Owner, oneshot::Receiver<Result<(), String>>) {
    let (send, receive) = oneshot::channel();
    (
        Owner {
            label: label.into(),
            proof: Uuid::new_v4(),
            operations: Arc::new(|_| Box::pin(async { Ok(Value::Null) })),
            pending: Some(send),
            hidden: false,
        },
        receive,
    )
}
#[test]
fn skip_close_or_replacement_settles_the_open_waiter_before_navigation_completion() {
    for replacing in [false, true] {
        let (a, mut waiter) = candidate("welcome-a");
        let state = Welcome(Mutex::new(Some(a)));
        assert_eq!(state.waiting("welcome-a"), Some(true));
        // This is the reentrant interval between querying readiness and win.show returning.
        let mut old = if replacing {
            state
                .0
                .lock()
                .unwrap()
                .replace(candidate("welcome-b").0)
                .unwrap()
        } else {
            state.take("welcome-a").unwrap()
        };
        old.settle(Ok(()));
        assert_eq!(waiter.try_recv(), Ok(Ok(())));
        assert!(state.finish("welcome-a").is_none());
        assert!(state.take("welcome-a").is_none());
        if replacing {
            assert_eq!(state.waiting("welcome-b"), Some(true));
        }
    }
}
#[test]
fn hide_for_quit_can_finish_hidden_and_revoke_an_immediate_failed_open() {
    let (mut owner, mut ready) = candidate("welcome-1");
    owner.hidden = true;
    let state = Welcome(Mutex::new(Some(owner)));
    assert_eq!(state.waiting("welcome-1"), Some(false));
    assert!(state.finish("welcome-1").is_none());
    assert_eq!(ready.try_recv(), Ok(Ok(())));
    let (owner, mut failed) = candidate("welcome-2");
    state.0.lock().unwrap().replace(owner);
    state
        .take("welcome-2")
        .unwrap()
        .settle(Err("navigation failed".into()));
    assert_eq!(failed.try_recv(), Ok(Err("navigation failed".into())));
}

#[test]
fn an_expired_host_claim_cannot_replace_a_newer_visible_owner() {
    let (current, mut current_waiter) = candidate("welcome-new");
    let state = Welcome(Mutex::new(Some(current)));
    let _ = state.finish("welcome-new"); // New Host presented before an old task reaches native claim.
    assert_eq!(current_waiter.try_recv(), Ok(Ok(())));
    assert!(state.claim(candidate("welcome-stale").0, || false).is_err());
    assert!(state.take("welcome-stale").is_none());
    assert!(state.take("welcome-new").is_some());
}
#[test]
fn credential_channel_admits_only_nonempty_printable_ascii_without_spaces() {
    for valid in ["!", "~", "sk-test", "$special!"] {
        assert_eq!(guard::ipc_dsh_welcome_save_api_key_guard_1(Some(&json!(valid))), Ok(valid));
    }
    for invalid in [
        json!(""),
        json!(" "),
        json!("abc\t"),
        json!("é"),
        json!("\u{7f}"),
        json!(42),
        json!(null),
    ] {
        assert_eq!(guard::ipc_dsh_welcome_save_api_key_guard_1(Some(&invalid)), Err(json!({"ok":false})));
    }
}
