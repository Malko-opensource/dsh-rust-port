//! Stored Schedule tasks and delivery activity.
mod management;
mod delivery;
mod destination;
mod driver;
pub use delivery::{RunError, RunReply};
pub use driver::ScheduleDriver;
pub use management::{ScheduleTargets, LiveDepth};
use crate::{
    desktop_tasks::{ActivityResult, SessionActivities},
    live_agents::AcknowledgedReminder,
    projection_cache::DomainStorage,
    schedule_calendar::{canonical_zone, WallClockRule},
    schedule_cron::{CronError, CronRule},
    schedule_rrule::{RRule, RRuleError},
    schedule_rules::InputError,
    schedule_time::{every_occurrence, Destination, Occurrence, ScheduleInstant, TaskTiming},
    sqlite_storage::{Database, StorageError, Unit},
    wire::{MaybeMissing, WireNumber, WireText},
    wire_records::port_types_dc26c652f488::{
        N_21_T_ScheduleEditRequest_V1,
        N_24_T_ScheduleNotFoundResult_f_code,
        N_29_T_ScheduleDeliveryHistoryMiss_f_code,
        T_DeliveryRetentionBounds, T_ScheduleCatalogEntry, T_ScheduleConflictResult,
        T_ScheduleDeliveryHistoryMiss,
        T_ScheduleDeliveryHistoryPage, T_ScheduleDeliveryHistoryRequest, T_ScheduleDeliveryRecord,
        T_ScheduleListRequest, T_ScheduleListResult, T_ScheduleNotFoundResult,
        T_ScheduleRecord, T_ScheduleViewRequest,
    },
};
use indexmap::IndexMap;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::value::RawValue;
use std::{
    fs,
    io::{self, ErrorKind, Write},
    path::{Path, PathBuf},
    sync::Arc,
};

pub(crate) const DOMAIN: &str = "schedule";
const VERSION: i64 = 2;
const COMPATIBLE: &[i64] = &[1];
const TABLE: &str = "tasks";

pub(crate) fn open_sqlite_unit(db: &Database) -> Result<Unit, StorageError> {
    db.open_unit(DOMAIN, VERSION, COMPATIBLE, &[TABLE], false)
}

#[derive(Clone)]
enum Backend {
    Json(PathBuf),
    Sqlite(Unit),
}

pub struct ScheduleActivity {
    backend: Backend,
    config: ScheduleConfig,
    mutations: tokio::sync::Mutex<()>,
    deliveries: tokio::sync::Mutex<delivery::Executions>,
    /// The management clock (`Date.now()`); the system clock when unset.
    clock: Option<Arc<dyn Fn() -> i64 + Send + Sync>>,
}
type Tasks = IndexMap<String, Box<RawValue>>;
type Fields = IndexMap<String, Box<RawValue>>;

#[derive(Deserialize, Serialize)]
struct UnitStamp {
    name: String,
    version: f64,
}

#[derive(Deserialize, Serialize)]
struct Document {
    unit: UnitStamp,
    tables: Fields,
    #[serde(default)]
    global: Option<Box<RawValue>>,
}

/// The parts of a deleted task its change notices name.
pub struct RemovedTask {
    pub involved_session_ids: Vec<WireText>,
    pub title: WireText,
}

pub struct DeliveryCandidate {
    key: String,
    raw: Box<RawValue>,
    timing: TaskTiming,
}

impl DeliveryCandidate {
    pub fn timing(&self) -> &TaskTiming {
        &self.timing
    }

    pub fn occurrence(&self, now: ScheduleInstant) -> Result<Option<Occurrence>, String> {
        let scheduled = self.timing.scheduled_at;
        if now < scheduled || !self.timing.active {
            return Ok(None);
        }
        let task: Fields = serde_json::from_str(self.raw.get()).map_err(|error| error.to_string())?;
        let record = field::<T_ScheduleRecord>(&task, "record")?.ok_or("Schedule record missing")?;
        let resolve = |rule: Result<WallClockRule, _>| {
            rule.map_err(|error| format!("Invalid Schedule calendar rule: {error:?}"))
                .map(|rule| rule.resolve(scheduled, now))
        };
        match record {
            T_ScheduleRecord::V0(_) | T_ScheduleRecord::V1(_) => {
                Ok(Some(Occurrence { due: scheduled, next: None }))
            }
            T_ScheduleRecord::V2(every) => {
                every_occurrence(scheduled, every.f_everySeconds.get() as u64, now).map(Some)
            }
            T_ScheduleRecord::V3(daily) => resolve(WallClockRule::daily(
                &String::from_utf16_lossy(&daily.f_time.0),
                &String::from_utf16_lossy(&daily.f_timeZone.0),
            )),
            T_ScheduleRecord::V4(weekly) => {
                let days: Vec<_> = weekly.f_weekdays.iter().map(|day| day.get() as u8).collect();
                resolve(WallClockRule::weekly(
                    &String::from_utf16_lossy(&weekly.f_time.0),
                    &String::from_utf16_lossy(&weekly.f_timeZone.0),
                    &days,
                ))
            }
            T_ScheduleRecord::V5(cron) => {
                stored_cron(&cron.f_expression, &cron.f_timeZone).map(|rule| rule.resolve(scheduled, now))
            }
            T_ScheduleRecord::V6(recurrence) => {
                stored_rrule(&recurrence.f_rrule).map(|rule| rule.resolve(scheduled, now))
            }
        }
    }
}

pub enum DeliveryKind {
    Manual(ScheduleInstant),
    Timed(Occurrence),
}

#[derive(Clone, Copy)]
pub struct RetentionBounds {
    days: i64,
    records: usize,
}

impl RetentionBounds {
    pub fn new(days: i64, records: usize) -> Result<Self, String> {
        if !(1..=3650).contains(&days) || !(1..=10_000).contains(&records) {
            return Err("Schedule delivery retention is outside the configured bounds".into());
        }
        Ok(Self { days, records })
    }
}

pub(crate) struct ScheduleConfig {
    retention: RetentionBounds,
    new_session_interval_ms: i64,
}

impl Default for ScheduleConfig {
    fn default() -> Self {
        Self {
            retention: RetentionBounds {
                days: 30,
                records: 200,
            },
            new_session_interval_ms: 60_000,
        }
    }
}

