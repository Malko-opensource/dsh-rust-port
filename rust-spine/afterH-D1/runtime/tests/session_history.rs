use ported_runtime::{
    session_files::{filename, project_key, segment, Encoding, SessionStore, CURRENT},
    wire::WireText,
    workspace_protocol,
    workspaces::{self, WorkspaceFile},
};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};
use tempfile::TempDir;

struct Fixture {
    temp: TempDir,
    cwd: PathBuf,
    store: SessionStore,
}
impl Fixture {
    fn new(encoding: Encoding) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let cwd = temp.path().join("work");
        fs::create_dir(&cwd).unwrap();
        let cwd = dunce::canonicalize(cwd).unwrap();
        let store = SessionStore {
            root: temp.path().join("sessions"),
            encoding,
            cache: Some(
                ported_runtime::projection_cache::ProjectionCache::configured(
                    ported_runtime::projection_cache::DomainStorage::Json(
                        temp.path().join("storages"),
                    ),
                    |_| true,
                ),
            ),
        };
        Self { temp, cwd, store }
    }
    fn header(&self, version: u64, id: &str, created: u64) -> Value {
        let mut header = json!({"type":"session","version":version,"id":id,"createdAt":created,"cwd":self.cwd,"delegationDepth":0});
        if version >= 2 {
            header["isSeeded"] = json!(false);
        }
        header
    }
    fn path(&self, version: u64, id: &str) -> PathBuf {
        let cwd = workspaces::path_units(&self.cwd).unwrap();
        let dir = self
            .store
            .root
            .join(project_key(&cwd).unwrap())
            .join(segment(&id.encode_utf16().collect::<Vec<_>>()).unwrap());
        fs::create_dir_all(&dir).unwrap();
        dir.join(filename(version, self.store.encoding).unwrap())
    }
    fn write(&self, version: u64, id: &str, at: u64) -> PathBuf {
        let file = self.path(version, id);
        let line = format!("{}\n", self.header(version, id, at)).into_bytes();
        let bytes = match self.store.encoding {
            Encoding::Plain => line,
            Encoding::Zstd => zstd::stream::encode_all(&line[..], 1).unwrap(),
        };
        fs::write(&file, bytes).unwrap();
        file
    }
    fn cache(&self, id: &str, created: u64, version: u64) {
        let dir = self.temp.path().join("storages/session_projcache/sessions");
        fs::create_dir_all(&dir).unwrap();
        let contents = json!({"version":7,"record":{"identity":{"cwd":self.cwd,"createdAt":created,"formatVersion":version},
            "rows":{"title":{"ver":1,"seq":8,"val":"Title"},"sessionListMetadata":{"ver":1,"seq":5,"val":{"lastPromptAt":200,"blank":true}}}}});
        fs::write(dir.join(format!("{id}.json")), contents.to_string()).unwrap();
    }
}
#[test]
fn latest_generation_controls_listing_even_if_truncated() {
    let f = Fixture::new(Encoding::Plain);
    f.write(0, "old", 2);
    let current = f.write(4, "old", 3);
    assert_eq!(f.store.headers().unwrap()[0].version, 4);
    fs::write(&current, f.header(4, "old", 3).to_string()).unwrap();
    assert!(f.store.headers().unwrap().is_empty());
    fs::remove_file(&current).unwrap();
    assert_eq!(f.store.headers().unwrap()[0].version, 0);
    fs::write(current, format!("{}\n", f.header(0, "old", 2))).unwrap();
    assert!(f.store.headers().is_err());
}

#[test]
fn zstd_requires_one_complete_header_frame_and_ignores_later_event_frames() {
    let f = Fixture::new(Encoding::Zstd);
    let path = f.write(4, "abc", 42);
    let header = fs::read(&path).unwrap();
    let mut bytes = header.clone();
    bytes.extend_from_slice(b"invalid body");
    fs::write(&path, bytes).unwrap();
    assert_eq!(f.store.headers().unwrap().len(), 1);
    fs::write(&path, &header[..header.len() - 1]).unwrap();
    assert!(f.store.headers().unwrap().is_empty());
    let combined = format!("{}\n{{}}\n", f.header(4, "abc", 42));
    fs::write(
        &path,
        zstd::stream::encode_all(combined.as_bytes(), 1).unwrap(),
    )
    .unwrap();
    assert!(f.store.headers().unwrap().is_empty());
    fs::write(path.with_file_name("session.v4.jsonl"), b"{}\n").unwrap();
    assert!(f.store.headers().is_err());
}

