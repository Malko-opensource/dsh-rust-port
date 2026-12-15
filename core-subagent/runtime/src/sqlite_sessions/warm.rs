use super::{archive, derived, Metadata, Result, SqliteSessions};
use crate::{
    session_files::Header,
    session_history::Snapshot,
    session_lease::{LeaseError, StoreWriteLease},
    session_sql::{SqlFile, ARCHIVE_INTERVAL_MS, BUSY_TIMEOUT_MS, WARM_RETRY_MS},
};
use rusqlite::{params, Connection, TransactionBehavior};
use std::{
    fs, io, thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub(super) fn now() -> Result<i64> {
    Ok(i64::try_from(
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis(),
    )?)
}

impl SqliteSessions {
    pub(super) fn touch(&self, db: &Connection, id: &str) -> Result<()> {
        if self.touch_enabled {
            let _writing = self.maintenance.write();
            let now = now()?;
            if let Err(e) = db.execute(
                SqlFile::ColdTouch.text()?,
                params![now, id, now - ARCHIVE_INTERVAL_MS as i64],
            ) {
                if super::derived::busy(&e) {
                    eprintln!("SQLite Session archive maintenance failed: {e}");
                } else {
                    return Err(e.into());
                }
            }
        }
        Ok(())
    }
    pub(super) fn warm(
        &self,
        db: &mut Connection,
        header: &Header,
        meta: &Metadata,
        locator: archive::Locator,
    ) -> Result<Option<Snapshot>> {
        let directory = self.database.with_extension("sqlite.cold");
        let same = |db: &Connection| -> Result<bool> {
            Ok(archive::locate(db, &meta.id)?.as_ref() == Some(&locator))
        };
        let (snapshot, events) =
            match locator.read(&directory, header, meta.cut as u64, meta.count as u64) {
                Ok(data) => data,
                Err(_) if !same(db)? => return Ok(None),
                Err(e) => return Err(e),
            };
        let encoded = events
            .iter()
            .map(|e| e.payload(self.files.encoding))
            .collect::<Result<Vec<_>>>()?;
        let deadline = Instant::now() + Duration::from_millis(BUSY_TIMEOUT_MS);
        let mut lease = loop {
            if !same(db)? {
                return Ok(None);
            }
            match StoreWriteLease::acquire(&self.database, &self.files.root, header) {
                Ok(lease) => break lease,
                Err(LeaseError::Owned(_)) if Instant::now() < deadline => {
                    thread::sleep(Duration::from_millis(WARM_RETRY_MS))
                }
                Err(LeaseError::Owned(_)) => {
                    return Err("Cold Session is locked by another opener".into())
                }
                Err(e) => return Err(e.into()),
            }
        };
        let _writing = self.maintenance.write();
        let result = (|| -> Result<bool> {
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            if !same(&tx)? {
                return Ok(false);
            }
            {
                let mut restore = tx.prepare_cached(SqlFile::ColdRestore.text()?)?;
                for (e, (codec, data)) in events.iter().zip(encoded) {
                    let n = restore.execute(params![
                        codec,
                        data,
                        locator.segment,
                        e.seq,
                        e.name,
                        e.time,
                        e.surface,
                        e.sources,
                        e.ignorable
                    ])?;
                    if n != 1 {
                        return Err("Cold Segment is incomplete".into());
                    }
                    derived::restored(&tx, locator.segment, e)?;
                }
            }
            tx.execute(SqlFile::ColdForget.text()?, [locator.segment])?;
            let stamp = now()?;
            tx.execute(SqlFile::ColdTouch.text()?, params![stamp, meta.id, stamp])?;
            tx.commit()?;
            let file = directory.join(format!("{}.jsonl.zst", locator.uuid));
            if let Err(e) = fs::remove_file(file) {
                if e.kind() != io::ErrorKind::NotFound {
                    eprintln!("SQLite Session archive maintenance failed: {e}");
                }
            }
            Ok(true)
        })();
        let released = lease.release();
        match (result, released) {
            (Ok(true), Ok(())) => Ok(Some(snapshot)),
            (Ok(false), Ok(())) => Ok(None),
            (Err(e), Ok(())) => Err(e),
            (Ok(_), Err(e)) => Err(e.into()),
            (Err(e), Err(cleanup)) => {
                Err(format!("Cold Session restore and lease release failed: {e}; {cleanup}").into())
            }
        }
    }
}
