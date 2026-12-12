use ported_runtime::{office_preview::*, remote_failure::RemoteFailure, wire::WireText};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc, Mutex,
    },
};

const PDF: &[u8] = b"%PDF-1.7\npreview\n%%EOF\n";

#[derive(Default)]
struct Observations {
    probes: AtomicUsize,
    reads: AtomicUsize,
    reservations: Mutex<Vec<u64>>,
    denied: AtomicBool,
    changed: AtomicBool,
    change_during_read: AtomicBool,
    overflow: AtomicBool,
    unknown_size: AtomicBool,
}
struct Files(Arc<Observations>);
struct Target(FileStat, Arc<Observations>);
impl Observations {
    fn stat(&self, path: &WireText) -> FileStat {
        FileStat {
            absolute_path: path.clone(),
            version: if self.changed.load(Ordering::SeqCst) {
                "v2"
            } else {
                "v1"
            }
            .into(),
            bytes: (!self.unknown_size.load(Ordering::SeqCst)).then_some(4),
        }
    }
}
impl WorkspaceFiles for Files {
    fn read_range(
        &self,
        _: &Scope,
        path: &WireText,
        offset: u64,
        len: usize,
        _: &CancelCheck<'_>,
    ) -> Result<FileStat> {
        assert_eq!((offset, len), (0, 1));
        self.0.probes.fetch_add(1, Ordering::SeqCst);
        if self.0.denied.load(Ordering::SeqCst) {
            return Err(RemoteFailure::bad_request("content denied").into());
        }
        Ok(self.0.stat(path))
    }
    fn stat(&self, _: &Scope, path: &WireText, _: &CancelCheck<'_>) -> Result<FileStat> {
        Ok(self.0.stat(path))
    }
    fn resolve_file(
        &self,
        _: &Scope,
        path: &WireText,
        _: &CancelCheck<'_>,
    ) -> Result<Option<Box<dyn ResolvedFile>>> {
        Ok(Some(Box::new(Target(self.0.stat(path), self.0.clone()))))
    }
}
impl ResolvedFile for Target {
    fn stat(&self) -> &FileStat {
        &self.0
    }
    fn read(
        &self,
        reserved: u64,
        _: &CancelCheck<'_>,
    ) -> std::result::Result<Vec<u8>, ReadFailure> {
        self.1.reads.fetch_add(1, Ordering::SeqCst);
        self.1.reservations.lock().unwrap().push(reserved);
        if self.1.change_during_read.load(Ordering::SeqCst) {
            self.1.changed.store(true, Ordering::SeqCst);
        }
        if self.1.overflow.load(Ordering::SeqCst) {
            return Err(ReadFailure::TooLarge);
        }
        Ok(b"test".to_vec())
    }
}
#[derive(Default)]
struct Kit {
    scratch: Mutex<Vec<PathBuf>>,
    fail_next: AtomicBool,
}
impl KitRenderer for Kit {
    fn render(
        &self,
        input: &Path,
        output: &Path,
        _: &CancelCheck<'_>,
    ) -> std::result::Result<Vec<WireText>, KitFailure> {
        assert_eq!(input.parent(), output.parent());
        assert_eq!(input.file_stem().unwrap(), "source");
        assert_eq!(output.file_name().unwrap(), "converted.pdf");
        assert_eq!(fs::read(input).unwrap(), b"test");
        self.scratch
            .lock()
            .unwrap()
            .push(input.parent().unwrap().to_owned());
        if self.fail_next.swap(false, Ordering::SeqCst) {
            return Err(KitFailure::Code("timeout".into()));
        }
        fs::write(output, PDF).unwrap();
        Ok(vec!["Missing Serif".into()])
    }
}
fn scope(id: &str) -> Scope {
    Scope {
        session_id: id.into(),
        workspace_root: r"C:\workspace".into(),
    }
}
fn service(limits: Limits) -> (OfficePreview, Arc<Observations>, Arc<Kit>) {
    let fs = Arc::new(Observations::default());
    let kit = Arc::new(Kit::default());
    (
        OfficePreview::new(Some(Arc::new(Files(fs.clone()))), kit.clone(), limits).unwrap(),
        fs,
        kit,
    )
}
async fn render(service: &OfficePreview, session: &str, path: &str) -> Result<RenderedDocument> {
    service
        .render(
            scope(session),
            path.into(),
            Priority::V_foreground,
            &Cancellation::default(),
        )
        .await
}