#[test]
fn cache_tracks_version_lifecycle_and_served_watermark() {
    let f = Fixture::new(Encoding::Plain);
    f.write(4, "s", 21);
    let summary =
        || serde_json::to_value(f.store.summarize(f.store.headers().unwrap())).unwrap()[0].clone();
    f.cache("s", 21, CURRENT);
    let row = summary();
    assert_eq!(row["updatedAt"], 200.0);
    assert_eq!(row["blank"], true);
    assert_eq!(row["projections"]["asOfSeq"], 5);
    f.cache("s", 21, 2);
    let row = summary();
    assert_eq!(row["projections"]["asOfSeq"], 8);
    assert!(row["projections"]["values"]
        .get("sessionListMetadata")
        .is_none());
    f.cache("s", 22, CURRENT);
    assert!(summary().get("projections").is_none());
}

#[test]
fn bootstrap_pin_remove_and_reopen_preserve_source_accounting() {
    let f = Fixture::new(Encoding::Plain);
    f.write(0, "before", 8);
    f.write(4, "after", 12);
    let data = f.temp.path().join("storages/workspace.json");
    let file = WorkspaceFile::Json(data.clone());
    workspaces::initialize_from_history(&file, &f.store.headers().unwrap()).unwrap();
    let view = &workspaces::list(&file).unwrap()[0];
    let workspace = view.workspace_id.clone();
    let id = WireText("after".encode_utf16().collect());
    let exists = |candidate: &WireText| Ok(f.store.headers()?.iter().any(|h| h.id == *candidate));
    workspace_protocol::set_session_pin(&file, id.clone(), true, exists).unwrap();
    workspace_protocol::set_session_pin(&file, id.clone(), true, exists).unwrap();
    let snapshot =
        serde_json::to_value(workspaces::list_sessions(&file, &workspace, &f.store).unwrap())
            .unwrap();
    assert_eq!(snapshot["pinnedSessionIds"], json!(["after"]));
    assert_eq!(snapshot["items"][0]["sessionId"], "after");
    fs::remove_file(f.path(4, "after")).unwrap();
    workspace_protocol::set_session_pin(&file, id, false, exists).unwrap();
    workspaces::unregister(&file, &workspace).unwrap();
    workspaces::initialize_from_history(&file, &f.store.headers().unwrap()).unwrap();
    assert!(workspaces::list(&file).unwrap().is_empty());
    let disk: Value = serde_json::from_slice(&fs::read(data).unwrap()).unwrap();
    assert_eq!(disk["unit"], json!({"name":"workspace","version":2}));
    assert_eq!(disk["global"]["pinnedSessionIds"], json!([]));
}

#[test]
fn configured_backend_controls_file_contents_regardless_of_extension() {
    let f = Fixture::new(Encoding::Plain);
    let db = f.temp.path().join("legacy.json");
    let old = WorkspaceFile::Sqlite(db.clone());
    let view = workspaces::create(&old, &workspaces::path_units(&f.cwd).unwrap())
        .unwrap()
        .workspace;
    assert!(fs::read(&db).unwrap().starts_with(b"SQLite format 3"));
    let dest = WorkspaceFile::Json(f.temp.path().join("workspace.json"));
    workspaces::migrate_port_workspace(&db, &dest).unwrap();
    workspaces::unregister(&dest, &view.workspace_id).unwrap();
    workspaces::migrate_port_workspace(&db, &dest).unwrap();
    assert!(workspaces::list(&dest).unwrap().is_empty());
    assert_eq!(workspaces::list(&old).unwrap().len(), 1);
}

