//! Windows regressions for fs-local/watch.spec.ts and the real external
//! mutations in workspace-files/changes.spec.ts.
#![cfg(windows)]

use ported_runtime::local_watch::LocalWatch;
use std::fs;
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    mpsc::{self, Receiver, RecvTimeoutError},
    Mutex,
};
use std::time::Duration;
use tempfile::tempdir;

type Event = Result<(), String>;
const QUIET: Duration = Duration::from_millis(250);
const DEADLINE: Duration = Duration::from_secs(5);

fn start(path: &Path, directory: bool) -> (LocalWatch, Receiver<Event>) {
    let (tx, rx) = mpsc::channel();
    let watcher = LocalWatch::open(
        path,
        directory,
        move |result| {
            let _ = tx.send(result);
        },
        || false,
    )
    .unwrap();
    (watcher, rx)
}

fn quiet(rx: &Receiver<Event>) {
    assert_eq!(rx.recv_timeout(QUIET), Err(RecvTimeoutError::Timeout));
}
fn changed(rx: &Receiver<Event>) {
    assert_eq!(rx.recv_timeout(DEADLINE).unwrap(), Ok(()));
}
fn drain(rx: &Receiver<Event>) {
    while let Ok(event) = rx.recv_timeout(QUIET) {
        event.unwrap();
    }
}

#[test]
fn missing_file_ignores_siblings_and_observes_external_publication() {
    let dir = tempdir().unwrap();
    let staging = dir.path().join("staged");
    fs::write(&staging, b"published content").unwrap();
    let target = dir.path().join("selected");
    let (watcher, rx) = start(&target, false);
    fs::write(dir.path().join("unrelated"), b"other").unwrap();
    quiet(&rx);
    fs::rename(staging, &target).unwrap();
    changed(&rx);
    watcher.close().unwrap();
    fs::remove_file(target).unwrap();
    assert_eq!(
        rx.recv_timeout(DEADLINE),
        Err(RecvTimeoutError::Disconnected)
    );
}

#[test]
fn file_watch_survives_unlink_atomic_replacement_and_kind_change() {
    let dir = tempdir().unwrap();
    let target = dir.path().join("selected");
    fs::write(&target, b"initial").unwrap();
    let (watcher, rx) = start(&target, false);
    quiet(&rx);
    fs::remove_file(&target).unwrap();
    changed(&rx);
    fs::write(&target, b"reborn").unwrap();
    changed(&rx);
    drain(&rx);

    let staging = dir.path().join("staged");
    fs::write(&staging, b"complete replacement").unwrap();
    fs::rename(&staging, &target).unwrap();
    changed(&rx);
    drain(&rx);
    fs::write(&target, b"external write to the replacement").unwrap();
    changed(&rx);
    drain(&rx);
    fs::remove_file(&target).unwrap();
    fs::create_dir(&target).unwrap();
    changed(&rx);
    watcher.close().unwrap();
}

#[test]
fn directory_reports_external_direct_child_create_modify_remove() {
    for operation in ["create", "modify", "remove"] {
        let dir = tempdir().unwrap();
        let target = dir.path().join("child");
        if operation != "create" {
            fs::write(&target, b"before").unwrap();
        }
        let (watcher, rx) = start(dir.path(), true);
        quiet(&rx);
        if operation == "remove" {
            fs::remove_file(target).unwrap();
        } else {
            fs::write(target, b"after external mutation").unwrap();
        }
        changed(&rx);
        watcher.close().unwrap();
    }
}

#[test]
fn directory_does_not_recurse_or_report_editor_files() {
    let dir = tempdir().unwrap();
    let child = dir.path().join("child");
    fs::create_dir(&child).unwrap();
    let (watcher, rx) = start(dir.path(), true);
    fs::write(child.join("grandchild"), b"nested").unwrap();
    fs::write(dir.path().join(".buffer.swp"), b"swap").unwrap();
    fs::write(dir.path().join("draft~"), b"backup").unwrap();
    quiet(&rx);
    fs::create_dir(dir.path().join("direct")).unwrap();
    changed(&rx);
    watcher.close().unwrap();
}

#[test]
fn renamed_directory_releases_old_handle_and_watches_the_replacement() {
    let dir = tempdir().unwrap();
    let target = dir.path().join("watched");
    fs::create_dir(&target).unwrap();
    let (watcher, rx) = start(&target, true);
    let moved = dir.path().join("detached");
    fs::rename(&target, &moved).unwrap();
    changed(&rx);
    fs::write(moved.join("unrelated"), b"old directory").unwrap();
    quiet(&rx);
    fs::create_dir(&target).unwrap();
    changed(&rx);
    drain(&rx);
    fs::write(target.join("child"), b"new directory").unwrap();
    changed(&rx);
    watcher.close().unwrap();
}

#[test]
fn setup_cancellation_drops_acquired_handles_without_callback() {
    for cancel_at in [0, 1, 2] {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("existing"), b"initial").unwrap();
        let calls = AtomicUsize::new(0);
        let (tx, rx) = mpsc::channel();
        let result = LocalWatch::open(
            dir.path(),
            true,
            move |event| {
                tx.send(event).unwrap();
            },
            || calls.fetch_add(1, Ordering::SeqCst) >= cancel_at,
        );
        assert!(result.is_err());
        assert_eq!(
            rx.recv_timeout(DEADLINE),
            Err(RecvTimeoutError::Disconnected)
        );
        fs::remove_dir_all(dir.path()).unwrap();
    }
}