impl ScheduleConfig {
    pub(crate) fn from_profile(config: &serde_json::Value) -> Result<Self, String> {
        if config.is_null() {
            return Ok(Self::default());
        }
        let config = config
            .as_object()
            .ok_or("Schedule config must be an object")?;
        let count = |key: &str, default| {
            config.get(key).map_or(Ok(default), |value| {
                value
                    .as_f64()
                    .and_then(crate::session_files::format_count)
                    .ok_or_else(|| format!("Schedule config {key} must be a safe integer"))
            })
        };
        let interval = count("newSessionIntervalSeconds", 60)?;
        if !(60..=604_800).contains(&interval) {
            return Err(
                "Schedule config newSessionIntervalSeconds is outside the accepted range".into(),
            );
        }
        Ok(Self {
            retention: RetentionBounds::new(
                count("deliveryHistoryDays", 30)? as i64,
                count("deliveryHistoryRecords", 200)? as usize,
            )?,
            new_session_interval_ms: interval as i64 * 1000,
        })
    }
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum HistoryReply {
    Page(T_ScheduleDeliveryHistoryPage),
    Miss(T_ScheduleDeliveryHistoryMiss),
}

#[derive(Debug)]
pub enum HistoryError {
    InvalidLimit,
    Storage(String),
}

#[derive(Debug)]
pub enum CatalogError {
    InvalidBounds,
    Storage(String),
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum ViewReply {
    Entry(T_ScheduleCatalogEntry),
    Miss(T_ScheduleNotFoundResult),
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum UpdateReply {
    Entry(T_ScheduleCatalogEntry),
    Miss(T_ScheduleNotFoundResult),
    Conflict(T_ScheduleConflictResult),
}

#[derive(Debug)]
pub enum UpdateError {
    Input(InputError),
    Storage(String),
}

struct CatalogRow {
    entry: T_ScheduleCatalogEntry,
    id: String,
    active: bool,
    scheduled_at: ScheduleInstant,
    recent: ScheduleInstant,
}

impl ScheduleActivity {
    pub async fn delete_inactive(&self) -> Result<usize, String> {
        let _transaction = self.mutations.lock().await;
        let backend = self.backend.clone();
        tokio::task::spawn_blocking(move || {
            backend.delete_matching(|key, raw| {
                decode_timing(key, raw)?;
                let fields: Fields =
                    serde_json::from_str(raw.get()).map_err(|error| error.to_string())?;
                Ok(matches!(
                    field::<Status>(&fields, "status")?,
                    Some(Status::Ended | Status::Inactive)
                ))
            })
        })
        .await
        .map_err(|error| error.to_string())?
    }

    pub async fn delete(
        &self,
        request: N_21_T_ScheduleEditRequest_V1,
    ) -> Result<serde_json::Value, String> {
        self.delete_returning(request, None).await.map(|(reply, _)| reply)
    }

    /// [`Self::delete`] and the removed task's `{ involvedSessionIds, title }`
    /// (`None` unless a task was removed), for its change notices.
    pub async fn delete_returning(
        &self,
        request: N_21_T_ScheduleEditRequest_V1,
        cancelled: Option<&tokio::sync::watch::Receiver<bool>>,
    ) -> Result<(serde_json::Value, Option<RemovedTask>), String> {
        let _transaction = self.mutations.lock().await;
        // Cancellation is checked after the FIFO wait, before the write.
        if cancelled.is_some_and(|signal| *signal.borrow()) {
            return Err("This operation was aborted".into());
        }
        let backend = self.backend.clone();
        tokio::task::spawn_blocking(move || {
            let mut conflict = false;
            let mut removed_task = None;
            let removed = backend.delete_matching(|key, raw| {
                if key.encode_utf16().ne(request.f_id.value().0.iter().copied()) {
                    return Ok(false);
                }
                let (timing, _) = decode_task(key, raw)?;
                let fields: Fields =
                    serde_json::from_str(raw.get()).map_err(|error| error.to_string())?;
                if !request.f_expectedUpdatedAt.is_missing() {
                    conflict = !revision_matches(&fields, &request.f_expectedUpdatedAt)?;
                }
                if !conflict {
                    let record: Fields = field(&fields, "record")?.ok_or("Schedule task is missing its record")?;
                    removed_task = Some(RemovedTask {
                        involved_session_ids: field::<Vec<WireText>>(&fields, "involvedSessionIds")?
                            .unwrap_or_else(|| timing.destination.session_id().into_iter().cloned().collect()),
                        title: field(&record, "title")?.ok_or("Schedule record is missing its title")?,
                    });
                }
                Ok(!conflict)
            })?;
            let id = request.f_id;
            Ok(if removed > 0 {
                (serde_json::json!({ "id": id, "deleted": true }), removed_task)
            } else if conflict {
                (serde_json::json!({ "id": id, "code": "schedule_conflict" }), None)
            } else {
                (serde_json::json!({ "id": id, "code": "schedule_not_found" }), None)
            })
        })
        .await
        .map_err(|error| error.to_string())?
    }

    pub(crate) fn from_storage(
        storage: DomainStorage,
        config: ScheduleConfig,
    ) -> Result<Self, String> {
        let backend = match storage {
            DomainStorage::Json(root) => Backend::Json(root.join("schedule.json")),
            DomainStorage::MountedSqlite(unit) => Backend::Sqlite(unit),
            DomainStorage::Sqlite(_) => {
                return Err("Schedule storage requires a mounted SQLite unit".into())
            }
        };
        let activity = Self {
            backend,
            config,
            mutations: Default::default(),
            deliveries: Default::default(),
            clock: None,
        };
        let ready = (|| {
            for (key, raw) in activity.backend.load()? {
                decode_timing(&key, &raw)?;
            }
            Ok::<_, String>(())
        })();
        if let Err(error) = ready {
            if let Err(close_error) = activity.close() {
                eprintln!("Schedule storage cleanup failed: {close_error}");
            }
            return Err(error);
        }
        Ok(activity)
    }

    /// Read management times (creation, revision, catalog evaluation) from
    /// `clock` instead of the system clock.
    pub fn with_clock(mut self, clock: Arc<dyn Fn() -> i64 + Send + Sync>) -> Self {
        self.clock = Some(clock);
        self
    }

    /// The management clock in epoch milliseconds.
    pub(crate) fn now_ms(&self) -> i64 {
        self.clock
            .as_ref()
            .map_or_else(|| chrono::Utc::now().timestamp_millis(), |clock| clock())
    }

    pub fn close(&self) -> Result<(), String> {
        match &self.backend {
            Backend::Json(_) => Ok(()),
            Backend::Sqlite(unit) => unit.close().map_err(|error| error.to_string()),
        }
    }

    pub async fn timing_snapshot(&self) -> Result<Vec<TaskTiming>, String> {
        let storage = self.backend.clone();
        tokio::task::spawn_blocking(move || {
            storage
                .load()?
                .into_iter()
                .map(|(key, row)| decode_timing(&key, &row))
                .collect()
        })
        .await
        .map_err(|error| error.to_string())?
    }

    pub async fn delivery_candidate(
        &self,
        key: String,
    ) -> Result<Option<DeliveryCandidate>, String> {
        let storage = self.backend.clone();
        tokio::task::spawn_blocking(move || {
            let Some(raw) = storage.load()?.shift_remove(&key) else {
                return Ok(None);
            };
            let timing = decode_timing(&key, &raw)?;
            Ok(Some(DeliveryCandidate { key, raw, timing }))
        })
        .await
        .map_err(|error| error.to_string())?
    }

    async fn delivery_candidates(&self) -> Result<Vec<DeliveryCandidate>, String> {
        let storage = self.backend.clone();
        tokio::task::spawn_blocking(move || {
            storage.load()?.into_iter().map(|(key, raw)| {
                let timing = decode_timing(&key, &raw)?;
                Ok(DeliveryCandidate { key, raw, timing })
            }).collect()
        }).await.map_err(|error| error.to_string())?
    }

    /// The Session acknowledgment is obtained before the versioned task write.
    pub async fn commit_delivery(
        &self,
        candidate: DeliveryCandidate,
        acknowledged: &AcknowledgedReminder,
        kind: DeliveryKind,
    ) -> Result<(), String> {
        let updated = prepare_delivery(&candidate, acknowledged, kind, self.config.retention)?;
        let storage = self.backend.clone();
        tokio::task::spawn_blocking(move || {
            if !storage.replace_if(&candidate.key, &candidate.raw, &updated)? {
                return Err("Schedule task changed before delivery could be recorded".into());
            }
            Ok(())
        })
        .await
        .map_err(|error| error.to_string())?
    }

    /// Read retained receipts directly from their domain, without opening a target Session.
    pub async fn history(
        &self,
        request: T_ScheduleDeliveryHistoryRequest,
    ) -> Result<HistoryReply, HistoryError> {
        let limit = crate::session_files::format_count(request.f_limit.get())
            .filter(|limit| (1..=100).contains(limit))
            .ok_or(HistoryError::InvalidLimit)? as usize;
        let backend = self.backend.clone();
        let retention = self.config.retention;
        tokio::task::spawn_blocking(move || {
            let raw = match String::from_utf16(&request.f_id.value().0) {
                Ok(key) => backend.load()?.shift_remove(&key).map(|raw| (key, raw)),
                Err(_) => None,
            };
            let Some((key, raw)) = raw else {
                return Ok(HistoryReply::Miss(T_ScheduleDeliveryHistoryMiss {
                    f_id: request.f_id,
                    f_code: N_29_T_ScheduleDeliveryHistoryMiss_f_code::V0,
                }));
            };
            let (_, metadata) = decode_task(&key, &raw)?;
            Ok(history_page(metadata.history, request, limit, retention))
        })
        .await
        .map_err(|error| HistoryError::Storage(error.to_string()))?
        .map_err(HistoryError::Storage)
    }

    async fn catalog_rows(&self) -> Result<Vec<CatalogRow>, CatalogError> {
        let backend = self.backend.clone();
        let interval = self.config.new_session_interval_ms;
        let now = self.now_ms();
        tokio::task::spawn_blocking(move || {
            let mut rows = backend
                .load()?
                .into_iter()
                .map(|(key, raw)| catalog_row(&key, &raw, now, interval))
                .collect::<Result<Vec<_>, String>>()?;
            let collation = crate::js_text::collator(&crate::js_text::host_locale())?;
            rows.sort_by(|left, right| {
                right
                    .active
                    .cmp(&left.active)
                    .then_with(|| {
                        if left.active {
                            left.scheduled_at.cmp(&right.scheduled_at)
                        } else {
                            right.recent.cmp(&left.recent)
                        }
                    })
                    .then_with(|| collation.compare(&left.id, &right.id))
            });
            Ok(rows)
        })
        .await
        .map_err(|error| CatalogError::Storage(error.to_string()))?
        .map_err(CatalogError::Storage)
    }

    /// `schedule/deliveryLimits`: the configured minimum spacing between deliveries that each create a Session, in
    /// seconds, read without loading or activating a task (`newSessionIntervalMs / 1000`).
    pub fn delivery_limits(&self) -> serde_json::Value {
        serde_json::json!({ "newSessionIntervalSeconds": self.config.new_session_interval_ms / 1000 })
    }

    pub async fn catalog(&self) -> Result<Vec<T_ScheduleCatalogEntry>, CatalogError> {
        Ok(self
            .catalog_rows()
            .await?
            .into_iter()
            .map(|row| row.entry)
            .collect())
    }

    pub async fn list(
        &self,
        request: T_ScheduleListRequest,
    ) -> Result<T_ScheduleListResult, CatalogError> {
        let page_value = |input, default| match input {
            MaybeMissing::Missing => Some(default),
            MaybeMissing::Present(value) => {
                crate::session_files::format_count(WireNumber::get(value))
            }
        };
        let limit = page_value(request.f_limit, 100)
            .filter(|limit| (1..=500).contains(limit))
            .ok_or(CatalogError::InvalidBounds)?;
        let offset = page_value(request.f_offset, 0).ok_or(CatalogError::InvalidBounds)?;
        let active = match request.f_active {
            MaybeMissing::Missing => None,
            MaybeMissing::Present(active) => Some(active),
        };
        let matching: Vec<_> = self
            .catalog_rows()
            .await?
            .into_iter()
            .filter(|row| active.is_none_or(|active| row.active == active))
            .collect();
        let total = matching.len();
        let items: Vec<_> = matching
            .into_iter()
            .skip(usize::try_from(offset).unwrap_or(usize::MAX))
            .take(limit as usize)
            .map(|row| row.entry)
            .collect();
        let number = |value| WireNumber::from_finite(value).expect("Schedule list count is finite");
        Ok(T_ScheduleListResult {
            f_shown: number(items.len() as f64),
            f_total: number(total as f64),
            f_limit: number(limit as f64),
            f_offset: number(offset as f64),
            f_items: items,
        })
    }

    pub async fn view(&self, request: T_ScheduleViewRequest) -> Result<ViewReply, CatalogError> {
        let backend = self.backend.clone();
        let interval = self.config.new_session_interval_ms;
        let now = self.now_ms();
        tokio::task::spawn_blocking(move || {
            if let Ok(key) = String::from_utf16(&request.f_id.value().0) {
                if let Some(raw) = backend.load()?.shift_remove(&key) {
                    let row = catalog_row(&key, &raw, now, interval)?;
                    return Ok(ViewReply::Entry(row.entry));
                }
            }
            Ok(ViewReply::Miss(T_ScheduleNotFoundResult {
                f_id: request.f_id,
                f_code: N_24_T_ScheduleNotFoundResult_f_code::V0,
            }))
        })
        .await
        .map_err(|error| CatalogError::Storage(error.to_string()))?
        .map_err(CatalogError::Storage)
    }
}

impl SessionActivities for ScheduleActivity {
    fn kinds<'a>(&'a self, session: &'a WireText) -> ActivityResult<'a> {
        Box::pin(async move {
            let active = self
                .timing_snapshot()
                .await?
                .into_iter()
                .any(|task| task.active && task.destination.session_id() == Some(session));
            Ok(if active {
                vec![DOMAIN.into()]
            } else {
                Vec::new()
            })
        })
    }
}

impl Backend {
    fn insert_new(&self, key: &str, value: &RawValue) -> Result<bool, String> {
        match self {
            Self::Sqlite(unit) => unit
                .insert_record_if_absent(TABLE, key, value)
                .map_err(|error| error.to_string()),
            Self::Json(path) => mutate_json(path, true, |tasks| {
                if tasks.contains_key(key) {
                    return Ok(0);
                }
                tasks.insert(key.into(), value.to_owned());
                Ok(1)
            }).map(|count| count != 0),
        }
    }

    fn delete_matching(
        &self,
        mut matches: impl FnMut(&str, &RawValue) -> Result<bool, String>,
    ) -> Result<usize, String> {
        match self {
            Self::Sqlite(unit) => unit
                .delete_matching_records(TABLE, matches)
                .map_err(|error| error.to_string()),
            Self::Json(path) => mutate_json(path, false, |tasks| {
                let mut keys = Vec::new();
                for (key, raw) in tasks.iter() {
                    if matches(key, raw)? {
                        keys.push(key.clone());
                    }
                }
                for key in &keys {
                    tasks.shift_remove(key);
                }
                Ok(keys.len())
            }),
        }
    }

    fn load(&self) -> Result<Tasks, String> {
        match self {
            Self::Sqlite(unit) => Ok(unit
                .load_all()
                .map_err(|error| error.to_string())?
                .tables
                .shift_remove(TABLE)
                .unwrap_or_default()),
            Self::Json(path) => read_json(path)?.map_or_else(|| Ok(Tasks::new()), |doc| rows(&doc)),
        }
    }

    fn replace_if(&self, key: &str, raw: &RawValue, updated: &RawValue) -> Result<bool, String> {
        match self {
            Self::Sqlite(unit) => unit
                .replace_record_if(TABLE, key, raw, updated)
                .map_err(|error| error.to_string()),
            Self::Json(path) => {
                mutate_json(path, false, |tasks| {
                    let Some(current) = tasks.get_mut(key) else {
                        return Ok(0);
                    };
                    if current.get() != raw.get() {
                        return Ok(0);
                    }
                    *current = updated.to_owned();
                    Ok(1)
                })
                .map(|changed| changed != 0)
            }
        }
    }
}

fn mutate_json(
    path: &Path,
    create: bool,
    update: impl FnOnce(&mut Tasks) -> Result<usize, String>,
) -> Result<usize, String> {
    use crate::atomic_write::{with_file_lock, LockError};
    let directory = path
        .parent()
        .ok_or("Schedule unit path has no parent")?;
    if create {
        fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    } else if !directory.try_exists().map_err(|error| error.to_string())? {
        return Ok(0);
    }
    with_file_lock(path, Default::default(), || -> Result<usize, LockError> {
        let mut document = match read_json(path).map_err(io::Error::other)? {
            Some(document) => document,
            None if create => Document {
                unit: UnitStamp { name: DOMAIN.into(), version: VERSION as f64 },
                tables: Fields::new(),
                global: None,
            },
            None => return Ok(0),
        };
        let mut tasks = rows(&document).map_err(io::Error::other)?;
        let changed = update(&mut tasks).map_err(io::Error::other)?;
        if changed == 0 {
            return Ok(0);
        }
        document.unit.version = VERSION as f64;
        document.tables.insert(
            TABLE.into(),
            serde_json::value::to_raw_value(&tasks).map_err(io::Error::other)?,
        );
        let mut temp = tempfile::NamedTempFile::new_in(directory)?;
        serde_json::to_writer_pretty(&mut temp, &document).map_err(io::Error::other)?;
        temp.write_all(b"\n")?;
        temp.as_file().sync_all()?;
        temp.persist(path).map_err(|error| error.error)?;
        #[cfg(not(windows))]
        fs::File::open(directory)?.sync_all()?;
        Ok(changed)
    })
    .map_err(|error| error.to_string())
}

fn read_json(path: &Path) -> Result<Option<Document>, String> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    let doc: Document = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    let version = crate::session_files::format_count(doc.unit.version).map(|v| v as i64);
    if doc.unit.name != DOMAIN || !version.is_some_and(|v| v == VERSION || COMPATIBLE.contains(&v))
    {
        return Err("Unsupported Schedule JSON unit".into());
    }
    Ok(Some(doc))
}

fn rows(document: &Document) -> Result<Tasks, String> {
    document.tables.get(TABLE).map_or_else(
        || Ok(Tasks::new()),
        |rows| serde_json::from_str(rows.get()).map_err(|error| error.to_string()),
    )
}

fn field<T: DeserializeOwned>(fields: &Fields, key: &str) -> Result<Option<T>, String> {
    fields
        .get(key)
        .map(|value| {
            serde_json::from_str(value.get()).map_err(|error| format!("Schedule {key}: {error}"))
        })
        .transpose()
}

fn nonempty_id(id: WireText) -> Result<WireText, String> {
    if id.0.is_empty() {
        Err("Schedule destination requires a nonempty Session id".into())
    } else {
        Ok(id)
    }
}

fn default_destination(id: &WireText) -> WireText {
    let id = String::from_utf16_lossy(&id.0);
    format!(
        "session-schedule-{}",
        crate::digest::hex_sha256(id.as_bytes())
    )
    .as_str()
    .into()
}

fn present<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    decoder: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(decoder).map(Some)
}

#[derive(Deserialize, Serialize, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CreateSpec {
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    cwd: Option<WireText>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    agent_preset: Option<WireText>,
}

