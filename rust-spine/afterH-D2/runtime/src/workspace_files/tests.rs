use super::*;
use crate::{
    office_preview::Reason,
    session_files::{Header, SessionReader, Summary},
    session_history::Snapshot,
    workspaces::path_units,
};
use std::{
    fs,
    sync::{Arc, Mutex},
};

struct Sessions(Mutex<Option<Header>>);
impl SessionReader for Sessions {
    fn workspace_file_session(
        &self,
        id: &WireText,
        _: bool,
    ) -> std::result::Result<Option<(Header, Option<WireText>)>, String> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .as_ref()
            .filter(|h| &h.id == id)
            .cloned()
            .map(|h| (h, None)))
    }
    fn headers(&self) -> std::result::Result<Vec<Header>, String> {
        unreachable!()
    }
    fn read_history(&self, _: &Header) -> std::result::Result<Snapshot, String> {
        unreachable!()
    }
    fn summarize(&self, _: Vec<Header>) -> Vec<Summary> {
        unreachable!()
    }
}

fn setup(root: &Path) -> (Arc<Sessions>, OfficeWorkspaceFiles, Scope) {
    let session = WireText::from("selected");
    let sessions = Arc::new(Sessions(Mutex::new(Some(Header {
        version: 1,
        stored_version: 1,
        id: session.clone(),
        created_at: 0,
        cwd: Some(WireText(path_units(root).unwrap())),
        parent: None,
        seeded: false,
        origin: None,
        delegation_depth: 0,
        agent_preset: None,
    }))));
    let host = DragHost::new(
        Some(sessions.clone()),
        root.to_owned(),
        root.to_owned(),
        false,
    );
    let files = OfficeWorkspaceFiles::new(host, 3, 8).unwrap();
    let scope = files.scope_of(&session).unwrap().unwrap();
    (sessions, files, scope)
}

#[test]
fn scope_is_resolved_again_for_reads_and_stale_or_forged_scope_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let (sessions, files, scope) = setup(dir.path());
    let path = WireText::from("test.bin");
    fs::write(dir.path().join("test.bin"), b"ok").unwrap();
    assert!(files.scope_of(&"missing".into()).unwrap().is_none());
    let mut forged = scope.clone();
    forged.workspace_root = WireText::from("external-root");
    assert!(files.stat_file(&forged, &path, &|| false).is_err());
    assert_eq!(
        files
            .read_bytes(&scope, &path, &ByteReadOptions::default(), &|| false)
            .unwrap()
            .data,
        b"ok"
    );
    let retained = files
        .resolve_file(&scope, &path, &|| false)
        .unwrap()
        .unwrap();
    sessions.0.lock().unwrap().take();
    assert!(retained.read(16, &|| false).is_err());
    assert!(files
        .read_bytes(&scope, &path, &ByteReadOptions::default(), &|| false)
        .is_err());
    assert!(files.resolve_file(&scope, &path, &|| false).is_err());
}

