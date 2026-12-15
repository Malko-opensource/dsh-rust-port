use super::super::tests::{limits, line};
use super::*;
use std::{
    cell::{Cell, RefCell},
    fs,
    io::Write,
};

#[test]
fn retry_schedule_stops_for_permanent_failure_and_cancellation_before_next_open() {
    let attempts = Cell::new(0);
    let delays = RefCell::new(Vec::new());
    let denied = || {
        attempts.set(attempts.get() + 1);
        Err::<(), _>(io::Error::from(io::ErrorKind::PermissionDenied))
    };
    assert!(retry(
        denied,
        |_| true,
        |ms| delays.borrow_mut().push(ms.as_millis()),
        &|| false
    )
    .is_err());
    assert_eq!(attempts.get(), 5);
    assert_eq!(*delays.borrow(), [10, 20, 40, 40]);
    for already in [false, true] {
        attempts.set(0);
        let aborted = Cell::new(already);
        assert!(retry(denied, |_| true, |_| aborted.set(true), &|| aborted.get()).is_err());
        assert_eq!(attempts.get(), 1);
    }
    attempts.set(0);
    assert!(retry(denied, |_| false, |_| panic!(), &|| false).is_err());
    assert_eq!(attempts.get(), 1);
    let opened = retry(
        || {
            if attempts.replace(2) == 1 {
                Err(io::Error::other("busy"))
            } else {
                Ok(17)
            }
        },
        |_| true,
        |_| (),
        &|| false,
    )
    .unwrap();
    assert_eq!(opened, 17);
}

#[test]
fn rotating_open_handle_preserves_identity_across_append_rename_replacement_and_absence() {
    for replacement in [false, true] {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let current = dir.join(contract::SEGMENTS[0]);
        let prev = dir.join(contract::SEGMENTS[1]);
        fs::write(&current, line("1")).unwrap();
        let h = read_with(dir, &limits(), &|| false, |path| {
            if path == prev {
                fs::OpenOptions::new()
                    .append(true)
                    .open(&current)?
                    .write_all(line("2").as_bytes())?;
                fs::rename(&current, &prev)?;
                if replacement {
                    fs::write(&current, line("3"))?;
                }
            }
            open_segment(path)
        })
        .unwrap();
        assert_eq!(h.records.len(), 1);
        assert_eq!(h.records[0].operation.target.as_ref().unwrap().0, vec![49]);
        assert_eq!(h.facts.bytes_read, line("1").len() as u64);
        assert_eq!(h.facts.files_read, 1);
        assert!(h.facts.truncated);
        assert_eq!(h.facts.unavailable_files, 0);
    }
}

#[test]
fn exact_adjacent_64_bit_ids_are_distinct_but_the_same_opened_file_is_skipped() {
    let id = (1u64 << 58) + 1000;
    assert_eq!(id as f64, (id + 1) as f64);
    let mut result = History::default();
    let mut last = None;
    for ino in [id, id + 1, id + 1] {
        let row = line("x");
        let read = |out: &mut [u8], _: u64| {
            out.copy_from_slice(row.as_bytes());
            Ok(row.len())
        };
        collect_tail(
            row.len() as u64,
            (0, ino),
            read,
            &mut result,
            &mut last,
            &limits(),
            &|| false,
        )
        .unwrap();
    }
    assert_eq!(result.records.len(), 2);
    assert_eq!(result.facts.files_read, 2);
    assert!(result.facts.truncated);
}

#[test]
fn eof_between_stat_and_read_reports_truncation_without_recording_an_empty_identity() {
    let mut h = History::default();
    let mut last = None;
    collect_tail(
        4,
        (1, 7),
        |_, _| Ok(0),
        &mut h,
        &mut last,
        &limits(),
        &|| false,
    )
    .unwrap();
    assert!(h.facts.truncated);
    assert_eq!(h.facts.files_read, 0);
    assert_eq!(last, None);
    let row = line("older");
    let read = |out: &mut [u8], _: u64| {
        out.copy_from_slice(row.as_bytes());
        Ok(row.len())
    };
    collect_tail(
        row.len() as u64,
        (1, 7),
        read,
        &mut h,
        &mut last,
        &limits(),
        &|| false,
    )
    .unwrap();
    assert_eq!(h.records.len(), 1);
    assert_eq!(h.facts.files_read, 1);
}