#[tokio::test]
async fn every_cache_hit_authorizes_and_only_equal_scoped_versions_skip_the_bounded_read() {
    let (service, fs, kit) = service(Limits::default());
    let path = r"C:\자료\Report.DOCX";
    let mut first = render(&service, "a", path).await.unwrap();
    assert_eq!(first.absolute_path, WireText::from(path));
    assert_eq!((first.offset, first.eof, first.bytes), (0, true, PDF.len()));
    assert_eq!(
        first.generation,
        service.generation(&Cancellation::default()).unwrap()
    );
    first.data[0] = 0;
    first.missing_fonts.clear();
    let hit = render(&service, "a", path).await.unwrap();
    assert_eq!(hit.data, PDF);
    assert_eq!(hit.missing_fonts, vec![WireText::from("Missing Serif")]);
    assert_eq!(fs.reads.load(Ordering::SeqCst), 1);
    fs.denied.store(true, Ordering::SeqCst);
    let denied = render(&service, "a", path).await.unwrap_err().into_ipc();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&denied).unwrap()["message"],
        "content denied"
    );
    fs.denied.store(false, Ordering::SeqCst);
    render(&service, "b", path).await.unwrap();
    fs.changed.store(true, Ordering::SeqCst);
    assert_eq!(
        render(&service, "b", path).await.unwrap().version,
        WireText::from("v2")
    );
    assert_eq!(
        (
            fs.probes.load(Ordering::SeqCst),
            fs.reads.load(Ordering::SeqCst)
        ),
        (5, 3)
    );
    assert_eq!(kit.scratch.lock().unwrap().len(), 1);
    render(&service, "a", "copy.PPT").await.unwrap();
    let scratch = kit.scratch.lock().unwrap().clone();
    assert_eq!(scratch.len(), 2);
    assert!(scratch.iter().all(|directory| !directory.exists()));
    service.dispose().await;
}

#[tokio::test]
async fn rechecks_identity_on_overflow_and_preserves_the_unknown_size_reservation() {
    let (service, fs, kit) = service(Limits {
        max_input_bytes: 7,
        ..Default::default()
    });
    fs.unknown_size.store(true, Ordering::SeqCst);
    fs.overflow.store(true, Ordering::SeqCst);
    assert!(matches!(
        render(&service, "a", "x.xls").await,
        Err(Failure::Render(Reason::V_input_too_large))
    ));
    fs.change_during_read.store(true, Ordering::SeqCst);
    assert!(matches!(
        render(&service, "a", "x.xls").await,
        Err(Failure::Render(Reason::V_source_changed))
    ));
    fs.changed.store(false, Ordering::SeqCst);
    fs.overflow.store(false, Ordering::SeqCst);
    assert!(matches!(
        render(&service, "a", "x.xls").await,
        Err(Failure::Render(Reason::V_source_changed))
    ));
    assert_eq!(*fs.reservations.lock().unwrap(), [7, 7, 7]);
    assert!(kit.scratch.lock().unwrap().is_empty());
}

