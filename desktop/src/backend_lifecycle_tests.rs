//! Windows acceptance through the real profile loader, native Host and request guards.
//! The test owner has no window, so shell disposal cannot touch a user's active UI.
use super::*;
use ported_runtime::desktop_backend::FailureCallback;
use std::time::Duration;

struct Fixture {
    _directory: tempfile::TempDir,
    owner: Backend,
    phases: Arc<Mutex<Vec<&'static str>>>,
}

impl Fixture {
    fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let paths = Arc::new(Paths {
            home: directory.path().join("home"),
            data: directory.path().join("data"),
            user_home: directory.path().join("user"),
            resources: directory.path().join("resources"),
            migrate_legacy: false,
        });
        for path in [&paths.home, &paths.data, &paths.user_home, &paths.resources] {
            std::fs::create_dir_all(path).unwrap();
        }
        let prepared = Arc::new(Mutex::new(None));
        let phases = Arc::new(Mutex::new(vec![]));
        let attempts = paths.clone();
        let selection = prepared.clone();
        let trace = phases.clone();
        let controller = Controller::new(
            tokio::runtime::Handle::current(),
            move |fail: FailureCallback| {
                let profile = selection
                    .lock()
                    .unwrap()
                    .take()
                    .expect("profile prepared by Backend::start");
                Ok(Arc::new(NativeHost::new(
                    Weak::new(),
                    attempts.clone(),
                    profile,
                    fail,
                )))
            },
            move |state| trace.lock().unwrap().push(state.phase()),
        );
        let owner = Backend {
            controller,
            paths,
            prepared,
            shell: Mutex::new(None),
        };
        Self {
            _directory: directory,
            owner,
            phases,
        }
    }
    fn access(&self) -> Option<HostUse> {
        self.owner.controller.host().and_then(|host| host.acquire())
    }
}