#[test]
fn accounts_for_issued_read_before_cancellation_and_prior_bytes_before_a_read_error() {
    let mut h = History::default();
    let mut last = None;
    let aborted = Cell::new(false);
    let read = |_: &mut [u8], _: u64| {
        assert!(!aborted.replace(true));
        Ok(1)
    };
    let n = collect_tail(40_000, (0, 1), read, &mut h, &mut last, &limits(), &|| {
        aborted.get()
    })
    .unwrap();
    assert!(n == Next::Stop);
    assert_eq!(
        (h.facts.bytes_read, h.facts.files_read, last),
        (1, 1, Some((0, 1)))
    );
    assert!(h.records.is_empty() && !h.facts.truncated);
    let fail = |out: &mut [u8], pos: u64| {
        if pos == 0 {
            Ok(out.len())
        } else {
            Err(io::Error::other("bad read"))
        }
    };
    assert!(
        collect_tail(40_000, (0, 2), fail, &mut h, &mut last, &limits(), &|| {
            false
        })
        .is_err()
    );
    assert_eq!(h.facts.bytes_read, contract::READ_CHUNK as u64 + 1);
    assert_eq!(h.facts.files_read, 1);
}

#[cfg(windows)]
#[test]
fn real_exclusive_win32_handle_is_unavailable_after_retries_and_during_cancelled_retry() {
    use std::os::windows::fs::OpenOptionsExt;
    use std::sync::atomic::{AtomicBool, Ordering};
    let tmp = tempfile::tempdir().unwrap();
    let name = tmp.path().join(contract::SEGMENTS[0]);
    fs::write(&name, line("new")).unwrap();
    fs::write(tmp.path().join(contract::SEGMENTS[1]), line("old")).unwrap();
    let exclusive = File::options()
        .read(true)
        .share_mode(0)
        .open(&name)
        .unwrap();
    // Some hosts do not enforce a zero share mode against a second open from
    // the same process (the GitHub Windows runner opened the held segment;
    // CI 49476359561). There is nothing unavailable to observe then.
    if open_segment(&name).is_ok() {
        eprintln!("skipped: this host does not enforce the zero share mode");
        return;
    }
    let h = read_operation_history(tmp.path(), &limits(), &|| false).unwrap();
    assert_eq!((h.records.len(), h.facts.unavailable_files), (1, 1));
    let aborted = AtomicBool::new(false);
    let result = read_with(
        tmp.path(),
        &limits(),
        &|| aborted.load(Ordering::Acquire),
        |path| {
            let result = open_segment(path);
            if result.is_err() {
                aborted.store(true, Ordering::Release);
            }
            result
        },
    )
    .unwrap();
    assert!(result.facts.cancelled);
    assert_eq!(result.facts.unavailable_files, 1);
    drop(exclusive);
    assert_eq!(
        read_operation_history(tmp.path(), &limits(), &|| false)
            .unwrap()
            .records
            .len(),
        2
    );
}

#[test]
fn alias_to_opened_regular_file_is_deduplicated_without_reopening_a_path_for_stat() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let original = dir.join(contract::SEGMENTS[0]);
    fs::write(&original, line("x")).unwrap();
    fs::hard_link(&original, dir.join(contract::SEGMENTS[1])).unwrap();
    let h = read_operation_history(dir, &limits(), &|| false).unwrap();
    assert_eq!((h.records.len(), h.facts.files_read), (1, 1));
    assert!(h.facts.truncated);
    #[cfg(unix)]
    {
        fs::remove_file(&original).unwrap();
        std::os::unix::fs::symlink(dir.join(contract::SEGMENTS[1]), original).unwrap();
        let h = read_operation_history(dir, &limits(), &|| false).unwrap();
        assert_eq!((h.records.len(), h.facts.files_read), (1, 1));
        assert!(h.facts.truncated);
    }
}