#[tokio::test]
async fn retry_after_engine_failure_does_not_retain_the_failure_or_scratch_directory() {
    let (service, fs, kit) = service(Limits::default());
    kit.fail_next.store(true, Ordering::SeqCst);
    let error = render(&service, "a", "x.ppt").await.unwrap_err().into_ipc();
    let wire: serde_json::Value = serde_json::from_str(&error).unwrap();
    assert_eq!(
        wire,
        serde_json::json!({"message":"Office conversion failed.","code":"document-render/failed","details":{"reason":"timeout"}})
    );
    assert!(kit
        .scratch
        .lock()
        .unwrap()
        .iter()
        .all(|directory| !directory.exists()));
    assert_eq!(render(&service, "a", "x.ppt").await.unwrap().data, PDF);
    assert_eq!(fs.reads.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn rejects_unsupported_hidden_extensions_early_and_refuses_speculation_before_source_read() {
    let (service, fs, _) = service(Limits {
        max_background_conversions: 0,
        ..Default::default()
    });
    for path in ["presentation.odp", ".docx", "report.docx."] {
        assert!(matches!(
            render(&service, "a", path).await,
            Err(Failure::Render(Reason::V_unsupported_format))
        ));
    }
    let caller = Cancellation::default();
    assert!(matches!(
        service
            .render(
                scope("a"),
                "doc.pptx".into(),
                Priority::V_background,
                &caller
            )
            .await,
        Err(Failure::Render(Reason::V_busy))
    ));
    caller.cancel();
    assert!(matches!(
        service
            .render(
                scope("a"),
                "doc.pptx".into(),
                Priority::V_foreground,
                &caller
            )
            .await,
        Err(Failure::Cancelled)
    ));
    assert_eq!(
        (
            fs.probes.load(Ordering::SeqCst),
            fs.reads.load(Ordering::SeqCst)
        ),
        (1, 0)
    );
}

#[test]
fn output_validation_uses_the_opened_file_size_and_nodes_ascii_pdf_tail() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("preview.pdf");
    assert!(
        matches!(read_pdf(&path,100,&||false),Err(OutputError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound && error.raw_os_error().is_some())
    );
    fs::write(&path, PDF).unwrap();
    assert_eq!(read_pdf(&path, PDF.len() as u64, &|| false).unwrap(), PDF);
    assert!(matches!(
        read_pdf(&path, 3, &|| false),
        Err(OutputError::Rejected {
            reason: Reason::V_output_too_large,
            ..
        })
    ));
    assert!(matches!(
        read_pdf(root.path(), 100, &|| false),
        Err(OutputError::Rejected {
            reason: Reason::V_invalid_output,
            ..
        })
    ));
    let mut bytes = PDF.to_vec();
    bytes[0] |= 128;
    bytes.push(11);
    fs::write(&path, &bytes).unwrap();
    assert_eq!(read_pdf(&path, 100, &|| false).unwrap(), bytes);
    bytes.extend_from_slice(&[32; 1024]);
    fs::write(&path, &bytes).unwrap();
    assert!(matches!(
        read_pdf(&path, 4096, &|| false),
        Err(OutputError::Rejected {
            reason: Reason::V_invalid_output,
            ..
        })
    ));
    fs::write(&path, b"\x89PNG\r\n\x1a\n").unwrap();
    assert!(read_png(&path, 8, &|| false).is_ok());
    assert!(matches!(
        read_pdf(&path, 8, &|| false),
        Err(OutputError::Rejected {
            reason: Reason::V_invalid_output,
            ..
        })
    ));
    assert!(matches!(
        read_output(&path, 8, &|| true),
        Err(OutputError::Cancelled)
    ));
}

#[tokio::test]
async fn final_reader_cancellation_releases_reader_capacity_but_joins_engine_teardown() {
    struct WaitingKit {
        entered: Mutex<Option<tokio::sync::oneshot::Sender<()>>>,
        release: Mutex<std::sync::mpsc::Receiver<()>>,
    }
    impl KitRenderer for WaitingKit {
        fn render(
            &self,
            _: &Path,
            _: &Path,
            cancelled: &CancelCheck<'_>,
        ) -> std::result::Result<Vec<WireText>, KitFailure> {
            self.entered
                .lock()
                .unwrap()
                .take()
                .unwrap()
                .send(())
                .unwrap();
            self.release
                .lock()
                .unwrap()
                .recv_timeout(std::time::Duration::from_secs(10))
                .unwrap();
            assert!(cancelled());
            Err(KitFailure::Other)
        }
    }
    let (entered_tx, entered_rx) = tokio::sync::oneshot::channel();
    let (release, held) = std::sync::mpsc::channel();
    let files = Arc::new(Observations::default());
    let kit = Arc::new(WaitingKit {
        entered: Mutex::new(Some(entered_tx)),
        release: Mutex::new(held),
    });
    let service = OfficePreview::new(
        Some(Arc::new(Files(files.clone()))),
        kit,
        Limits {
            max_readers: 1,
            max_concurrent_conversions: 1,
            ..Default::default()
        },
    )
    .unwrap();
    let caller = Cancellation::default();
    let request = {
        let service = service.clone();
        let signal = caller.clone();
        tokio::spawn(async move {
            service
                .render(scope("a"), "a.doc".into(), Priority::V_foreground, &signal)
                .await
        })
    };
    entered_rx.await.unwrap();
    assert!(matches!(
        render(&service, "a", "b.doc").await,
        Err(Failure::Render(Reason::V_busy))
    ));
    caller.cancel();
    assert!(matches!(request.await.unwrap(), Err(Failure::Cancelled)));

    // An already-running converter still owns the source capacity. Disposal
    // cannot complete until that converter returns and its scratch is removed.
    let (disposing_tx, disposing_rx) = tokio::sync::oneshot::channel();
    let closing_service = service.clone();
    let closing = tokio::spawn(async move {
        let _ = disposing_tx.send(());
        closing_service.dispose().await;
    });
    disposing_rx.await.unwrap();
    assert!(!closing.is_finished());
    release.send(()).unwrap();
    closing.await.unwrap();
    assert_eq!(files.reads.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn alias_eviction_requires_another_source_read_and_content_eviction_requires_another_render()
{
    let (service, fs, kit) = service(Limits {
        max_source_entries: 1,
        max_cached_entries: 1,
        ..Default::default()
    });
    for path in ["a.pptx", "b.pptx", "a.pptx", "other.xls", "a.pptx"] {
        render(&service, "a", path).await.unwrap();
    }
    assert_eq!(fs.reads.load(Ordering::SeqCst), 5);
    assert_eq!(kit.scratch.lock().unwrap().len(), 3);
}

#[test]
fn changing_output_is_rejected_and_the_open_handle_is_released() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("preview.pdf");
    for expected in [Reason::V_invalid_output, Reason::V_output_too_large] {
        fs::write(&path, PDF).unwrap();
        let calls = AtomicUsize::new(0);
        // The second poll follows the open-handle stat and precedes its first read.
        let mutate = || {
            if calls.fetch_add(1, Ordering::SeqCst) == 1 {
                if expected == Reason::V_invalid_output {
                    fs::write(&path, b"short").unwrap();
                } else {
                    use std::io::Write;
                    fs::OpenOptions::new()
                        .append(true)
                        .open(&path)
                        .unwrap()
                        .write_all(b"extra")
                        .unwrap();
                }
            }
            false
        };
        let failure = read_pdf(&path, PDF.len() as u64, &mutate).unwrap_err();
        assert!(matches!(failure,OutputError::Rejected{reason,..} if reason == expected));
        fs::remove_file(&path).unwrap();
    }
}

#[tokio::test]
async fn provider_classifies_both_absent_and_nonregular_output_without_disclosing_the_local_error()
{
    struct MissingOrDirectory(bool);
    impl KitRenderer for MissingOrDirectory {
        fn render(
            &self,
            _: &Path,
            path: &Path,
            _: &CancelCheck<'_>,
        ) -> std::result::Result<Vec<WireText>, KitFailure> {
            if self.0 {
                fs::create_dir(path).unwrap();
            }
            Ok(Vec::new())
        }
    }
    for directory in [false, true] {
        let service = OfficePreview::new(
            Some(Arc::new(Files(Arc::new(Observations::default())))),
            Arc::new(MissingOrDirectory(directory)),
            Limits::default(),
        )
        .unwrap();
        let failed = render(&service, "a", "slides.pptx").await.unwrap_err();
        let wire: serde_json::Value = serde_json::from_str(&failed.into_ipc()).unwrap();
        assert_eq!(
            wire,
            serde_json::json!({"code":"document-render/failed","details":{"reason":"invalid-output"},"message":"Office conversion failed."})
        );
    }
}

#[test]
fn distinguishes_raw_engine_codes_from_provider_and_argument_failures() {
    for (engine, expected) in [
        (
            KitFailure::Code("invalid-document".into()),
            Reason::V_invalid_document,
        ),
        (KitFailure::Code("busy".into()), Reason::V_failed),
        (KitFailure::Provider(Reason::V_busy), Reason::V_busy),
        (KitFailure::InvalidArgument, Reason::V_invalid_request),
        (KitFailure::Other, Reason::V_failed),
    ] {
        assert!(matches!(Failure::from(engine), Failure::Render(reason) if reason == expected));
    }
}

#[tokio::test]
async fn windows_paths_keep_raw_utf16_through_scoped_source_aliases() {
    let (service, fs, kit) = service(Limits::default());
    for unit in [0xd800, 0xdc01, 0xd800] {
        let mut path: Vec<u16> = r"\\server\share\slides-".encode_utf16().collect();
        path.push(unit);
        path.extend(".PPTX".encode_utf16());
        let path = WireText(path);
        let output = service
            .render(
                scope("文"),
                path.clone(),
                Priority::V_foreground,
                &Cancellation::default(),
            )
            .await
            .unwrap();
        assert_eq!(output.absolute_path, path);
    }
    assert_eq!(fs.reads.load(Ordering::SeqCst), 2);
    assert_eq!(kit.scratch.lock().unwrap().len(), 1);
    if cfg!(windows) {
        // path.win32.extname skips the drive prefix, so this is a dotfile.
        assert!(matches!(
            render(&service, "文", "C:.DOCX").await,
            Err(Failure::Render(Reason::V_unsupported_format))
        ));
        assert_eq!(fs.probes.load(Ordering::SeqCst), 3);
    }
}