#[test]
fn home_resolution_obeys_explicit_environment_and_default() {
    use ported_runtime::home_paths::resolve_home;
    let d = tempfile::tempdir().unwrap();
    let home = d.path();
    assert_eq!(
        resolve_home(home, None, Some(Path::new(" \u{feff} "))).unwrap(),
        home.join(".dsh")
    );
    assert_eq!(
        resolve_home(home, None, Some(Path::new("~/one/../two"))).unwrap(),
        home.join("two")
    );
    assert_eq!(
        resolve_home(home, Some(Path::new("~\\three")), Some(Path::new("~/two"))).unwrap(),
        home.join("three")
    );
}

fn append_bytes(file: &Path, contents: &[u8]) {
    use std::io::Write;
    fs::OpenOptions::new()
        .append(true)
        .open(file)
        .unwrap()
        .write_all(contents)
        .unwrap();
}
fn evt(seq: u64, kind: &str) -> String {
    format!(
        "{}\n",
        json!({"type":kind,"seq":seq,"time":seq,"data":{},"ignorable":true})
    )
}
#[test]
fn passive_snapshot_keeps_its_cut_and_never_repairs_the_file_on_read() {
    use ported_runtime::session_history::Window;
    let f = Fixture::new(Encoding::Plain);
    let path = f.write(4, "sample", 11);
    let header = f.store.headers().unwrap().pop().unwrap();
    append_bytes(&path, evt(0, "extension/new").as_bytes());
    let first = f.store.read_history(&header).unwrap();
    append_bytes(&path, evt(1, "extension/new").as_bytes());
    append_bytes(&path, b"{torn");
    let untouched = fs::read(&path).unwrap();
    let second = f.store.read_history(&header).unwrap();
    assert_eq!(first.page(&Window::default()).unwrap().cursor, 0);
    assert_eq!(second.page(&Window::default()).unwrap().cursor, 1);
    assert_eq!(fs::read(path).unwrap(), untouched);
}
#[test]
fn complete_turn_exposes_an_invalid_committed_prefix_and_retired_header_refuses_even_after_a_gap() {
    let f = Fixture::new(Encoding::Plain);
    let path = f.write(4, "sample", 11);
    let header = f.store.headers().unwrap().pop().unwrap();
    append_bytes(&path, b"bad json\n");
    assert!(f.store.read_history(&header).is_ok());
    append_bytes(&path, evt(1, "turn/end").as_bytes());
    assert!(f.store.read_history(&header).is_err());
    let path = f.write(4, "sample", 11);
    append_bytes(
        &path,
        b"bad json\n{\"type\":\"request/header\",\"data\":{\"header\":{\"system\":[]}}}\n",
    );
    assert!(f.store.read_history(&header).is_err());
}
#[test]
fn zstd_frame_boundaries_keep_committed_prefix_and_reject_invalid_magic() {
    use ported_runtime::{session_history::Window, zstd_frames::scan};
    let f = Fixture::new(Encoding::Zstd);
    let path = f.write(4, "sample", 11);
    let header = f.store.headers().unwrap().pop().unwrap();
    let before = fs::metadata(&path).unwrap().len() as usize;
    let body = zstd::stream::encode_all(evt(0, "extension/new").as_bytes(), 1).unwrap();
    append_bytes(&path, &body);
    let len = before + body.len();
    append_bytes(&path, &[0x28, 0xb5, 0x2f]);
    let wire = fs::read(&path).unwrap();
    let scanned = scan(&wire, usize::MAX).unwrap();
    assert_eq!(scanned.frames, vec![0..before, before..len]);
    assert_eq!(scanned.torn_start, Some(len));
    assert_eq!(
        f.store
            .read_history(&header)
            .unwrap()
            .page(&Window::default())
            .unwrap()
            .cursor,
        0
    );
    assert_eq!(scan(&wire, 1).unwrap().frames, vec![0..before]);
    append_bytes(&path, &[0]);
    assert!(f.store.read_history(&header).is_err());
}
#[test]
fn compressed_records_can_cross_complete_frame_boundaries() {
    use ported_runtime::session_history::Window;
    let f = Fixture::new(Encoding::Zstd);
    let path = f.write(4, "s", 11);
    let header = f.store.headers().unwrap().pop().unwrap();
    let event = evt(0, "extension/new");
    append_bytes(
        &path,
        &zstd::stream::encode_all(&event.as_bytes()[..8], 1).unwrap(),
    );
    assert!(f.store.read_history(&header).is_err());
    append_bytes(
        &path,
        &zstd::stream::encode_all(&event.as_bytes()[8..], 1).unwrap(),
    );
    assert_eq!(
        f.store
            .read_history(&header)
            .unwrap()
            .page(&Window::default())
            .unwrap()
            .cursor,
        0
    );
}