impl CreateSpec {
    fn validate(&self) -> Result<(), String> {
        if [&self.cwd, &self.agent_preset]
            .into_iter()
            .flatten()
            .any(|field| field.0.is_empty())
        {
            return Err("Schedule creation values must be nonempty".into());
        }
        Ok(())
    }
}

/// Deserialized by hand ([`Target::deserialize`]): serde buffers an
/// internally tagged enum's fields, and a buffered field cannot yield the
/// raw JSON a [`WireText`] decodes from.
#[derive(Serialize, PartialEq, Eq)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum Target {
    Session {
        session_id: WireText,
    },
    NewOnce {
        #[serde(
            default,
            deserialize_with = "present",
            skip_serializing_if = "Option::is_none"
        )]
        session_id: Option<WireText>,
        #[serde(default)]
        create: CreateSpec,
    },
    New {
        #[serde(default)]
        create: CreateSpec,
    },
}

impl<'de> Deserialize<'de> for Target {
    fn deserialize<D: serde::Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        /// The members, refusing a repeated key as the derive does.
        struct Members;
        impl<'de> serde::de::Visitor<'de> for Members {
            type Value = IndexMap<String, Box<RawValue>>;
            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a Schedule target object")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(self, mut access: A) -> Result<Self::Value, A::Error> {
                let mut fields = IndexMap::new();
                while let Some((key, value)) = access.next_entry::<String, Box<RawValue>>()? {
                    if fields.contains_key(&key) {
                        return Err(A::Error::custom(format!("duplicate field `{key}`")));
                    }
                    fields.insert(key, value);
                }
                Ok(fields)
            }
        }
        let fields = decoder.deserialize_map(Members)?;
        fn parse<T: DeserializeOwned, E: Error>(raw: &RawValue) -> Result<T, E> {
            serde_json::from_str(raw.get()).map_err(E::custom)
        }
        let kind: String = parse(fields.get("kind").ok_or_else(|| D::Error::missing_field("kind"))?)?;
        let allowed: &'static [&'static str] = match kind.as_str() {
            "session" => &["kind", "sessionId"],
            "new_once" => &["kind", "sessionId", "create"],
            "new" => &["kind", "create"],
            other => return Err(D::Error::unknown_variant(other, &["session", "new_once", "new"])),
        };
        if let Some(extra) = fields.keys().find(|key| !allowed.contains(&key.as_str())) {
            return Err(D::Error::unknown_field(extra, allowed));
        }
        let session = fields.get("sessionId").map(|raw| parse::<WireText, D::Error>(raw)).transpose()?;
        let create = fields
            .get("create")
            .map(|raw| parse::<CreateSpec, D::Error>(raw))
            .transpose()?
            .unwrap_or_default();
        Ok(match kind.as_str() {
            "session" => Target::Session {
                session_id: session.ok_or_else(|| D::Error::missing_field("sessionId"))?,
            },
            "new_once" => Target::NewOnce { session_id: session, create },
            _ => Target::New { create },
        })
    }
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "lowercase")]
enum Status {
    #[default]
    Active,
    Paused,
    Ended,
    Inactive,
}

