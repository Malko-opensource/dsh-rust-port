use ported_runtime::{workspace_protocol as api, workspaces::WorkspaceFile};
use serde_json::{json, Value};
use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Barrier},
    thread,
};
use uuid::Uuid;

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("workspace-port-{}", Uuid::new_v4()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn payload(&self, folder: &str) -> String {
        let path = self.0.join(folder);
        fs::create_dir(&path).unwrap();
        json!({"path":path}).to_string()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn decode(result: Result<String, ported_runtime::remote_failure::RemoteFailure>) -> Value {
    serde_json::from_str(&result.unwrap()).unwrap()
}

#[test]
fn reload_duplicate_rename_order_and_remove_keep_the_directory() {
    let temp = Fixture::new();
    let db = WorkspaceFile::Sqlite(temp.0.join("data").join("registry.sqlite3"));
    let (path, other) = (temp.payload("한글😀"), temp.payload("other"));
    let (first, second) = (
        decode(api::create(&db, &path)),
        decode(api::create(&db, &other)),
    );
    let (id, next) = (
        first["workspace"]["workspaceId"].as_str().unwrap(),
        &second["workspace"]["workspaceId"],
    );
    assert_eq!(decode(api::create(&db, &path))["created"], false);
    assert_eq!(decode(api::list(&db))[0]["workspaceId"], *next);
    assert_eq!(
        decode(api::order(
            &db,
            &json!({"workspaceId":id,"beforeWorkspaceId":next}).to_string()
        ))["workspaceIds"],
        json!([id, next])
    );
    assert!(api::order(
        &db,
        &json!({"workspaceId":id,"beforeWorkspaceId":null}).to_string()
    )
    .is_err());
    assert!(api::rename(&db, &json!({"workspaceId":id,"title":"other"}).to_string()).is_err());
    let input = format!(r#"{{"workspaceId":"{id}","title":"\uFEFF\uD800 "}}"#);
    let result = api::rename(&db, &input).unwrap();
    assert!(result.contains(r#""title":"\ud800""#));
    assert_eq!(
        decode(api::remove(&db, &json!({"workspaceId":id}).to_string())),
        json!({"deleted":true})
    );
    assert!(temp.0.join("한글😀").is_dir());
    assert_eq!(decode(api::list(&db)).as_array().unwrap().len(), 1);
}

#[test]
fn two_simultaneous_clients_share_the_registration() {
    let temp = Fixture::new();
    let db = WorkspaceFile::Sqlite(temp.0.join("registry.sqlite3"));
    let payload = temp.payload("project");
    let start = Arc::new(Barrier::new(2));
    let mut results = Vec::new();
    for _ in 0..2 {
        let (db, payload, start) = (db.clone(), payload.clone(), start.clone());
        results.push(thread::spawn(move || {
            start.wait();
            decode(api::create(&db, &payload))
        }));
    }
    let rows: Vec<_> = results.into_iter().map(|r| r.join().unwrap()).collect();
    assert_eq!(
        rows[0]["workspace"]["workspaceId"],
        rows[1]["workspace"]["workspaceId"]
    );
    assert_ne!(rows[0]["created"], rows[1]["created"]);
}

#[test]
fn preserves_remote_failure_codes_details_and_utf16_input() {
    let fixture = Fixture::new();
    let db = WorkspaceFile::Json(fixture.0.join("workspace.json"));
    let failure = api::rename(&db, r#"{"workspaceId":"missing","title":" "}"#)
        .unwrap_err()
        .into_ipc();
    assert_eq!(
        serde_json::from_str::<Value>(&failure).unwrap(),
        json!({
            "code":"gateway/bad-request","message":"Workspace rename requires a non-blank title","details":{}
        })
    );
    let failure = api::remove(&db, r#"{"workspaceId":"\ud800"}"#)
        .unwrap_err()
        .into_ipc();
    let packet: ported_runtime::remote_failure::RemotePacket =
        serde_json::from_str(&failure).unwrap();
    assert_eq!(
        packet.code.0,
        "workspace/not-found".encode_utf16().collect::<Vec<_>>()
    );
    assert!(packet.message.0.contains(&0xd800));
    assert!(packet.details.get().contains(r#"\ud800"#));
    assert!(packet.known_details().unwrap().is_some());
    let failure = api::order(
        &db,
        r#"{"workspaceId":"first","beforeWorkspaceId":"\ud800"}"#,
    )
    .unwrap_err()
    .into_ipc();
    assert_eq!(
        serde_json::from_str::<Value>(&failure).unwrap()["details"],
        json!({"workspaceId":"first"})
    );
    let id1 = decode(api::create(&db, &fixture.payload("A")))["workspace"]["workspaceId"].clone();
    let id2 = decode(api::create(&db, &fixture.payload("B")))["workspace"]["workspaceId"].clone();
    let requested = |id: &Value| json!({"workspaceId":id,"title":"  Same  "}).to_string();
    api::rename(&db, &requested(&id1)).unwrap();
    let failure = api::rename(&db, &requested(&id2)).unwrap_err().into_ipc();
    assert_eq!(
        serde_json::from_str::<Value>(&failure).unwrap(),
        json!({
            "code":"workspace/name-conflict","message":"Workspace name 'Same' is already in use","details":{"name":"Same"}
        })
    );
}

#[test]
fn workspace_follow_orders_commits_and_cancels_obsolete_subscriptions() {
    use ported_runtime::workspaces::WorkspaceFeed;
    use std::sync::Mutex;
    let temp = Fixture::new();
    let payload = temp.payload("watched");
    for file in [
        WorkspaceFile::Json(temp.0.join("feed.json")),
        WorkspaceFile::Sqlite(temp.0.join("feed.sqlite")),
    ] {
        let observed = WorkspaceFeed::observe(file);
        let WorkspaceFile::Observed(feed) = &observed else {
            panic!("missing feed")
        };
        let log = Arc::new(Mutex::new(Vec::<Value>::new()));
        let incoming = log.clone();
        let stream = Uuid::new_v4();
        let initial = feed
            .follow(stream, feed.generation(), move |frame| {
                incoming
                    .lock()
                    .unwrap()
                    .push(serde_json::from_str(frame).unwrap());
                true
            })
            .unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&initial).unwrap(),
            json!({"type":"baseline",
            "value":{"items":[],"pinnedSessionIds":[],"archivedSessionIds":[]}})
        );
        let created = decode(api::create(&observed, &payload));
        let id = &created["workspace"]["workspaceId"];
        decode(api::create(&observed, &payload));
        assert!(api::rename(
            &observed,
            &json!({"workspaceId":id,"title":" "}).to_string()
        )
        .is_err());
        let rename = decode(api::rename(
            &observed,
            &json!({"workspaceId":id,"title":"Renamed"}).to_string(),
        ));
        decode(api::remove(
            &observed,
            &json!({"workspaceId":id}).to_string(),
        ));
        assert_eq!(
            *log.lock().unwrap(),
            vec![
                json!({"type":"upsert","workspace":created["workspace"]}),
                json!({"type":"order","workspaceIds":[id]}),
                json!({"type":"upsert","workspace":rename["workspace"]}),
                json!({"type":"order","workspaceIds":[]}),
                json!({"type":"remove","workspaceId":id})
            ]
        );
        feed.cancel(stream).unwrap();
        decode(api::create(&observed, &payload));
        assert_eq!(log.lock().unwrap().len(), 5);
        let stale = feed.generation();
        feed.reset();
        assert!(feed.follow(stream, stale, |_| true).is_err());
    }
}

#[test]
fn a_concurrent_create_is_seen_in_the_baseline_or_in_the_following_upsert() {
    use ported_runtime::workspaces::WorkspaceFeed;
    let temp = Fixture::new();
    let payload = temp.payload("racing");
    let db = WorkspaceFeed::observe(WorkspaceFile::Sqlite(temp.0.join("race.sqlite")));
    let WorkspaceFile::Observed(feed) = &db else {
        panic!("missing feed")
    };
    let barrier = Arc::new(Barrier::new(2));
    let start = barrier.clone();
    let writer = db.clone();
    let join = thread::spawn(move || {
        start.wait();
        decode(api::create(&writer, &payload))
    });
    let (tx, rx) = std::sync::mpsc::channel();
    barrier.wait();
    let first = feed
        .follow(Uuid::new_v4(), feed.generation(), move |frame| {
            tx.send(frame.to_owned()).is_ok()
        })
        .unwrap();
    let created = join.join().unwrap();
    let baseline: Value = serde_json::from_str(&first).unwrap();
    let in_baseline = baseline["value"]["items"]
        .as_array()
        .unwrap()
        .contains(&created["workspace"]);
    let pushed = rx
        .try_iter()
        .map(|text| serde_json::from_str::<Value>(&text).unwrap())
        .filter(|frame| frame["type"] == "upsert" && frame["workspace"] == created["workspace"])
        .count();
    assert_eq!(usize::from(in_baseline) + pushed, 1);
}

#[test]
fn registry_set_replies_preserve_order_and_do_not_require_a_session_for_removals() {
    use ported_runtime::wire::WireText;
    let temp = Fixture::new();
    let id = WireText::from("s");
    for file in [
        WorkspaceFile::Json(temp.0.join("sets.json")),
        WorkspaceFile::Sqlite(temp.0.join("sets.sqlite")),
    ] {
        let failure = api::set_session_pin(&file, id.clone(), true, |_| Ok(false)).unwrap_err();
        let error: Value = serde_json::from_str(&failure.into_ipc()).unwrap();
        assert_eq!(error["code"], "session/not-found");
        assert_eq!(error["details"]["sessionId"], "s");
        let storage = api::set_session_pin(&file, id.clone(), true, |_| Err("read failed".into()))
            .unwrap_err();
        assert!(storage.into_ipc().contains("gateway/internal"));

        let pins = |reply| decode(reply)["pinnedSessionIds"].clone();
        assert_eq!(
            pins(api::set_session_pin(&file, id.clone(), true, |_| Ok(true))),
            json!(["s"])
        );
        assert_eq!(
            pins(api::set_session_pin(
                &file,
                WireText::from("b"),
                true,
                |_| Ok(true)
            )),
            json!(["b", "s"])
        );
        assert_eq!(
            pins(api::set_session_pin(
                &file,
                id.clone(),
                true,
                |_| unreachable!()
            )),
            json!(["b", "s"])
        );
        assert_eq!(
            pins(api::set_session_pin(
                &file,
                id.clone(),
                false,
                |_| unreachable!()
            )),
            json!(["b"])
        );
        assert_eq!(
            pins(api::set_session_pin(
                &file,
                id.clone(),
                false,
                |_| unreachable!()
            )),
            json!(["b"])
        );
    }

    let json_file = temp.0.join("archived.json");
    fs::write(&json_file, r#"{"unit":{"name":"workspace","version":2},"global":{"initialized":true,"workspaceIds":[],"archivedSessionIds":["s","other"],"pinnedSessionIds":[]},"tables":{"workspaces":{}}}"#).unwrap();
    let file = WorkspaceFile::Json(json_file);
    let error = api::set_session_pin(&file, id, true, |_| unreachable!()).unwrap_err();
    assert!(error.into_ipc().contains("gateway/bad-request"));
    for _ in 0..2 {
        assert_eq!(
            decode(api::unarchive_session(&file, r#"{"sessionId":"s"}"#)),
            json!({"archivedSessionIds":["other"]})
        );
    }
}

#[test]
fn concurrent_first_workspace_requests_resolve_only_once_and_reopen_the_same_row() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let root = Fixture::new();
    for file in [
        WorkspaceFile::Json(root.0.join("first.json")),
        WorkspaceFile::Sqlite(root.0.join("first.sqlite")),
    ] {
        let calls = AtomicUsize::new(0);
        let ready = Barrier::new(2);
        let open = || {
            ready.wait();
            api::initialize_default(
                &file,
                Ok(true),
                || Ok(false),
                || {
                    let i = calls.fetch_add(1, Ordering::SeqCst);
                    Ok(root.0.join(i.to_string()).join("Default workspace"))
                },
            )
            .unwrap()
            .unwrap()
        };
        let (first, second) = thread::scope(|scope| {
            let a = scope.spawn(&open);
            let b = scope.spawn(&open);
            (a.join().unwrap(), b.join().unwrap())
        });
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(first, second);
        assert_eq!(
            api::initialize_default(&file, Ok(true), || unreachable!(), || unreachable!()).unwrap(),
            Some(first)
        );
        let row: Value = serde_json::from_str(&second).unwrap();
        api::remove(
            &file,
            &json!({"workspaceId":row["workspace"]["workspaceId"]}).to_string(),
        )
        .unwrap();
        assert_eq!(
            api::initialize_default(&file, Ok(true), || unreachable!(), || unreachable!()).unwrap(),
            None
        );
    }
}

#[test]
fn archived_sessions_block_first_use_even_without_any_workspace_or_persisted_session() {
    let root = Fixture::new();
    let file = root.0.join("archived-workspace.json");
    fs::write(&file, r#"{"unit":{"name":"workspace","version":2},"global":{"initialized":true,"workspaceIds":[],"archivedSessionIds":["old"]},"tables":{"workspaces":{}}}"#).unwrap();
    assert_eq!(
        api::initialize_default(
            &WorkspaceFile::Json(file),
            Ok(true),
            || unreachable!(),
            || unreachable!()
        )
        .unwrap(),
        None
    );
}
