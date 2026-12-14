use super::*;

#[test]
fn startup_failure_and_preexisting_abort_set_distinct_outcomes() {
    let abort = Abort::default();
    let start = Instant::now();
    let timeout = Duration::from_millis(500);
    let grace = Duration::from_millis(100);
    assert_eq!(
        collect_with(vec![], &abort, start, timeout, grace, || Err(
            io::Error::other("missing worker")
        )),
        Outcome::default()
    );
    abort.request();
    assert_eq!(
        collect_with(vec![], &abort, start, timeout, grace, || panic!(
            "started a cancelled worker"
        )),
        Outcome {
            cancelled: true,
            ..Outcome::default()
        }
    );
}

#[test]
fn invalid_job_deadlines_reject_even_when_already_aborted() {
    let abort = Abort::default();
    abort.request();
    for (timeout, grace) in [
        (500.0, 0.0),
        (0.0, 1.0),
        (100.0, 100.0),
        (1.5, 1.0),
        (500.0, 1.5),
        (f64::INFINITY, 1.0),
        (500.0, f64::NAN),
        (9_007_199_254_740_992.0, 1.0),
    ] {
        assert_eq!(
            collect(
                Path::new("unused"),
                vec![],
                &abort,
                Instant::now(),
                timeout,
                grace
            ),
            Err(contract::INVALID_DEADLINES)
        );
    }
}

#[test]
fn append_requires_an_affirmative_message_clean_exit_and_no_cancellation_or_failure() {
    assert!(Outcome::default().exit(true, true, false).appended);
    for (message, exit, failed) in [
        (false, true, false),
        (true, false, false),
        (true, true, true),
    ] {
        assert!(!Outcome::default().exit(message, exit, failed).appended);
    }
    assert!(
        !Outcome {
            cancelled: true,
            ..Outcome::default()
        }
        .exit(true, true, false)
        .appended
    );
}

#[test]
fn stopping_is_shared_and_disables_future_starts() {
    let owner = Supervisor::default();
    assert!(owner.planned());
    owner.stop();
    owner.stop();
    assert!(!owner.planned());
    owner.start("unused".into(), "unused".into(), None);
    assert!(owner.0.state.lock().unwrap().active.is_none());
}

#[test]
fn shutdown_wait_is_bounded_and_does_not_clear_an_unconfirmed_job() {
    let owner = Supervisor::default();
    let signal = Arc::new(Abort::default());
    owner.0.state.lock().unwrap().active = Some(signal.clone());
    thread::scope(|scope| {
        let first = scope.spawn(|| owner.stop());
        let (abort_time, _) = signal
            .changed
            .wait_timeout_while(signal.at.lock().unwrap(), Duration::from_secs(5), |at| {
                at.is_none()
            })
            .unwrap();
        assert!(abort_time.is_some());
        drop(abort_time);
        let first_deadline = owner.0.state.lock().unwrap().stop_deadline.unwrap();
        owner.stop();
        first.join().unwrap();
        let state = owner.0.state.lock().unwrap();
        assert_eq!(state.stop_deadline, Some(first_deadline));
        assert!(state.active.is_some() && state.warned);
    });
}

// A separate Rust test process stands in for unresponsive filesystem I/O.
// Started only by the Windows comparison below. It has no product switch.
#[cfg(windows)]
#[test]
#[ignore = "subprocess fixture"]
fn wait_for_cancellation_fixture() {
    let mut control = [0];
    std::io::stdin().read_exact(&mut control).unwrap();
    assert_eq!(control[0], worker::CANCEL);
    if std::env::var_os("DSH_REPORT_TEST_STALL").is_some() {
        thread::sleep(Duration::from_secs(15));
    }
}

#[cfg(windows)]
#[test]
fn both_cooperative_and_forced_cancellation_reap_the_native_child() {
    use std::os::windows::io::{AsHandle, AsRawHandle};
    use windows_sys::Win32::Foundation::WAIT_OBJECT_0;
    use windows_sys::Win32::System::Threading::WaitForSingleObject;
    for (stall, stop) in [(false, false), (true, false), (true, true)] {
        let started = Instant::now();
        let signal = Abort::default();
        let mut handle = None;
        let outcome = collect_with(
            vec![],
            &signal,
            started,
            Duration::from_millis(1000),
            Duration::from_millis(200),
            || {
                let mut program = Command::new(std::env::current_exe()?);
                // Both the unit test and the separately packaged acceptance harness
                // can include this module under the same name.
                program.args([
                    "--exact",
                    "operation_report_job::tests::wait_for_cancellation_fixture",
                    "--ignored",
                    "--nocapture",
                ]);
                if stall {
                    program.env("DSH_REPORT_TEST_STALL", "1");
                } else {
                    program.env_remove("DSH_REPORT_TEST_STALL");
                }
                let child = ChildGuard::spawn(program)?;
                handle = Some(child.process.as_handle().try_clone_to_owned()?);
                if stop {
                    signal.request();
                }
                Ok(child)
            },
        );
        assert_eq!(
            outcome,
            Outcome {
                appended: false,
                timed_out: !stop,
                cancelled: true
            }
        );
        let handle = handle.unwrap();
        assert_eq!(
            unsafe { WaitForSingleObject(handle.as_raw_handle(), 0) },
            WAIT_OBJECT_0
        );
        assert!(started.elapsed() < Duration::from_secs(10));
    }
}

#[cfg(windows)]
#[test]
fn a_failed_termination_request_does_not_release_a_running_child() {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "--exact",
            "operation_report_job::tests::wait_for_cancellation_fixture",
            "--ignored",
            "--nocapture",
        ])
        .env_remove("DSH_REPORT_TEST_STALL");
    let mut child = ChildGuard::spawn(command).unwrap();
    let mut input = child.process.stdin.take().unwrap();
    let (attempted, wait_attempt) = mpsc::channel();
    let (finished, wait_exit) = mpsc::channel();
    let reaper = thread::spawn(move || {
        let (exit, failed) = child.terminate_and_reap(|_| {
            attempted.send(()).unwrap();
            Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "termination rejected",
            ))
        });
        finished.send((exit.success(), failed)).unwrap();
    });
    let timeout = Duration::from_secs(10);
    wait_attempt.recv_timeout(timeout).unwrap();
    assert!(matches!(
        wait_exit.try_recv(),
        Err(mpsc::TryRecvError::Empty)
    ));
    input.write_all(&[worker::CANCEL]).unwrap();
    assert_eq!(wait_exit.recv_timeout(timeout).unwrap(), (true, true));
    reaper.join().unwrap();
}

#[cfg(windows)]
pub(crate) fn packaged_job(program: &Path, report: &Path, directory: &Path) -> (bool, bool, bool) {
    let input = worker::frame(report, directory, None).unwrap();
    let result = collect(
        program,
        input,
        &Abort::default(),
        Instant::now(),
        10_000.0,
        100.0,
    )
    .unwrap();
    (result.appended, result.timed_out, result.cancelled)
}