#[tokio::test(flavor = "current_thread")]
#[cfg_attr(not(windows), ignore = "Windows native Host comparison")]
async fn real_host_withdraws_admission_and_waits_for_a_detached_blocking_request_on_close() {
    let f = Fixture::new();
    assert!(f.access().is_none());
    let startup = f.owner.start();
    assert!(startup.same(&f.owner.start()));
    assert!(f.access().is_none());
    startup.await.unwrap();
    let native = f.owner.controller.host().unwrap();
    let request = f.access().unwrap();
    assert!(request.module_bootstrap.is_object());
    let (entered, started) = tokio::sync::oneshot::channel();
    let (release, held) = std::sync::mpsc::channel();
    let work = request.blocking(move || {
        entered.send(()).unwrap();
        held.recv_timeout(Duration::from_secs(15))
            .expect("release held request");
    });
    started.await.unwrap();
    drop(work); // The renderer can abandon its waiter while the disk task still runs.
    drop(request);
    let close = f.owner.controller.close();
    assert!(close.same(&f.owner.controller.close()));
    assert!(f.access().is_none());
    tokio::time::timeout(Duration::from_secs(10), async {
        while native.services.lock().unwrap().is_some() {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    assert!(native.acquire().is_none());
    assert!(
        tokio::time::timeout(Duration::from_millis(20), close.wait())
            .await
            .is_err()
    );
    release.send(()).unwrap();
    close.await.unwrap();
    f.owner.close().await.unwrap();
    tokio::time::timeout(Duration::from_secs(1), native.admission.drain())
        .await
        .expect("all admitted requests have finished");
    assert!(f.owner.start().await.is_err());
    assert_eq!(*f.phases.lock().unwrap(), ["starting", "ready"]);
}

#[tokio::test(flavor = "current_thread")]
#[cfg_attr(not(windows), ignore = "Windows native Host comparison")]
async fn malformed_selected_profile_publishes_the_original_startup_failure_and_blocks_host_access()
{
    let f = Fixture::new();
    std::fs::write(f.owner.paths.home.join("cordis.patch.yml"), "[unclosed\n").unwrap();
    let rejected = f.owner.start().await.unwrap_err();
    assert!(f.access().is_none());
    let BackendState::Error { failure, message } = f.owner.controller.state() else {
        panic!("expected Host startup error")
    };
    assert!(failure.same_value(&rejected));
    assert_eq!(message, failure.desktop_message());
    assert_eq!(*f.phases.lock().unwrap(), ["starting", "error"]);
    let (first, second) = tokio::join!(f.owner.close(), f.owner.close());
    first.unwrap();
    second.unwrap();
    assert!(f.owner.start().await.is_err());
}

#[tokio::test(flavor = "current_thread")]
#[cfg_attr(not(windows), ignore = "Windows native Host comparison")]
async fn only_an_uncaught_blocking_host_failure_revokes_the_ready_attempt() {
    let f = Fixture::new();
    f.owner.start().await.unwrap();
    let admitted = f.access().unwrap();
    let local = admitted
        .blocking(|| Err::<(), _>("request rejected"))
        .await
        .unwrap();
    assert_eq!(local, Err("request rejected"));
    assert!(f.access().is_some());
    let outcome = admitted
        .blocking(|| -> () { panic!("uncaught native request failure") })
        .await;
    assert!(outcome.is_err());
    assert!(f.access().is_none());
    let BackendState::Error { failure, .. } = f.owner.controller.state() else {
        panic!("expected failed Host")
    };
    assert!(failure
        .message_string()
        .contains("uncaught native request failure"));
    let close = f.owner.controller.close();
    assert!(close.same(&f.owner.controller.close()));
    assert!(
        tokio::time::timeout(Duration::from_millis(20), close.wait())
            .await
            .is_err()
    );
    drop(admitted);
    close.await.unwrap();
    assert_eq!(*f.phases.lock().unwrap(), ["starting", "ready", "error"]);
}

#[tokio::test(flavor = "current_thread")]
#[cfg_attr(not(windows), ignore = "Windows native Host comparison")]
async fn quit_inspection_belongs_to_the_published_host_generation() {
    let f = Fixture::new();
    let inspector = || f.access().map(|host| host.quit_inspection.clone());
    assert!(crate::quit::inspection(inspector()).await.is_none());

    let starting = f.owner.start();
    assert!(inspector().is_none());
    starting.await.unwrap();
    let previous = inspector().unwrap();
    let result = crate::quit::inspection(Some(previous.clone())).await;
    assert_eq!(
        result.as_ref().unwrap().as_ref().unwrap_err(),
        "desktop quit: task services are unavailable"
    );
    assert_eq!(crate::quit::decision_row(result), 1);

    let stopping = f.owner.controller.stop();
    assert!(inspector().is_none());
    stopping.await.unwrap();
    assert_eq!(
        previous.inspect().await.unwrap_err(),
        "desktop quit: Host is stopping"
    );

    f.owner.start().await.unwrap();
    let current = inspector().unwrap();
    assert!(!Arc::ptr_eq(&previous, &current));
    assert_eq!(
        crate::quit::decision_row(crate::quit::inspection(Some(current)).await),
        1
    );
    f.owner.close().await.unwrap();
}

#[tokio::test(flavor = "current_thread")]
#[cfg_attr(not(windows), ignore = "Windows native Host comparison")]
async fn invalid_existing_profile_manifest_is_a_host_fatal_with_recovery_detail() {
    let f = Fixture::new();
    let dir = f.owner.profile_directory();
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("package.json");
    std::fs::write(&path, "[]").unwrap();
    let error = f.owner.start().await.unwrap_err();
    let message = format!(
        "dsh: profile manifest {} must hold a JSON object",
        path.display()
    );
    assert_eq!(error.message_string(), message);
    assert!(error.host_diagnostic().is_some());
    assert!(f.access().is_none());
    assert_eq!(*f.phases.lock().unwrap(), ["starting", "error"]);
    f.owner.close().await.unwrap();
}