#[test]
fn session_order_endpoint_uses_the_durable_account_and_prunes_only_on_mutation() {
    use ported_runtime::workspace_protocol::order_session;
    for sqlite in [false, true] {
        let f = Fixture::new(Encoding::Plain);
        for (id, created) in [("first", 12), ("second", 10), ("stale", 5)] {
            f.write(CURRENT, id, created);
        }
        let path = f.temp.path().join("workspace");
        let file = if sqlite {
            WorkspaceFile::Sqlite(path)
        } else {
            WorkspaceFile::Json(path)
        };
        workspaces::initialize_from_history(&file, &f.store.headers().unwrap()).unwrap();
        let initial = workspaces::list(&file).unwrap().remove(0);
        let id = initial.workspace_id;
        let call = |moved: &str, anchor: Option<&str>| {
            let mut req = json!({"workspaceId":id,"sessionId":moved});
            if let Some(before) = anchor {
                req["beforeSessionId"] = json!(before);
            }
            order_session(&file, &f.store, &req.to_string())
                .map(|s| serde_json::from_str::<Value>(&s).unwrap()["workspace"].clone())
        };
        assert_eq!(
            call("second", Some("second")).unwrap()["updatedAt"],
            initial.updated_at
        );
        let reordered = call("second", Some("first")).unwrap();
        assert_eq!(reordered["sessionIds"], json!(["second", "first", "stale"]));
        assert_eq!(
            call("first", Some("stale")).unwrap()["updatedAt"],
            reordered["updatedAt"]
        );
        assert_eq!(
            call("first", None).unwrap()["sessionIds"],
            json!(["second", "stale", "first"])
        );
        let error: Value =
            serde_json::from_str(&call("unknown", Some("missing")).unwrap_err().into_ipc())
                .unwrap();
        assert_eq!(error["code"], "workspace/move-invalid");
        assert!(error["message"]
            .as_str()
            .unwrap()
            .ends_with("the session is not accounted"));
        assert_eq!(
            error["details"],
            json!({"workspaceId":id,"sessionId":"unknown","beforeSessionId":"missing"})
        );
        let error = call("first", Some("missing")).unwrap_err().into_ipc();
        assert!(error.contains("the anchor session is not accounted"));
        fs::remove_file(f.path(CURRENT, "stale")).unwrap();
        let snapshot =
            serde_json::to_value(workspaces::list_sessions(&file, &id, &f.store).unwrap()).unwrap();
        assert_eq!(
            snapshot["workspaces"][0]["sessionIds"],
            json!(["second", "first"])
        );
        assert_eq!(snapshot["orderSummaries"].as_array().unwrap().len(), 2);
        assert_eq!(workspaces::list(&file).unwrap()[0].session_ids.len(), 3);
        assert_eq!(
            call("first", Some("stale")).unwrap()["sessionIds"],
            json!(["second", "first"])
        );
        assert_eq!(workspaces::list(&file).unwrap()[0].session_ids.len(), 2);
    }
}

#[test]
fn cache_serves_valid_siblings_and_uses_the_physical_generation() {
    let f = Fixture::new(Encoding::Plain);
    f.write(2, "s", 21);
    let summary =
        || serde_json::to_value(f.store.summarize(f.store.headers().unwrap())).unwrap()[0].clone();
    f.cache("s", 21, CURRENT);
    assert!(summary().get("projections").is_none());
    f.cache("s", 21, 2);
    let file = f
        .temp
        .path()
        .join("storages/session_projcache/sessions/s.json");
    let original: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    for (key, other, seq) in [
        ("sessionListMetadata", "title", 8),
        ("title", "sessionListMetadata", 5),
    ] {
        let mut doc = original.clone();
        doc["record"]["rows"][key]["val"] = json!([]);
        fs::write(&file, serde_json::to_vec(&doc).unwrap()).unwrap();
        let row = summary();
        assert_eq!(row["projections"]["asOfSeq"], seq);
        assert!(row["projections"]["values"].get(other).is_some());
        assert!(row["projections"]["values"].get(key).is_none());
    }
}