impl Status {
    fn wire_value(&self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Paused => "paused",
            Self::Ended | Self::Inactive => "ended",
        }
    }
}

fn decode_timing(key: &str, row: &RawValue) -> Result<TaskTiming, String> {
    decode_task(key, row).map(|(timing, _)| timing)
}

fn decode_task(key: &str, row: &RawValue) -> Result<(TaskTiming, DeliveryMetadata), String> {
    let task: Fields = serde_json::from_str(row.get()).map_err(|error| error.to_string())?;
    if task.keys().any(|name| {
        !matches!(
            name.as_str(),
            "record"
                | "sessionId"
                | "target"
                | "involvedSessionIds"
                | "status"
                | "createdAt"
                | "updatedAt"
                | "lastDelivery"
                | "deliveryHistory"
                | "pendingDelivery"
        )
    }) {
        return Err("Schedule task has an unknown field".into());
    }
    let record = task
        .get("record")
        .ok_or("Schedule task is missing its record")?;
    let (id, scheduled_at, recurring) = record_timing(record)?;
    if id.0.iter().copied().ne(key.encode_utf16()) {
        return Err(format!("Schedule task key {key:?} differs from record id"));
    }
    let (target, saved_destination) = match field::<Target>(&task, "target")? {
        Some(Target::Session { session_id }) => {
            (Destination::Session(nonempty_id(session_id)?), true)
        }
        Some(Target::NewOnce { session_id, create }) => {
            create.validate()?;
            let saved = session_id.is_some();
            (
                Destination::NewOnce(
                    session_id
                        .map(nonempty_id)
                        .transpose()?
                        .unwrap_or_else(|| default_destination(&id)),
                ),
                saved,
            )
        }
        Some(Target::New { create }) => {
            create.validate()?;
            (Destination::New, false)
        }
        None => {
            let legacy = field::<WireText>(&task, "sessionId")?
                .map(nonempty_id)
                .transpose()?;
            match legacy {
                Some(id) => (Destination::Session(id), true),
                None => (Destination::NewOnce(default_destination(&id)), false),
            }
        }
    };
    let last_delivery =
        validate_metadata(&task, target.session_id().filter(|_| saved_destination))?;
    let timing = TaskTiming {
        id,
        active: matches!(
            field::<Status>(&task, "status")?.unwrap_or_default(),
            Status::Active
        ),
        destination: target,
        recurring,
        scheduled_at,
        last_delivery: last_delivery
            .last
            .as_ref()
            .map(|receipt| (receipt.scheduled_at, receipt.delivered_at)),
    };
    Ok((timing, last_delivery))
}

fn record_timing(raw: &RawValue) -> Result<(WireText, ScheduleInstant, bool), String> {
    let original = serde_json::from_str::<Fields>(raw.get()).map_err(|error| error.to_string())?;
    let record =
        serde_json::from_str::<T_ScheduleRecord>(raw.get()).map_err(|error| error.to_string())?;
    let recurring = !matches!(&record, T_ScheduleRecord::V0(_) | T_ScheduleRecord::V1(_));
    use crate::{
        scalar_declarations::port_domain_451bc2d21071::C_MIN_EVERY_INTERVAL_SECONDS,
        session_files::format_count,
    };
    match &record {
        T_ScheduleRecord::V0(after) => {
            if !format_count(after.f_afterSeconds.get()).is_some_and(|seconds| seconds > 0) {
                return Err("Schedule delay must be a positive safe integer".into());
            }
        }
        T_ScheduleRecord::V2(every) => {
            let seconds = every.f_everySeconds.get();
            if seconds < C_MIN_EVERY_INTERVAL_SECONDS
                || format_count(seconds).is_none()
                || format_count(seconds * 1000.0).is_none()
            {
                return Err("Schedule recurrence interval is invalid".into());
            }
        }
        T_ScheduleRecord::V3(daily) => validate_wall_time(&daily.f_time, &daily.f_timeZone)?,
        T_ScheduleRecord::V4(weekly) => {
            validate_wall_time(&weekly.f_time, &weekly.f_timeZone)?;
            let mut previous = 0;
            for day in &weekly.f_weekdays {
                let day = format_count(day.get())
                    .filter(|day| *day > previous && *day <= 7)
                    .ok_or("Schedule weekdays must ascend without duplicates")?;
                previous = day;
            }
            if previous == 0 {
                return Err("Schedule weekdays cannot be empty".into());
            }
        }
        T_ScheduleRecord::V5(cron) => {
            stored_cron(&cron.f_expression, &cron.f_timeZone)?;
        }
        T_ScheduleRecord::V6(recurrence) => {
            stored_rrule(&recurrence.f_rrule)?;
        }
        T_ScheduleRecord::V1(_) => {}
    }
    let encoded = serde_json::value::to_raw_value(&record).map_err(|error| error.to_string())?;
    let fields =
        serde_json::from_str::<Fields>(encoded.get()).map_err(|error| error.to_string())?;
    if fields.len() != original.len() || original.keys().any(|key| !fields.contains_key(key)) {
        return Err("Schedule timing record has unexpected fields".into());
    }
    let id: WireText = field(&fields, "id")?.ok_or("Schedule record id missing")?;
    let title: WireText = field(&fields, "title")?.ok_or("Schedule record title missing")?;
    let prompt: WireText = field(&fields, "prompt")?.ok_or("Schedule record prompt missing")?;
    if [&id, &title, &prompt]
        .into_iter()
        .any(|text| text.0.is_empty() || crate::js_text::trim(&text.0) != text.0)
        || title.0.len()
            > crate::scalar_declarations::port_domain_451bc2d21071::C_MAX_TITLE_LENGTH as usize
    {
        return Err("Schedule timing record contains invalid text".into());
    }
    let instant: String = field(&fields, "scheduledAt")?.ok_or("Schedule occurrence missing")?;
    Ok((id, ScheduleInstant::parse(&instant)?, recurring))
}