#[test]
fn initialization_io_error_is_delivered_once_and_releases_the_parent_watch() {
    use windows_sys::Win32::Storage::FileSystem::{FILE_FLAG_BACKUP_SEMANTICS, FILE_READ_DATA};
    let dir = tempdir().unwrap();
    let target = dir.path().join("locked");
    fs::create_dir(&target).unwrap();
    let exclusive = fs::File::options()
        .access_mode(FILE_READ_DATA)
        .share_mode(0)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(&target)
        .unwrap();
    let (tx, rx) = mpsc::channel();
    let result = LocalWatch::open(
        &target,
        true,
        move |e| {
            tx.send(e).unwrap();
        },
        || false,
    );
    let error = result.err().expect("sharing violation");
    assert_eq!(rx.recv_timeout(DEADLINE).unwrap(), Err(error));
    assert_eq!(
        rx.recv_timeout(DEADLINE),
        Err(RecvTimeoutError::Disconnected)
    );
    drop(exclusive);
    let (watcher, _) = start(&target, true);
    watcher.close().unwrap();
    fs::remove_dir(&target).unwrap();
}

#[test]
fn close_waits_for_callback_and_releases_the_native_read() {
    let dir = tempdir().unwrap();
    let (entered_tx, entered) = mpsc::channel();
    let (release, released) = mpsc::channel();
    let released = Mutex::new(released);
    let watcher = LocalWatch::open(
        dir.path(),
        true,
        move |event| {
            event.unwrap();
            entered_tx.send(()).unwrap();
            released.lock().unwrap().recv_timeout(DEADLINE).unwrap();
        },
        || false,
    )
    .unwrap();
    fs::create_dir(dir.path().join("child")).unwrap();
    entered.recv_timeout(DEADLINE).unwrap();
    let (finished_tx, finished) = mpsc::channel();
    let closing = std::thread::spawn(move || {
        let _ = finished_tx.send(watcher.close());
    });
    assert_eq!(finished.recv_timeout(QUIET), Err(RecvTimeoutError::Timeout));
    release.send(()).unwrap();
    finished.recv_timeout(DEADLINE).unwrap().unwrap();
    closing.join().unwrap();
    fs::remove_dir_all(dir.path()).unwrap();
}

#[test]
fn polling_environment_observes_files_and_applies_intervals_in_an_isolated_process() {
    const CASE: &str = "DSH_LOCAL_WATCH_TEST_CASE";
    if let Ok(case) = std::env::var(CASE) {
        let dir = tempdir().unwrap();
        let target = dir.path().join("watched");
        fs::create_dir(&target).unwrap();
        if case == "invalid" {
            let (tx, rx) = mpsc::channel();
            let result = LocalWatch::open(
                &target,
                true,
                move |event| {
                    tx.send(event).unwrap();
                },
                || false,
            );
            let error = result
                .err()
                .expect("watchFile must reject an invalid interval");
            assert!(error.contains("interval") && error.contains("NaN"));
            assert_eq!(rx.recv_timeout(DEADLINE).unwrap(), Err(error));
            return;
        }
        if case == "disabled" {
            let (watcher, rx) = start(&target, true);
            fs::create_dir(target.join("direct")).unwrap();
            changed(&rx);
            watcher.close().unwrap();
            return;
        }
        let text = target.join("file.txt");
        let binary = target.join("photo.PNG");
        fs::write(&text, b"initial").unwrap();
        fs::write(&binary, b"before").unwrap();
        fs::create_dir(target.join("child")).unwrap();
        let (watcher, rx) = start(&target, true);
        quiet(&rx);
        fs::write(target.join("child/grandchild"), b"nested").unwrap();
        fs::write(target.join(".tmp.swp"), b"editor buffer").unwrap();
        quiet(&rx);
        fs::write(&text, b"changed text").unwrap();
        changed(&rx);
        fs::write(&binary, b"changed binary").unwrap();
        changed(&rx);
        fs::remove_file(&text).unwrap();
        changed(&rx);
        fs::write(&text, b"published").unwrap();
        changed(&rx);
        watcher.close().unwrap();
        let missing = target.join("missing.txt");
        let (watcher, rx) = start(&missing, false);
        fs::write(target.join("other"), b"unrelated").unwrap();
        quiet(&rx);
        fs::rename(text, missing).unwrap();
        changed(&rx);
        watcher.close().unwrap();
        return;
    }
    let test = "polling_environment_observes_files_and_applies_intervals_in_an_isolated_process";
    for (case, enabled, interval) in [
        ("poll", "enabled", "20ms"),
        ("invalid", "TRUE", "junk"),
        ("disabled", "FaLsE", "junk"),
    ] {
        let run = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", test, "--nocapture"])
            .env(CASE, case)
            .env("CHOKIDAR_USEPOLLING", enabled)
            .env("CHOKIDAR_INTERVAL", interval)
            .output()
            .unwrap();
        assert!(
            run.status.success(),
            "{case}: {} {}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        );
    }
}
