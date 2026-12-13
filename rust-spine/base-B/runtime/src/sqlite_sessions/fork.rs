//! Create a durable child segment that shares a prefix of its parent's history.
use super::*;
use crate::error_classes::port_errors_9433e41f428d::SessionPersistenceNotFoundError;
use rusqlite::{OptionalExtension, Row};

#[derive(Clone, Copy)]
pub struct ForkSource<'a> {
    pub session_id: &'a WireText,
    pub end_seq: u64,
    /// Original logical sequence, including the already stored prefix.
    pub events: &'a [String],
}

pub(super) struct ForkLink {
    id: WireText,
    key: String,
    end: i64,
}

#[derive(Debug)]
struct ParentRearchived;

impl std::fmt::Display for ParentRearchived {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Parent Session became cold before fork commit")
    }
}
impl std::error::Error for ParentRearchived {}

impl ForkLink {
    fn parent(&self, db: &Connection) -> Result<Metadata> {
        metadata(db, &self.key)?.ok_or_else(|| SessionPersistenceNotFoundError(&self.id).into())
    }

    pub(super) fn attachment(&self, db: &Connection) -> Result<(Option<i64>, i64)> {
        let source = self.parent(db)?;
        if self.end > source.count {
            return Err(port::fork_prefix_error(&self.key, self.end).into());
        }
        if self.end == 0 {
            return Ok((None, 0));
        }
        let header = sqlite_header(&source.text)?;
        source.check(&header)?;
        if archive::locate(db, &self.key)?.is_some() {
            return Err(ParentRearchived.into());
        }
        let tail = Segment::get(db, source.head)?;
        if self.end >= tail.base {
            if self.end - tail.base > tail.count {
                return Err(port::BAD_SEGMENT_OFFSET.into());
            }
            return Ok((Some(tail.id), self.end));
        }
        let mut query = db.prepare_cached(SqlFile::StoreForkAttachment.text()?)?;
        let (ancestor, visible) = query
            .query_row(params![tail.id, self.end], |row| {
                Ok((Segment::read(row), visible_end(row)))
            })
            .optional()?
            .ok_or(port::BAD_SEGMENT_CHAIN)?;
        let ancestor = ancestor?;
        let within = self.end - ancestor.base;
        if within < 0 || within > visible? || within > ancestor.count {
            return Err(port::BAD_SEGMENT_OFFSET.into());
        }
        Ok((Some(ancestor.id), self.end))
    }
}

fn visible_end(row: &Row<'_>) -> Result<i64> {
    super::super::count(row.get("visible_end")?)
}

impl SqliteSessions {
    pub fn create_fork(
        &self,
        header: &Header,
        inherited_count: Option<u64>,
        source: ForkSource<'_>,
    ) -> std::result::Result<SqliteSessionWriter, String> {
        self.fork(header, inherited_count, source)
            .map_err(super::super::reader_error)
    }

    fn fork(
        &self,
        header: &Header,
        inherited_count: Option<u64>,
        source: ForkSource<'_>,
    ) -> Result<SqliteSessionWriter> {
        let (head, reservation) = self.reserve_head(header, inherited_count)?;
        let parent_writer = {
            self.writers
                .lock()
                .unwrap()
                .get(source.session_id)
                .and_then(|entry| entry.as_ref())
                .and_then(|entry| entry.writer.upgrade())
        };
        if let Some(writer) = parent_writer {
            PendingSqliteSession(writer).flush()?;
        }
        let fork = ForkLink {
            id: source.session_id.clone(),
            key: String::from_utf16(&source.session_id.0)?,
            end: super::super::count(i64::try_from(source.end_seq)?)?,
        };
        let cut = usize::try_from(fork.end)?.min(source.events.len());
        let encoded = source.events[cut..]
            .iter()
            .map(|event| Encoded::read(event, self.files.encoding))
            .collect::<Result<Vec<_>>>()?;
        check_contiguous(
            &String::from_utf16(&header.id.0)?,
            fork.end,
            encoded.iter().map(|row| row.event.seq),
        )?;
        let writer = self.first_writer(&head, reservation)?;
        loop {
            match writer.core.transact(Some(&fork), |db, meta| {
                writer.core.insert(db, meta, &encoded)
            }) {
                Err(error) if error.is::<ParentRearchived>() => self.warm_fork_parent(&fork)?,
                Err(error) => return Err(error),
                Ok(()) => return Ok(writer),
            }
        }
    }

    fn warm_fork_parent(&self, fork: &ForkLink) -> Result<()> {
        let Some(mut db) = self.open()? else {
            return Err(SessionPersistenceNotFoundError(&fork.id).into());
        };
        let meta = fork.parent(&db)?;
        if let Some(locator) = archive::locate(&db, &fork.key)? {
            let header = sqlite_header(&meta.text)?;
            meta.check(&header)?;
            self.warm(&mut db, &header, &meta, locator)?;
        }
        Ok(())
    }
}