fn validate_wall_time(value: &WireText, zone: &WireText) -> Result<(), String> {
    let text = String::from_utf16_lossy(&value.0);
    let pattern = "%H:%M:%S%.3f";
    if text.len() != 12
        || text
            .as_bytes()
            .get(6)
            .is_none_or(|digit| !matches!(digit, b'0'..=b'5'))
        || chrono::NaiveTime::parse_from_str(&text, pattern)
            .ok()
            .is_none_or(|time| time.format(pattern).to_string() != text)
    {
        return Err("Schedule clock time must be canonical".into());
    }
    canonical_zone(&String::from_utf16_lossy(&zone.0))
        .map_err(|_| "Schedule time zone is not a valid IANA name")?;
    Ok(())
}

fn stored_cron(expression: &WireText, zone: &WireText) -> Result<CronRule, String> {
    let expression = String::from_utf16_lossy(&expression.0);
    let rule = CronRule::parse(&expression, &String::from_utf16_lossy(&zone.0))
        .map_err(|error| match error {
            CronError::Syntax(message) => message,
            CronError::InvalidZone => "Schedule time zone is not a valid IANA name".into(),
        })?;
    if rule.expression() != expression {
        return Err("Schedule Cron expression must be canonical".into());
    }
    Ok(rule)
}

fn stored_rrule(expression: &WireText) -> Result<RRule, String> {
    let expression = String::from_utf16_lossy(&expression.0);
    let rule = RRule::parse(&expression, false).map_err(|error| match error {
        RRuleError::Syntax(message) | RRuleError::Density(message) => message,
        RRuleError::InvalidZone => "TZID must be UTC or a valid IANA Area/Location name.".into(),
    })?;
    if rule.expression() != expression {
        return Err("Schedule RRULE expression must be normalized".into());
    }
    Ok(rule)
}

fn read_instant<'de, D: serde::Deserializer<'de>>(decoder: D) -> Result<ScheduleInstant, D::Error> {
    let text = String::deserialize(decoder)?;
    ScheduleInstant::parse(&text).map_err(serde::de::Error::custom)
}

fn write_instant<S: serde::Serializer>(
    instant: &ScheduleInstant,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&instant.to_iso_string())
}

#[derive(Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Receipt {
    #[serde(deserialize_with = "read_instant", serialize_with = "write_instant")]
    scheduled_at: ScheduleInstant,
    #[serde(deserialize_with = "read_instant", serialize_with = "write_instant")]
    delivered_at: ScheduleInstant,
    message_id: WireText,
    #[serde(default, deserialize_with = "present")]
    target_session_id: Option<WireText>,
}

impl Receipt {
    fn normalize(mut self, default: Option<&WireText>) -> Result<Self, String> {
        if self.message_id.0.is_empty()
            || crate::js_text::trim(&self.message_id.0) != self.message_id.0
        {
            return Err("Schedule delivery message id is invalid".into());
        }
        let id = self
            .target_session_id
            .or_else(|| default.cloned())
            .ok_or("Schedule delivery is missing its target Session")?;
        self.target_session_id = Some(nonempty_id(id)?);
        Ok(self)
    }
}

