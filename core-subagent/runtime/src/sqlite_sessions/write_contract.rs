// Generated from the pinned SQLite append and storage contracts.
pub(super) const UNKNOWN_COMMIT: &str = "SQLite transaction outcome is unknown; Segment storage is unusable until the session persistence plugin restarts";
pub(super) const PUBLICATION: &str = "Session history committed, but routing publication failed; close and reopen the Session";

pub(super) const BAD_SEGMENT_CHAIN: &str = "Invalid Session segment chain";
pub(super) const BAD_SEGMENT_OFFSET: &str = "Invalid segment offset";

pub(super) fn fork_prefix_error(parent: &str, end: i64) -> String {
    format!("{}{parent}{}{end}{}", "Parent Session \"", "\" is not persisted through ", " events")
}

pub(super) fn check_inherited(seeded: bool, count: Option<u64>) -> super::Result<i64> {
    if seeded && count.is_none() {
        return Err("seeded session header requires an inherited event count".into());
    }
    let count = count.unwrap_or(0);
    if !seeded && count != 0 {
        return Err("unseeded session header inherited event count must be 0".into());
    }
    super::super::count(i64::try_from(count)?)
}

pub(super) fn commit_group_count(batches: impl Iterator<Item = usize>) -> usize {
    let (mut events, mut count) = (0usize, 0);
    for size in batches {
        let next = events.saturating_add(size);
        if count > 0 && next > 1024 {
            break;
        }
        events = next;
        count += 1;
    }
    count
}

pub(super) fn check_contiguous(
    id: &str, cursor: i64, sequences: impl Iterator<Item = i64>,
) -> super::Result<()> {
    for (index, seq) in sequences.enumerate() {
        let expected = cursor.checked_add(index as i64).ok_or("event sequence overflow")?;
        if seq != expected {
            return Err(format!("append seq mismatch for \"{id}\": expected {expected} at index {index}, got {seq}").into());
        }
    }
    Ok(())
}