#[test]
fn generated_session_wire_shapes_distinguish_records_literals_and_nullable_fields() {
    use ported_runtime::wire_records::port_types_f51b93a0f430::{
        T_SessionAvailability, T_SessionEventReadRequest, T_SessionListMetadata,
    };
    assert!(serde_json::from_str::<T_SessionListMetadata>(r#"{"blank":false}"#).is_err());
    assert!(serde_json::from_str::<T_SessionListMetadata>("[false,null]").is_err());
    let valid: T_SessionListMetadata =
        serde_json::from_str(r#"{"blank":false,"lastPromptAt":null,"extra":1}"#).unwrap();
    assert_eq!(
        serde_json::to_value(valid).unwrap(),
        json!({"blank":false,"lastPromptAt":null})
    );
    assert!(serde_json::from_str::<T_SessionAvailability>(r#"{"live":null}"#).is_err());
    assert!(serde_json::from_str::<T_SessionAvailability>(r#""new""#).is_err());
    assert!(serde_json::from_str::<T_SessionAvailability>(r#""live""#).is_ok());
    let request: T_SessionEventReadRequest =
        serde_json::from_str(r#"{"sessionId":"s","seq":0}"#).unwrap();
    assert!(serde_json::to_value(request)
        .unwrap()
        .get("before")
        .is_none());
}

#[test]
fn attachment_borrow_uses_the_current_session_root_and_requires_stable_content() {
    use ported_runtime::{desktop_profile::DesktopProfile, drag_resource::DragHost};
    use std::sync::Arc;
    let f = Fixture::new(Encoding::Plain);
    f.write(CURRENT, "s", 21);
    let cached = dunce::canonicalize(f.temp.path())
        .unwrap()
        .join("later-root");
    fs::create_dir(&cached).unwrap();
    fs::write(cached.join("example.txt"), b"original").unwrap();
    f.cache("s", 21, CURRENT);
    let row = f
        .temp
        .path()
        .join("storages/session_projcache/sessions/s.json");
    let mut document: Value = serde_json::from_slice(&fs::read(&row).unwrap()).unwrap();
    document["record"]["rows"]["workingDirectory"] = json!({"ver":3,"seq":8,"val":cached});
    fs::write(&row, serde_json::to_vec(&document).unwrap()).unwrap();
    let home = f.temp.path().join("profile-home");
    let profile = DesktopProfile::open_for_host(&home).unwrap();
    let host = profile
        .file_drag_host(&home, f.temp.path(), Ok(Arc::new(f.store.clone())))
        .unwrap();
    let request = |id: &str| {
        let address = format!("dsh-resource://file/session/{id}/example.txt");
        DragHost::session_request(&address.encode_utf16().collect::<Vec<_>>()).unwrap()
    };
    let check = || Ok(());
    let prepare = || {
        host.authorize_session(request("s"), &check)
            .unwrap()
            .unwrap()
    };
    assert!(prepare()
        .verify("renamed.txt", None, None, &check)
        .unwrap()
        .is_none());
    assert!(prepare()
        .verify("example.txt", Some(0), None, &check)
        .unwrap()
        .is_none());
    assert!(prepare()
        .verify("example.txt", None, Some(&"0".repeat(64)), &check)
        .unwrap()
        .is_none());
    let file = prepare()
        .verify("example.txt", Some(8), None, &check)
        .unwrap()
        .unwrap();
    assert!(file.still_current());
    fs::write(file.path(), b"modified length").unwrap();
    assert!(!file.still_current());
    assert!(host.authorize_session(request("missing"), &check).is_err());
    document["record"]["identity"]["createdAt"] = json!(22);
    fs::write(&row, serde_json::to_vec(&document).unwrap()).unwrap();
    // Stale cache must fall back to the stored header's cwd; the file exists only in the cached root.
    assert!(host
        .authorize_session(request("s"), &check)
        .unwrap()
        .is_none());
}