#[derive(Serialize)]
struct HistoryRecord {
    #[serde(flatten)]
    receipt: Receipt,
    #[serde(skip_serializing_if = "Option::is_none")]
    prompt: Option<WireText>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DeliveryHistory {
    records: Vec<HistoryRecord>,
    earlier_records_unavailable: bool,
    earlier_records_pruned: bool,
}

struct DeliveryMetadata {
    last: Option<Receipt>,
    history: DeliveryHistory,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PendingDelivery {
    target_session_id: WireText,
}

fn history_page(
    history: DeliveryHistory,
    request: T_ScheduleDeliveryHistoryRequest,
    limit: usize,
    retention: RetentionBounds,
) -> HistoryReply {
    let end = match request.f_before {
        MaybeMissing::Missing => history.records.len(),
        MaybeMissing::Present(before) => {
            let Some(index) = history
                .records
                .iter()
                .position(|record| &record.receipt.message_id == before.value())
            else {
                return HistoryReply::Miss(T_ScheduleDeliveryHistoryMiss {
                    f_id: request.f_id,
                    f_code: N_29_T_ScheduleDeliveryHistoryMiss_f_code::V1,
                });
            };
            index
        }
    };
    let start = end.saturating_sub(limit);
    let next_before = if start > 0 {
        MaybeMissing::Present(history.records[start].receipt.message_id.clone().into())
    } else {
        MaybeMissing::Missing
    };
    let records = history
        .records
        .into_iter()
        .skip(start)
        .take(end - start)
        .rev()
        .map(|item| T_ScheduleDeliveryRecord {
            f_scheduledAt: item.receipt.scheduled_at.to_iso_string().as_str().into(),
            f_deliveredAt: item.receipt.delivered_at.to_iso_string().as_str().into(),
            f_messageId: item.receipt.message_id.into(),
            f_targetSessionId: item
                .receipt
                .target_session_id
                .expect("normalized delivery history")
                .into(),
            f_prompt: item
                .prompt
                .map_or(MaybeMissing::Missing, MaybeMissing::Present),
        })
        .collect();
    HistoryReply::Page(T_ScheduleDeliveryHistoryPage {
        f_id: request.f_id,
        f_records: records,
        f_earlierRecordsUnavailable: history.earlier_records_unavailable,
        f_earlierRecordsPruned: history.earlier_records_pruned,
        f_retention: T_DeliveryRetentionBounds {
            f_days: WireNumber::from_finite(retention.days as f64)
                .expect("bounded Schedule retention"),
            f_records: WireNumber::from_finite(retention.records as f64)
                .expect("bounded Schedule retention"),
        },
        f_nextBefore: next_before,
    })
}

fn validate_metadata(
    task: &Fields,
    default_destination: Option<&WireText>,
) -> Result<DeliveryMetadata, String> {
    for field_name in ["createdAt", "updatedAt"] {
        if let Some(instant) = field::<String>(task, field_name)? {
            ScheduleInstant::parse(&instant)?;
        }
    }
    for id in field::<Vec<WireText>>(task, "involvedSessionIds")?
        .into_iter()
        .flatten()
    {
        nonempty_id(id)?;
    }
    if let Some(pending) = field::<PendingDelivery>(task, "pendingDelivery")? {
        nonempty_id(pending.target_session_id)?;
    }
    let last = field::<Receipt>(task, "lastDelivery")?
        .map(|receipt| receipt.normalize(default_destination))
        .transpose()?;
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct History {
        records: Vec<Fields>,
        earlier_records_unavailable: bool,
        #[serde(default)]
        earlier_records_pruned: bool,
    }
    let history = if let Some(history) = field::<History>(task, "deliveryHistory")? {
        let mut seen = std::collections::HashSet::new();
        let mut records = Vec::with_capacity(history.records.len());
        for mut fields in history.records {
            let prompt = field::<WireText>(&fields, "prompt")?;
            fields.shift_remove("prompt");
            let raw =
                serde_json::value::to_raw_value(&fields).map_err(|error| error.to_string())?;
            let receipt: Receipt =
                serde_json::from_str(raw.get()).map_err(|error| error.to_string())?;
            let receipt = receipt.normalize(default_destination)?;
            if !seen.insert(receipt.message_id.clone()) {
                return Err("Schedule history repeats a message id".into());
            }
            records.push(HistoryRecord { receipt, prompt });
        }
        if records.last().map(|record| &record.receipt) != last.as_ref() {
            return Err("Schedule last delivery differs from its history".into());
        }
        DeliveryHistory {
            records,
            earlier_records_unavailable: history.earlier_records_unavailable,
            earlier_records_pruned: history.earlier_records_pruned,
        }
    } else {
        DeliveryHistory {
            records: last
                .clone()
                .into_iter()
                .map(|receipt| HistoryRecord {
                    receipt,
                    prompt: None,
                })
                .collect(),
            earlier_records_unavailable: true,
            earlier_records_pruned: false,
        }
    };
    Ok(DeliveryMetadata { last, history })
}

fn insert<T: Serialize>(fields: &mut Fields, key: &str, value: &T) -> Result<(), String> {
    fields.insert(
        key.into(),
        serde_json::value::to_raw_value(value).map_err(|error| error.to_string())?,
    );
    Ok(())
}

fn revision_matches(
    task: &Fields,
    expected: &MaybeMissing<Option<WireText>>,
) -> Result<bool, String> {
    match expected {
        MaybeMissing::Missing => Ok(true),
        MaybeMissing::Present(expected) => Ok(field::<Option<WireText>>(task, "updatedAt")?
            .flatten() == *expected),
    }
}

fn revised_at(task: &Fields, now: i64) -> Result<ScheduleInstant, String> {
    let previous = field::<String>(task, "updatedAt")?
        .map(|text| ScheduleInstant::parse(&text))
        .transpose()?;
    let epoch = previous.map_or(now, |previous| now.max(previous.epoch_millis() + 1));
    ScheduleInstant::from_epoch_millis(epoch)
        .ok_or_else(|| "Schedule update time is outside the durable date range".into())
}

fn catalog_row(key: &str, raw: &RawValue, now: i64, interval: i64) -> Result<CatalogRow, String> {
    let (timing, metadata) = decode_task(key, raw)?;
    let task = serde_json::from_str::<Fields>(raw.get()).map_err(|error| error.to_string())?;
    let mut entry: Fields = field(&task, "record")?.ok_or("Schedule task is missing its record")?;
    let target = management::effective_target(&task, &timing.destination)?;
    let involved = field::<Vec<WireText>>(&task, "involvedSessionIds")?.unwrap_or_else(|| {
        timing
            .destination
            .session_id()
            .into_iter()
            .cloned()
            .collect()
    });
    insert(&mut entry, "target", &target)?;
    insert(&mut entry, "involvedSessionIds", &involved)?;
    let status = field::<Status>(&task, "status")?.unwrap_or_default();
    insert(&mut entry, "status", &status.wire_value())?;
    for key in ["createdAt", "updatedAt"] {
        if let Some(raw) = task.get(key) {
            entry.insert(key.into(), raw.clone());
        }
    }
    if let Some(receipt) = &metadata.last {
        insert(&mut entry, "lastDelivery", receipt)?;
    }
    if let Some(floor) = timing.next_admission(interval).filter(|&floor| floor > now) {
        let floor = ScheduleInstant::from_epoch_millis(floor)
            .ok_or("Schedule delivery floor is outside the durable date range")?;
        insert(&mut entry, "deliveryFloorEndsAt", &floor.to_iso_string())?;
    }
    let recent = match metadata.last {
        Some(receipt) => receipt.delivered_at,
        None => field::<String>(&task, "updatedAt")?
            .or(field::<String>(&task, "createdAt")?)
            .map(|stamp| ScheduleInstant::parse(&stamp))
            .transpose()?
            .unwrap_or(timing.scheduled_at),
    };
    let raw = serde_json::value::to_raw_value(&entry).map_err(|error| error.to_string())?;
    let entry = serde_json::from_str(raw.get()).map_err(|error| error.to_string())?;
    Ok(CatalogRow {
        entry,
        id: key.to_owned(),
        active: timing.active,
        scheduled_at: timing.scheduled_at,
        recent,
    })
}

fn prepare_delivery(
    candidate: &DeliveryCandidate,
    acknowledged: &AcknowledgedReminder,
    kind: DeliveryKind,
    retention: RetentionBounds,
) -> Result<Box<RawValue>, String> {
    let timing = &candidate.timing;
    let mut task =
        serde_json::from_str::<Fields>(candidate.raw.get()).map_err(|error| error.to_string())?;
    let saved_target = field::<Target>(&task, "target")?;
    let expected = match timing.destination.session_id() {
        Some(id) => id.clone(),
        None => {
            field::<PendingDelivery>(&task, "pendingDelivery")?
                .ok_or("Schedule has no reserved destination for this delivery")?
                .target_session_id
        }
    };
    if expected != acknowledged.session_id {
        return Err("Schedule acknowledgment belongs to another Session".into());
    }
    let saved_destination = match &saved_target {
        Some(
            Target::Session { .. }
            | Target::NewOnce {
                session_id: Some(_),
                ..
            },
        ) => true,
        None => task.contains_key("sessionId"),
        _ => false,
    };
    let metadata = validate_metadata(&task, saved_destination.then_some(&expected))?;
    let (scheduled_at, advancement) = match kind {
        DeliveryKind::Manual(at) => (at, None),
        DeliveryKind::Timed(occurrence) => {
            if !timing.active
                || occurrence.due < timing.scheduled_at
                || (!timing.recurring && occurrence.next.is_some())
                || occurrence.next.is_some_and(|next| next <= occurrence.due)
            {
                return Err("Schedule timed receipt does not match the active occurrence".into());
            }
            (occurrence.due, Some(occurrence))
        }
    };
    let receipt = Receipt {
        scheduled_at,
        delivered_at: acknowledged.delivered_at,
        message_id: acknowledged.message_id.clone(),
        target_session_id: Some(expected.clone()),
    };
    let mut record: Fields =
        field(&task, "record")?.ok_or("Schedule task is missing its record")?;
    let prompt = field::<WireText>(&record, "prompt")?.ok_or("Schedule task has no prompt")?;
    let mut history = metadata.history;
    if history
        .records
        .iter()
        .any(|entry| entry.receipt.message_id == receipt.message_id)
    {
        return Err("Schedule receipt already exists".into());
    }
    history.records.push(HistoryRecord {
        receipt: receipt.clone(),
        prompt: Some(prompt),
    });
    let appended = history.records.len();
    let floor = receipt.delivered_at.epoch_millis() - retention.days * 86_400_000;
    history
        .records
        .retain(|entry| entry.receipt.delivered_at.epoch_millis() >= floor);
    let excess = history.records.len().saturating_sub(retention.records);
    history.records.drain(..excess);
    if history.records.len() != appended {
        history.earlier_records_unavailable = true;
        history.earlier_records_pruned = true;
    }
    let updated_at = revised_at(&task, receipt.delivered_at.epoch_millis())?;
    let mut involved = field::<Vec<WireText>>(&task, "involvedSessionIds")?.unwrap_or_else(|| {
        timing
            .destination
            .session_id()
            .into_iter()
            .cloned()
            .collect()
    });
    let normalized_target = match saved_target {
        Some(Target::New { create }) => Target::New { create },
        _ => {
            involved.push(expected.clone());
            let mut unique = std::collections::HashSet::new();
            involved.retain(|id| unique.insert(id.clone()));
            Target::Session {
                session_id: expected,
            }
        }
    };
    task.shift_remove("sessionId");
    task.shift_remove("pendingDelivery");
    insert(&mut task, "target", &normalized_target)?;
    insert(&mut task, "involvedSessionIds", &involved)?;
    insert(&mut task, "updatedAt", &updated_at.to_iso_string())?;
    insert(&mut task, "lastDelivery", &receipt)?;
    insert(&mut task, "deliveryHistory", &history)?;
    if let Some(occurrence) = advancement {
        let scheduled = occurrence.next.unwrap_or(occurrence.due);
        insert(&mut record, "scheduledAt", &scheduled.to_iso_string())?;
        insert(&mut task, "record", &record)?;
        insert(
            &mut task,
            "status",
            &if occurrence.next.is_some() {
                "active"
            } else {
                "ended"
            },
        )?;
    } else {
        let status = field::<Status>(&task, "status")?.unwrap_or_default();
        insert(&mut task, "status", &status.wire_value())?;
    }
    serde_json::value::to_raw_value(&task).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    /// `serde_json::from_value` through JSON text: a buffered value cannot
    /// yield the raw JSON a `WireText` decodes from.
    fn from_value<T: serde::de::DeserializeOwned>(value: serde_json::Value) -> serde_json::Result<T> {
        serde_json::from_str(&value.to_string())
    }

    /// `serde_json::to_value` through JSON text (`WireText` serializes raw JSON).
    fn to_value<T: serde::Serialize>(value: T) -> serde_json::Result<serde_json::Value> {
        serde_json::from_str(&serde_json::to_string(&value)?)
    }

    use super::*;
    use crate::sqlite_storage::JournalMode;
    use serde_json::json;

    // Stored targets decode by kind; malformed ones are refused.
    #[test]
    fn decodes_stored_targets_and_refuses_malformed_ones() {
        let decode = |text: &str| serde_json::from_str::<Target>(text);
        assert!(matches!(decode(r#"{"kind":"session","sessionId":"s"}"#), Ok(Target::Session { .. })));
        assert!(matches!(decode(r#"{"kind":"new_once","sessionId":"s","create":{"cwd":"/w"}}"#), Ok(Target::NewOnce { session_id: Some(_), .. })));
        assert!(matches!(decode(r#"{"kind":"new_once"}"#), Ok(Target::NewOnce { session_id: None, .. })));
        assert!(matches!(decode(r#"{"kind":"new","create":{}}"#), Ok(Target::New { .. })));
        for malformed in [
            r#"{"kind":"session"}"#,
            r#"{"kind":"session","sessionId":"s","extra":1}"#,
            r#"{"kind":"new","sessionId":"s"}"#,
            r#"{"kind":"other"}"#,
            r#"{"sessionId":"s"}"#,
            r#"{"kind":"new_once","sessionId":null}"#,
            r#"{"kind":"session","sessionId":"a","sessionId":"b"}"#,
            r#"{"kind":"new","create":{"cwd":"/w","other":1}}"#,
        ] {
            assert!(decode(malformed).is_err(), "{malformed}");
        }
    }

    // `schedule/deliveryLimits` reports the configured interval in seconds, the default 60 without a profile value,
    // and touches no storage (the directory stays empty).
    #[test]
    fn delivery_limits_report_the_new_session_interval_in_seconds() {
        let root = tempfile::tempdir().unwrap();
        for (config, seconds) in [
            (json!(null), 60),
            (json!({}), 60),
            (json!({"newSessionIntervalSeconds": 60}), 60),
            (json!({"newSessionIntervalSeconds": 3600}), 3600),
            (json!({"newSessionIntervalSeconds": 604_800}), 604_800),
        ] {
            let config = ScheduleConfig::from_profile(&config).unwrap();
            let storage = DomainStorage::Json(root.path().into());
            let activity = ScheduleActivity::from_storage(storage, config).unwrap();
            assert_eq!(
                serde_json::to_string(&activity.delivery_limits()).unwrap(),
                format!(r#"{{"newSessionIntervalSeconds":{seconds}}}"#)
            );
        }
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
    }

    #[tokio::test]
    #[cfg_attr(not(windows), ignore = "Schedule mutation is verified on Windows")]
    async fn deletes_only_ended_tasks_and_compares_the_individual_revision() {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(root.path().join("state.db"), JournalMode::parse("wal").unwrap())
            .unwrap();
        let unit = open_sqlite_unit(&db).unwrap();
        let timestamp = "2026-12-12T00:01:04.000Z";
        let mut tasks = serde_json::Map::new();
        for status in ["active", "paused", "ended", "inactive"] {
            let task = json!({
                "status": status, "updatedAt": timestamp,
                "target": {"kind":"session","sessionId":"target"},
                "record": {"id":status,"kind":"every","title":"Reminder","prompt":"Prompt",
                    "everySeconds":60,"scheduledAt":"2026-12-12T00:01:00.000Z"},
            });
            unit.put_record(TABLE, status, &serde_json::value::to_raw_value(&task).unwrap()).unwrap();
            tasks.insert(status.to_owned(), task);
        }
        fs::write(root.path().join("schedule.json"), serde_json::to_vec(&json!({
            "unit":{"name":"schedule","version":1},"tables":{"tasks":tasks},"global":null,
        })).unwrap()).unwrap();

        let targets = ScheduleTargets::new(None, Err("Session store unused in this fixture".into()), None, false);
        let request = |expected| {
            from_value(json!({"id":"paused","action":"delete","expectedUpdatedAt":expected}))
                .unwrap()
        };
        for storage in [DomainStorage::Json(root.path().into()), DomainStorage::MountedSqlite(unit)] {
            let activity = ScheduleActivity::from_storage(storage, ScheduleConfig::default()).unwrap();
            assert_eq!(activity.delete_inactive().await.unwrap(), 2);
            assert_eq!(activity.delete_inactive().await.unwrap(), 0);
            assert_eq!(activity.delete(request(None)).await.unwrap()["code"], "schedule_conflict");
            assert_eq!(activity.delete(request(Some(timestamp))).await.unwrap()["deleted"], true);
            assert_eq!(activity.delete(request(Some(timestamp))).await.unwrap()["code"], "schedule_not_found");
            let tasks = activity.backend.load().unwrap();
            assert_eq!(tasks.keys().map(String::as_str).collect::<Vec<_>>(), ["active"]);

            let update = |expected| {
                from_value(json!({
                    "id":"active", "action":"update", "expectedUpdatedAt":expected,
                    "patch":{"title":"\u{feff} Edited \u{a0}","prompt":" New prompt ","active":false},
                })).unwrap()
            };
            assert!(matches!(
                activity.update(update(None), targets.clone()).await.unwrap(),
                UpdateReply::Conflict(_)
            ));
            let reply = activity.update(update(Some(timestamp)), targets.clone()).await.unwrap();
            let UpdateReply::Entry(entry) = reply else {
                panic!("edited catalog entry missing")
            };
            let entry = to_value(entry).unwrap();
            assert_eq!(entry["status"], "paused");
            assert_eq!(entry["scheduledAt"], "2026-12-12T00:01:00.000Z");
            assert_eq!(entry["title"], "Edited");
            assert_eq!(entry["prompt"], "New prompt");
            assert!(entry["updatedAt"].as_str().unwrap() > timestamp);
            assert!(matches!(
                activity.update(update(Some(timestamp)), targets.clone()).await.unwrap(),
                UpdateReply::Conflict(_)
            ));
            activity.close().unwrap();
        }
    }

    fn history_request(
        id: &str,
        limit: f64,
        before: Option<&str>,
    ) -> T_ScheduleDeliveryHistoryRequest {
        T_ScheduleDeliveryHistoryRequest {
            f_id: WireText::from(id).into(),
            f_limit: WireNumber::from_finite(limit).unwrap(),
            f_before: before.map_or(MaybeMissing::Missing, |id| {
                MaybeMissing::Present(WireText::from(id).into())
            }),
        }
    }

    #[test]
    #[cfg_attr(
        not(windows),
        ignore = "Schedule history parity is verified on Windows"
    )]
    fn excludes_the_cursor_and_uses_append_order() {
        let history = |cursor| {
            let records = ["a", "b", "c", "d"]
                .into_iter()
                .enumerate()
                .map(|(index, id)| HistoryRecord {
                    receipt: Receipt {
                        scheduled_at: ScheduleInstant::from_epoch_millis(0).unwrap(),
                        // In this fixture the most recently appended receipt has the earliest clock value.
                        delivered_at: ScheduleInstant::from_epoch_millis(10 - index as i64)
                            .unwrap(),
                        message_id: id.into(),
                        target_session_id: Some("target".into()),
                    },
                    prompt: None,
                })
                .collect();
            history_page(
                DeliveryHistory {
                    records,
                    earlier_records_unavailable: false,
                    earlier_records_pruned: false,
                },
                history_request("task", 2.0, cursor),
                2,
                RetentionBounds::new(30, 200).unwrap(),
            )
        };
        let HistoryReply::Page(first) = history(None) else {
            panic!("first page missing")
        };
        assert_eq!(
            first
                .f_records
                .iter()
                .map(|item| item.f_messageId.value().clone())
                .collect::<Vec<_>>(),
            [WireText::from("d"), WireText::from("c")]
        );
        assert!(
            matches!(first.f_nextBefore, MaybeMissing::Present(id) if id.value() == &WireText::from("c"))
        );
        let HistoryReply::Page(second) = history(Some("c")) else {
            panic!("second page missing")
        };
        assert_eq!(
            second
                .f_records
                .iter()
                .map(|item| item.f_messageId.value().clone())
                .collect::<Vec<_>>(),
            [WireText::from("b"), WireText::from("a")]
        );
        assert!(second.f_nextBefore.is_missing());
        let HistoryReply::Page(empty) = history(Some("a")) else {
            panic!("empty page missing")
        };
        assert!(empty.f_records.is_empty());
        assert!(matches!(history(Some("missing")), HistoryReply::Miss(miss)
            if miss.f_code == N_29_T_ScheduleDeliveryHistoryMiss_f_code::V1));
    }

    #[tokio::test]
    #[cfg_attr(
        not(windows),
        ignore = "Schedule receipt storage is verified on Windows"
    )]
    async fn task_write_advances_and_prunes_history_on_both_backends() {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(
            root.path().join("state.db"),
            JournalMode::parse("wal").unwrap(),
        )
        .unwrap();
        let unit = open_sqlite_unit(&db).unwrap();
        let task = json!({
            "target": {"kind":"new_once","sessionId":"reserved"},
            "record": {
                "id":"task", "kind":"every", "title":"Reminder", "prompt":"Keep the original prompt",
                "everySeconds":60, "scheduledAt":"2026-12-12T00:01:00.000Z",
            },
            "lastDelivery": {
                "scheduledAt":"2026-12-12T00:00:00.000Z",
                "deliveredAt":"2026-12-12T00:00:02.000Z", "messageId":"prior",
            },
            "updatedAt":"2026-12-12T00:01:04.000Z",
        });
        fs::write(root.path().join("schedule.json"), serde_json::to_vec(&json!({
            "unit":{"name":"schedule","version":1}, "tables":{"tasks":{"task":task}}, "global":null,
        })).unwrap()).unwrap();
        unit.put_record(
            TABLE,
            "task",
            &serde_json::value::to_raw_value(&task).unwrap(),
        )
        .unwrap();
        for storage in [
            DomainStorage::Json(root.path().into()),
            DomainStorage::MountedSqlite(unit),
        ] {
            let activity = ScheduleActivity::from_storage(
                storage,
                ScheduleConfig {
                    retention: RetentionBounds::new(30, 1).unwrap(),
                    ..ScheduleConfig::default()
                },
            )
            .unwrap();
            let candidate = activity
                .delivery_candidate("task".into())
                .await
                .unwrap()
                .unwrap();
            let stale = activity
                .delivery_candidate("task".into())
                .await
                .unwrap()
                .unwrap();
            let acknowledged = AcknowledgedReminder {
                session_id: "reserved".into(),
                message_id: "next".into(),
                delivered_at: ScheduleInstant::parse("2026-12-12T00:01:03.000Z").unwrap(),
            };
            let due = candidate.timing().scheduled_at;
            let next = ScheduleInstant::parse("2026-12-12T00:02:00.000Z").unwrap();
            activity
                .commit_delivery(
                    candidate,
                    &acknowledged,
                    DeliveryKind::Timed(Occurrence {
                        due,
                        next: Some(next),
                    }),
                )
                .await
                .unwrap();
            assert!(activity
                .commit_delivery(stale, &acknowledged, DeliveryKind::Manual(due),)
                .await
                .is_err());
            let current = activity
                .delivery_candidate("task".into())
                .await
                .unwrap()
                .unwrap();
            assert_eq!(current.timing().scheduled_at, next);
            let saved: serde_json::Value = serde_json::from_str(current.raw.get()).unwrap();
            assert_eq!(saved["target"]["kind"], "session");
            assert_eq!(saved["updatedAt"], "2026-12-12T00:01:04.001Z");
            assert_eq!(saved["lastDelivery"]["messageId"], "next");
            assert_eq!(
                saved["deliveryHistory"]["records"]
                    .as_array()
                    .unwrap()
                    .len(),
                1
            );
            assert_eq!(
                saved["deliveryHistory"]["records"][0]["prompt"],
                "Keep the original prompt"
            );
            assert_eq!(saved["deliveryHistory"]["earlierRecordsPruned"], true);
            let HistoryReply::Page(page) = activity
                .history(history_request("task", 1.0, None))
                .await
                .unwrap()
            else {
                panic!("stored delivery history missing")
            };
            assert_eq!(
                page.f_records[0].f_messageId.value(),
                &WireText::from("next")
            );
            assert_eq!(page.f_retention.f_records.get(), 1.0);
            assert!(matches!(
                activity
                    .history(history_request("missing", 101.0, None))
                    .await,
                Err(HistoryError::InvalidLimit)
            ));
            activity.close().unwrap();
        }
    }

    #[tokio::test]
    #[cfg_attr(
        not(windows),
        ignore = "Schedule storage and quit inspection are verified on Windows"
    )]
    async fn both_backends_report_only_active_existing_destinations() {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(
            root.path().join("state.db"),
            JournalMode::parse("wal").unwrap(),
        )
        .unwrap();
        let unit = open_sqlite_unit(&db).unwrap();
        let mut rows = serde_json::Map::new();
        for (key, target) in [
            ("legacy", json!({"sessionId":"first"})),
            ("once", json!({"target":{"kind":"new_once"}})),
            ("new", json!({"target":{"kind":"new"}, "sessionId":"never"})),
            (
                "paused",
                json!({"target":{"kind":"session","sessionId":"never"}, "status":"paused"}),
            ),
        ] {
            let mut task = target.as_object().unwrap().clone();
            task.insert(
                "record".into(),
                json!({
                    "kind":"at", "id":key, "title":"Reminder", "prompt":"Follow up",
                    "scheduledAt":"2026-12-12T00:00:00.000Z",
                }),
            );
            unit.put_record(TABLE, key, &serde_json::value::to_raw_value(&task).unwrap())
                .unwrap();
            rows.insert(key.into(), task.into());
        }
        fs::write(
            root.path().join("schedule.json"),
            serde_json::to_vec(&json!({
                "unit":{"name":"schedule","version":1}, "tables":{"tasks":rows}, "global":null,
            }))
            .unwrap(),
        )
        .unwrap();
        let reserved = default_destination(&"once".into());
        for storage in [
            DomainStorage::Json(root.path().into()),
            DomainStorage::MountedSqlite(unit),
        ] {
            let activity =
                ScheduleActivity::from_storage(storage, ScheduleConfig::default()).unwrap();
            assert_eq!(activity.kinds(&"first".into()).await.unwrap(), [DOMAIN]);
            assert_eq!(activity.kinds(&reserved).await.unwrap(), [DOMAIN]);
            assert!(activity.kinds(&"never".into()).await.unwrap().is_empty());
            let catalog = to_value(activity.catalog().await.unwrap()).unwrap();
            let order: Vec<_> = catalog
                .as_array()
                .unwrap()
                .iter()
                .map(|entry| entry["id"].as_str().unwrap())
                .collect();
            assert_eq!(order, ["legacy", "new", "once", "paused"]);
            let request = serde_json::from_str(r#"{"active":true,"limit":1,"offset":1}"#).unwrap();
            let page = to_value(activity.list(request).await.unwrap()).unwrap();
            assert_eq!(page["items"][0]["id"], "new");
            assert_eq!(page["total"].as_f64(), Some(3.0));
            let request = serde_json::from_str(r#"{"id":"missing"}"#).unwrap();
            assert!(matches!(
                activity.view(request).await.unwrap(),
                ViewReply::Miss(_)
            ));
            let request = serde_json::from_str(r#"{"limit":0}"#).unwrap();
            assert!(matches!(
                activity.list(request).await,
                Err(CatalogError::InvalidBounds)
            ));
            activity.close().unwrap();
        }
    }
}
