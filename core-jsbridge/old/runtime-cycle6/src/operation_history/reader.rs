use super::{contract, parse_plugin_operation_record, safe_integer, History, HistoryLimits};
use crate::errno_predicates::port_operation_history_17f8f5a6f24b::io_at_7458 as segment_is_unavailable;
use crate::file_version::{close_file, FileVersion};
use std::{fs::File, io, path::Path, thread, time::Duration};

#[cfg(windows)]
fn transient(error: &io::Error) -> bool {
    contract::TRANSIENT_ERRORS.contains(&crate::atomic_write::node_error(error))
}
#[cfg(not(windows))]
fn transient(_: &io::Error) -> bool {
    false
}

fn open_segment(path: &Path) -> io::Result<File> {
    let mut opts = File::options();
    opts.read(true);
    // Node opens the segment by name then stats that same handle. A symlink to
    // a regular file is accepted. Backups and rotations never require enumeration.
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        opts.custom_flags(windows_sys::Win32::Storage::FileSystem::FILE_FLAG_BACKUP_SEMANTICS);
    }
    opts.open(path)
}

fn retry<T>(
    mut open: impl FnMut() -> io::Result<T>,
    transient: impl Fn(&io::Error) -> bool,
    wait: impl Fn(Duration),
    cancelled: &dyn Fn() -> bool,
) -> io::Result<T> {
    let mut delay = contract::RETRY_INITIAL_MS;
    for attempt in 0.. {
        match open() {
            Err(error) if transient(&error) && attempt < contract::RETRY_LIMIT && !cancelled() => {
                wait(Duration::from_millis(delay));
                if cancelled() {
                    return Err(error);
                }
                delay = (delay * 2).min(contract::RETRY_MAX_MS);
            }
            result => return result,
        }
    }
    unreachable!()
}

fn parse_tail(
    result: &mut History,
    buffer: &[u8],
    read_start: u64,
    limits: &HistoryLimits,
    cancelled: &dyn Fn() -> bool,
) {
    if buffer.is_empty() {
        return;
    }
    let mut end = buffer.iter().rposition(|b| *b == b'\n');
    result.facts.truncated |= end != Some(buffer.len() - 1);
    while let Some(line_end) = end {
        if result.records.len() as f64 >= limits.records || cancelled() {
            break;
        }
        thread::yield_now();
        if cancelled() {
            break;
        }
        let previous = buffer[..line_end].iter().rposition(|b| *b == b'\n');
        if previous.is_none() && read_start > 0 {
            break;
        }
        let line = &buffer[previous.map_or(0, |i| i + 1)..line_end];
        if line.len() as f64 > limits.record_bytes {
            result.facts.invalid_records += 1;
        } else if !line.is_empty() {
            match parse_plugin_operation_record(line) {
                Some(record) => result.records.push(record),
                None => result.facts.invalid_records += 1,
            }
        }
        end = previous;
    }
    result.facts.truncated |= end.is_some();
}

#[derive(PartialEq, Eq)]
enum Next {
    Continue,
    Stop,
}

fn collect_segment(
    file: &File,
    result: &mut History,
    last: &mut Option<(u64, u64)>,
    limits: &HistoryLimits,
    cancelled: &dyn Fn() -> bool,
) -> io::Result<Next> {
    if cancelled() {
        return Ok(Next::Stop);
    }
    let stat = FileVersion::from_file(file)?;
    if cancelled() {
        return Ok(Next::Stop);
    }
    let Some(stat) = stat else {
        result.facts.unavailable_files += 1;
        return Ok(Next::Continue);
    };
    let read_at = |chunk: &mut [u8], position: u64| {
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileExt;
            file.read_at(chunk, position)
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::FileExt;
            file.seek_read(chunk, position)
        }
    };
    collect_tail(
        stat.size,
        stat.identity(),
        read_at,
        result,
        last,
        limits,
        cancelled,
    )
}

fn collect_tail(
    size: u64,
    id: (u64, u64),
    mut read_at: impl FnMut(&mut [u8], u64) -> io::Result<usize>,
    result: &mut History,
    last: &mut Option<(u64, u64)>,
    limits: &HistoryLimits,
    cancelled: &dyn Fn() -> bool,
) -> io::Result<Next> {
    if *last == Some(id) {
        result.facts.truncated = true;
        return Ok(Next::Continue);
    }
    if size > 0
        && (result.facts.bytes_read as f64 >= limits.bytes
            || result.records.len() as f64 >= limits.records)
    {
        result.facts.truncated = true;
        return Ok(Next::Stop);
    }
    // Node converts bigint size to Number, but keeps file identity as two exact bigints.
    let size = size as f64;
    let len = size.min(limits.bytes - result.facts.bytes_read as f64);
    let start = (size - len) as u64;
    let length = usize::try_from(len as u64).map_err(io::Error::other)?;
    let mut tail = Vec::new();
    tail.try_reserve_exact(length).map_err(io::Error::other)?;
    let mut chunk = [0; contract::READ_CHUNK];
    while tail.len() < length && !cancelled() {
        // Each read is issued against its snapshot offset, even after a writer truncates or renames.
        let position = (start as f64 + tail.len() as f64) as u64;
        let n = read_at(
            &mut chunk[..(length - tail.len()).min(contract::READ_CHUNK)],
            position,
        )?;
        result.facts.bytes_read += n as u64;
        if n == 0 {
            break;
        }
        tail.extend_from_slice(&chunk[..n]);
    }
    if !tail.is_empty() {
        result.facts.files_read += 1;
        *last = Some(id);
    }
    if cancelled() {
        return Ok(Next::Stop);
    }
    result.facts.truncated |= start > 0 || tail.len() < length;
    parse_tail(result, &tail, start, limits, cancelled);
    Ok(Next::Continue)
}

pub fn read_operation_history(
    directory: &Path,
    limits: &HistoryLimits,
    cancelled: &dyn Fn() -> bool,
) -> Result<History, &'static str> {
    read_with(directory, limits, cancelled, open_segment)
}

fn read_with(
    directory: &Path,
    limits: &HistoryLimits,
    cancelled: &dyn Fn() -> bool,
    mut open: impl FnMut(&Path) -> io::Result<File>,
) -> Result<History, &'static str> {
    if ![limits.bytes, limits.record_bytes, limits.records]
        .iter()
        .all(|&n| n > 0.0 && safe_integer(n))
    {
        return Err(contract::INVALID_LIMITS);
    }
    thread::yield_now();
    let mut history = History::default();
    let mut identity = None;
    for name in contract::SEGMENTS {
        if cancelled() {
            break;
        }
        let path = directory.join(name);
        let outcome = retry(|| open(&path), transient, thread::sleep, cancelled).and_then(|file| {
            let outcome = collect_segment(&file, &mut history, &mut identity, limits, cancelled);
            let closed = close_file(file);
            match (outcome, closed) {
                // JavaScript's SuppressedError (both failed) has no ENOENT code.
                (Err(_), Err(_)) => Err(io::Error::other("read and close failed")),
                (outcome, Ok(())) => outcome,
                (_, Err(error)) => Err(error),
            }
        });
        match outcome {
            Ok(Next::Stop) => break,
            Err(error) if segment_is_unavailable(&error) => history.facts.unavailable_files += 1,
            _ => (),
        }
    }
    history.facts.cancelled = cancelled();
    Ok(history)
}

#[cfg(test)]
#[path = "reader_tests.rs"]
mod tests;