#[test]
fn native_regular_file_ranges_relative_references_cap_and_versions() {
    let dir = tempfile::tempdir().unwrap();
    let (_, files, scope) = setup(dir.path());
    fs::create_dir(dir.path().join("docs")).unwrap();
    fs::write(dir.path().join("docs/report.docx"), b"").unwrap();
    fs::write(
        dir.path().join("docs/asset.bin"),
        [10, 20, 30, 40, 50, 60, 70, 80, 90],
    )
    .unwrap();
    let base: WireText = "docs/report.docx".into();
    let path: WireText = "docs/asset.bin".into();
    let label: WireText = "./part\\../asset.bin".into();
    let stat = files.stat_file(&scope, &path, &|| false).unwrap();
    let window = |offset: u64, length: u64| ByteReadOptions {
        base_file: Some(base.clone()),
        range: Some(ByteRange {
            offset: Some(offset as f64),
            length: Some(length as f64),
        }),
    };
    let read = files
        .read_bytes(&scope, &label, &window(1, 3), &|| false)
        .unwrap();
    assert_eq!(read.data, [20, 30, 40]);
    assert_eq!(read.stat.bytes, 9);
    assert_eq!(read.stat.version, stat.version);
    assert_eq!(read.stat.absolute_path, stat.absolute_path);
    assert_eq!(read.offset, 1);
    assert!(!read.eof);
    assert!(
        files
            .read_bytes(&scope, &label, &window(10, 1), &|| false)
            .unwrap()
            .eof
    );
    assert!(files
        .read_bytes(&scope, &label, &window(0, 4), &|| false)
        .unwrap_err()
        .into_ipc()
        .contains("workspace-file/too-large"));
    assert!(files
        .read_bytes(&scope, &path, &ByteReadOptions::default(), &|| false)
        .unwrap_err()
        .into_ipc()
        .contains("workspace-file/too-large"));
    for bad in ["/absolute", "C:\\absolute", "https:sample"] {
        assert!(files
            .read_bytes(&scope, &bad.into(), &window(0, 1), &|| false)
            .unwrap_err()
            .into_ipc()
            .contains("gateway/bad-request"));
    }
    assert!(matches!(
        files.read_range(&scope, &base, 0, 1, &|| true),
        Err(Failure::Cancelled)
    ));
    assert_eq!(
        files
            .read_range(&scope, &base, 0, 1, &|| false)
            .unwrap()
            .bytes,
        Some(0)
    );
    let selected = files
        .resolve_file(&scope, &path, &|| false)
        .unwrap()
        .unwrap();
    fs::write(dir.path().join("docs/asset.bin"), b"shorter").unwrap();
    assert!(matches!(
        selected.read(10, &|| false),
        Err(ReadFailure::Other(Failure::Render(
            Reason::V_source_changed
        )))
    ));
    assert_ne!(
        files.stat_file(&scope, &path, &|| false).unwrap().version,
        stat.version
    );
    assert!(files
        .stat_file(&scope, &"docs".into(), &|| false)
        .unwrap_err()
        .into_ipc()
        .contains("workspace-file/not-regular-file"));
    assert!(files
        .stat_file(&scope, &"missing".into(), &|| false)
        .unwrap_err()
        .into_ipc()
        .contains("workspace-file/not-found"));
}

#[test]
fn last_symlink_is_never_a_regular_preview_file() {
    let dir = tempfile::tempdir().unwrap();
    let (_, files, scope) = setup(dir.path());
    let path = dir.path().join("payload");
    let link = dir.path().join("link");
    fs::write(&path, b"content").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(path, link).unwrap();
    #[cfg(windows)]
    if let Err(error) = std::os::windows::fs::symlink_file(path, link) {
        // Non-elevated Windows hosts without Developer Mode cannot make symlinks.
        if error.raw_os_error() == Some(1314) {
            return;
        }
        panic!("{error}");
    }
    assert!(files
        .stat_file(&scope, &"link".into(), &|| false)
        .unwrap_err()
        .into_ipc()
        .contains("symlink"));
    assert!(files
        .resolve_file(&scope, &"link".into(), &|| false)
        .unwrap()
        .is_none());
}

#[test]
fn admitted_file_reads_use_the_mounted_backend_authority_and_preserve_the_open_handle() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("session");
    fs::create_dir(&root).unwrap();
    let (_, files, scope) = setup(&root);
    // The original scope supplies a base. The native backend can also authorize
    // an external regular file for a caller already admitted to that resource.
    let external = dir.path().join("report.docx");
    fs::write(&external, b"before").unwrap();
    let path = WireText(path_units(&external).unwrap());
    let resolved = files
        .resolve_file(&scope, &path, &|| false)
        .unwrap()
        .unwrap();
    let before = resolved.stat().version.clone();
    assert_eq!(
        files
            .read_bytes(
                &scope,
                &"../report.docx".into(),
                &ByteReadOptions::default(),
                &|| false
            )
            .unwrap()
            .data,
        b"before"
    );
    fs::rename(&external, dir.path().join("original.docx")).unwrap();
    fs::write(&external, b"new data").unwrap();
    assert_ne!(
        files.stat_file(&scope, &path, &|| false).unwrap().version,
        before
    );
    match resolved.read(16, &|| false) {
        Ok(data) => assert_eq!(data, b"before"),
        Err(ReadFailure::Other(Failure::Render(Reason::V_source_changed))) => (),
        _ => panic!("unexpected result after replacement"),
    }
}

#[test]
fn diagnostic_interpolation_preserves_unpaired_js_string_units() {
    let path = WireText(vec![0xd800]);
    let error = Located::Missing.require(&path).err().unwrap();
    assert!(error.into_ipc().contains("\\ud800"));
}

#[test]
fn remote_numbers_reach_service_validation_and_keep_the_pinned_gateway_failures() {
    let dir = tempfile::tempdir().unwrap();
    let (_, files, _) = setup(dir.path());
    for (json, field, min) in [
        (r#"{"offset":-1}"#, "offset", 0),
        (r#"{"length":1.5}"#, "length", 1),
        (r#"{"length":0}"#, "length", 1),
        (r#"{"offset":9007199254740992}"#, "offset", 0),
    ] {
        let range: ByteRange = serde_json::from_str(json).unwrap();
        let error = files.window(&"test".into(), &range).unwrap_err().into_ipc();
        let json: serde_json::Value = serde_json::from_str(&error).unwrap();
        assert_eq!(json["code"], "gateway/bad-request");
        assert_eq!(
            json["message"],
            format!("{field} must be a safe integer of at least {min}")
        );
    }
    for invalid in [r#"{"offset": null}"#, r#"{"length": "2"}"#] {
        assert!(serde_json::from_str::<ByteRange>(invalid).is_err());
    }
}

#[test]
fn text_pages_preserve_cr_empty_lines_bom_and_early_eof() {
    let dir = tempfile::tempdir().unwrap();
    let (_, files, scope) = setup(dir.path());
    let path = WireText::from("page");
    let file = dir.path().join("page");
    let read =
        |offset, limit| files.read_text(&scope, &path, &TextRange { offset, limit }, &|| false);
    fs::write(&file, "\u{feff}가\n\nx\r\n").unwrap();
    let page = read(None, Some(1.0)).unwrap();
    assert_eq!(
        (page.text.as_str(), page.lines, page.offset, page.eof),
        ("가", 1, 1, false)
    );
    let page = read(Some(2.0), Some(2.0)).unwrap();
    assert_eq!(
        (page.text.as_str(), page.lines, page.eof),
        ("\nx\r", 2, true)
    );
    let page = read(Some(4.0), None).unwrap();
    assert_eq!((page.text.as_str(), page.lines, page.eof), ("", 0, true));
    let err = read(None, None).unwrap_err().into_ipc();
    assert!(err.contains("workspace-file/too-large"));
    fs::write(&file, "\n").unwrap();
    let page = read(None, None).unwrap();
    assert_eq!((page.text.as_str(), page.lines, page.eof), ("", 1, true));
    fs::write(&file, "").unwrap();
    assert_eq!(read(None, None).unwrap().lines, 0);
}

#[test]
fn text_decodes_stream_chunks_and_charges_only_requested_lines() {
    let dir = tempfile::tempdir().unwrap();
    let (_, files, scope) = setup(dir.path());
    let path = WireText::from("stream");
    let file = dir.path().join("stream");
    let read = |offset| {
        files.read_text(
            &scope,
            &path,
            &TextRange {
                offset: Some(offset),
                limit: Some(1.0),
            },
            &|| false,
        )
    };
    let mut bytes = vec![b'a'; 64 * 1024 - 2];
    bytes.push(b'\n');
    bytes.extend_from_slice("한".as_bytes());
    fs::write(&file, &bytes).unwrap();
    assert_eq!(read(2.0).unwrap().text, "한");
    bytes.pop();
    fs::write(&file, &bytes).unwrap();
    assert!(read(2.0).unwrap_err().into_ipc().contains("not UTF-8 text"));
    let mut bytes = vec![b'a'; 9000];
    bytes.extend_from_slice(b"\n\0");
    fs::write(&file, &bytes).unwrap();
    assert!(read(2.0)
        .unwrap_err()
        .into_ipc()
        .contains("contains NUL bytes"));
    fs::write(&file, b"ok\n\0").unwrap();
    assert!(read(1.0).unwrap_err().into_ipc().contains("not UTF-8 text"));
    fs::write(&file, b"ok\nx\xff").unwrap();
    assert!(read(1.0).unwrap_err().into_ipc().contains("not UTF-8 text"));
}

#[test]
fn text_range_rejected_before_native_lookup() {
    let dir = tempfile::tempdir().unwrap();
    let (_, files, scope) = setup(dir.path());
    let files = files.with_max_lines(2.0).unwrap();
    for range in [
        TextRange {
            offset: Some(0.0),
            limit: None,
        },
        TextRange {
            offset: None,
            limit: Some(3.0),
        },
    ] {
        let err = files
            .read_text(&scope, &"absent".into(), &range, &|| false)
            .unwrap_err()
            .into_ipc();
        assert!(err.contains("gateway/bad-request"));
    }
    assert!(serde_json::from_str::<TextRange>(r#"{"offset":null}"#).is_err());
}

#[tokio::test]
async fn change_subscription_refuses_an_outside_directory_before_watcher_initialization() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("workspace");
    fs::create_dir(&root).unwrap();
    let (_, files, scope) = setup(&root);
    let stream = Arc::new(ChangeStream::default());
    let path = WireText(path_units(dir.path()).unwrap());
    let failure = stream
        .next(Arc::new(files), scope, path)
        .await
        .unwrap_err()
        .into_ipc();
    assert!(failure.contains("workspace-file/outside-workspace"));
    stream.close().unwrap();
}

#[cfg(windows)]
#[tokio::test]
async fn target_observations_read_current_stat_and_closing_a_sibling_preserves_the_live_watcher() {
    use crate::{
        fs_observation::{Binding, Observation},
        patch_tool::Target,
    };
    use std::sync::mpsc;
    let dir = tempfile::tempdir().unwrap();
    let (_, files, scope) = setup(dir.path());
    let files = Arc::new(files);
    fs::write(dir.path().join("watched"), b"unchanged").unwrap();
    let path = WireText::from("watched");
    let stat = files.stat_file(&scope, &path, &|| false).unwrap();
    let one = Arc::new(ChangeStream::default());
    let two = Arc::new(ChangeStream::default());
    let streams = [one.clone(), two.clone()];
    let (stop, rx) = mpsc::channel::<()>();
    let watchdog = std::thread::spawn(move || {
        if rx.recv_timeout(std::time::Duration::from_secs(15))
            == Err(mpsc::RecvTimeoutError::Timeout)
        {
            for stream in streams {
                stream.cancel();
            }
        }
    });
    for stream in [&one, &two] {
        assert!(matches!(
            stream
                .next(files.clone(), scope.clone(), path.clone())
                .await
                .unwrap(),
            WatchFrame::Ready
        ));
    }
    one.close().unwrap();
    let emit = |key: WireText| {
        Binding {
            events: files.observation_events(),
            actor: None,
        }
        .observed(
            &Target {
                f_targetKey: key.into(),
                f_displayPath: path.clone(),
            },
            &Observation::from_absent(),
        )
    };
    emit(WireText::from("unrelated identity"));
    emit(stat.absolute_path.clone());
    match two
        .next(files.clone(), scope.clone(), path.clone())
        .await
        .unwrap()
    {
        WatchFrame::Change {
            change:
                Change::Present {
                    absolute_path,
                    version,
                },
        } => {
            assert_eq!(absolute_path, stat.absolute_path);
            assert_eq!(version, stat.version);
        }
        frame => panic!("unexpected frame: {frame:?}"),
    }
    fs::remove_file(dir.path().join("watched")).unwrap();
    emit(stat.absolute_path.clone());
    assert!(matches!(
        two.next(files, scope, path).await.unwrap(),
        WatchFrame::Change {
            change: Change::Absent { absent: true, .. }
        }
    ));
    two.close().unwrap();
    let _ = stop.send(());
    watchdog.join().unwrap();
}

#[cfg(windows)]
#[tokio::test]
async fn initialization_queues_observations_and_publishes_ready_before_their_current_metadata() {
    use crate::{
        fs_observation::{Binding, Observation, ObservationEvents},
        patch_tool::Target,
    };
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    };
    struct DuringLookup {
        sessions: Arc<Sessions>,
        events: Arc<ObservationEvents>,
        target: Target,
        first: AtomicBool,
    }
    impl SessionReader for DuringLookup {
        fn workspace_file_session(
            &self,
            id: &WireText,
            projection: bool,
        ) -> std::result::Result<Option<(Header, Option<WireText>)>, String> {
            if self.first.swap(false, Ordering::AcqRel) {
                Binding {
                    events: &self.events,
                    actor: None,
                }
                .observed(&self.target, &Observation::from_absent());
            }
            self.sessions.workspace_file_session(id, projection)
        }
        fn headers(&self) -> std::result::Result<Vec<Header>, String> {
            unreachable!()
        }
        fn read_history(&self, _: &Header) -> std::result::Result<Snapshot, String> {
            unreachable!()
        }
        fn summarize(&self, _: Vec<Header>) -> Vec<Summary> {
            unreachable!()
        }
    }
    let dir = tempfile::tempdir().unwrap();
    let (sessions, original, scope) = setup(dir.path());
    let file = WireText::from("early");
    fs::write(dir.path().join("early"), b"initial").unwrap();
    let stat = original.stat_file(&scope, &file, &|| false).unwrap();
    let events = Arc::new(ObservationEvents::default());
    let store = DuringLookup {
        sessions,
        events: events.clone(),
        target: Target {
            f_displayPath: file.clone(),
            f_targetKey: stat.absolute_path.clone().into(),
        },
        first: AtomicBool::new(true),
    };
    let host = DragHost::new(
        Some(Arc::new(store)),
        dir.path().to_owned(),
        dir.path().to_owned(),
        false,
    );
    let files = Arc::new(
        OfficeWorkspaceFiles::new(host, 3, 8)
            .unwrap()
            .with_observation_events(events),
    );
    let stream = Arc::new(ChangeStream::default());
    let deadline = stream.clone();
    let (complete, rx) = mpsc::channel::<()>();
    let watchdog = std::thread::spawn(move || {
        if rx.recv_timeout(std::time::Duration::from_secs(15))
            == Err(mpsc::RecvTimeoutError::Timeout)
        {
            deadline.cancel();
        }
    });
    assert!(matches!(
        stream
            .next(files.clone(), scope.clone(), file.clone())
            .await
            .unwrap(),
        WatchFrame::Ready
    ));
    match stream.next(files, scope, file).await.unwrap() {
        WatchFrame::Change {
            change:
                Change::Present {
                    absolute_path,
                    version,
                },
        } => {
            assert_eq!(absolute_path, stat.absolute_path);
            assert_eq!(version, stat.version);
        }
        frame => panic!("unexpected queued frame: {frame:?}"),
    }
    stream.close().unwrap();
    let _ = complete.send(());
    watchdog.join().unwrap();
}

#[path = "list_tests.rs"]
mod listing;

#[path = "search_service_tests.rs"]
mod searching;
