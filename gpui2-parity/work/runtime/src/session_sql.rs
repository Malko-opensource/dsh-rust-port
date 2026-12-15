// Generated from the pinned SQLite Session registry and storage declarations.
pub const WARM_RETRY_MS: u64 = 50;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SqlFile {
    SchemaV1,
    SchemaV2,
    SchemaV3,
    Upgrade1To2TableNames,
    Upgrade1To2RetireV1Objects,
    Upgrade1To2SegmentsParentsFirst,
    Upgrade1To2InsertSegment,
    Upgrade1To2InsertSessions,
    Upgrade1To2FramesBySegment,
    Upgrade1To2OrphanFrames,
    Upgrade1To2InsertEvent,
    Upgrade1To2CreateFramesSetAside,
    Upgrade1To2SetAsideFrames,
    Upgrade1To2DropV1Tables,
    Upgrade2To3TableNames,
    Upgrade2To3AddColdStorage,
    StoreTableNames,
    StoreObjectNames,
    StoreHasStatistics,
    StoreAnalyze,
    StoreReoptimize,
    StoreCheckpoint,
    StoreVacuum,
    StoreAnyEvent,
    StoreSessionById,
    StoreSessions,
    StoreSegmentById,
    StoreSegmentAncestors,
    StoreForkAttachment,
    StoreInsertSegment,
    StoreInsertSession,
    StoreInsertEvent,
    StoreEventsInRange,
    ColdCandidates,
    ColdArchiveBySession,
    ColdTouch,
    ColdRecord,
    ColdEvict,
    ColdRestore,
    ColdForget,
    DerivedCreateRegistry,
    DerivedMarkUnmaintainedBehind,
    DerivedRegisteredVersions,
    DerivedRecordDerivation,
    DerivedTablesBehind,
    DerivedEventsAfter,
    DerivedAdvanceCursor,
    DerivedSessionTools,
}
pub const SQL_FILES: &[SqlFile] = &[
    SqlFile::SchemaV1,
    SqlFile::SchemaV2,
    SqlFile::SchemaV3,
    SqlFile::Upgrade1To2TableNames,
    SqlFile::Upgrade1To2RetireV1Objects,
    SqlFile::Upgrade1To2SegmentsParentsFirst,
    SqlFile::Upgrade1To2InsertSegment,
    SqlFile::Upgrade1To2InsertSessions,
    SqlFile::Upgrade1To2FramesBySegment,
    SqlFile::Upgrade1To2OrphanFrames,
    SqlFile::Upgrade1To2InsertEvent,
    SqlFile::Upgrade1To2CreateFramesSetAside,
    SqlFile::Upgrade1To2SetAsideFrames,
    SqlFile::Upgrade1To2DropV1Tables,
    SqlFile::Upgrade2To3TableNames,
    SqlFile::Upgrade2To3AddColdStorage,
    SqlFile::StoreTableNames,
    SqlFile::StoreObjectNames,
    SqlFile::StoreHasStatistics,
    SqlFile::StoreAnalyze,
    SqlFile::StoreReoptimize,
    SqlFile::StoreCheckpoint,
    SqlFile::StoreVacuum,
    SqlFile::StoreAnyEvent,
    SqlFile::StoreSessionById,
    SqlFile::StoreSessions,
    SqlFile::StoreSegmentById,
    SqlFile::StoreSegmentAncestors,
    SqlFile::StoreForkAttachment,
    SqlFile::StoreInsertSegment,
    SqlFile::StoreInsertSession,
    SqlFile::StoreInsertEvent,
    SqlFile::StoreEventsInRange,
    SqlFile::ColdCandidates,
    SqlFile::ColdArchiveBySession,
    SqlFile::ColdTouch,
    SqlFile::ColdRecord,
    SqlFile::ColdEvict,
    SqlFile::ColdRestore,
    SqlFile::ColdForget,
    SqlFile::DerivedCreateRegistry,
    SqlFile::DerivedMarkUnmaintainedBehind,
    SqlFile::DerivedRegisteredVersions,
    SqlFile::DerivedRecordDerivation,
    SqlFile::DerivedTablesBehind,
    SqlFile::DerivedEventsAfter,
    SqlFile::DerivedAdvanceCursor,
    SqlFile::DerivedSessionTools,
];
impl SqlFile {
    pub fn name(self) -> &'static str { match self {
        Self::SchemaV1 => "schema/v1",
        Self::SchemaV2 => "schema/v2",
        Self::SchemaV3 => "schema/v3",
        Self::Upgrade1To2TableNames => "upgrade/1-to-2/table-names",
        Self::Upgrade1To2RetireV1Objects => "upgrade/1-to-2/retire-v1-objects",
        Self::Upgrade1To2SegmentsParentsFirst => "upgrade/1-to-2/segments-parents-first",
        Self::Upgrade1To2InsertSegment => "upgrade/1-to-2/insert-segment",
        Self::Upgrade1To2InsertSessions => "upgrade/1-to-2/insert-sessions",
        Self::Upgrade1To2FramesBySegment => "upgrade/1-to-2/frames-by-segment",
        Self::Upgrade1To2OrphanFrames => "upgrade/1-to-2/orphan-frames",
        Self::Upgrade1To2InsertEvent => "upgrade/1-to-2/insert-event",
        Self::Upgrade1To2CreateFramesSetAside => "upgrade/1-to-2/create-frames-set-aside",
        Self::Upgrade1To2SetAsideFrames => "upgrade/1-to-2/set-aside-frames",
        Self::Upgrade1To2DropV1Tables => "upgrade/1-to-2/drop-v1-tables",
        Self::Upgrade2To3TableNames => "upgrade/2-to-3/table-names",
        Self::Upgrade2To3AddColdStorage => "upgrade/2-to-3/add-cold-storage",
        Self::StoreTableNames => "store/table-names",
        Self::StoreObjectNames => "store/object-names",
        Self::StoreHasStatistics => "store/has-statistics",
        Self::StoreAnalyze => "store/analyze",
        Self::StoreReoptimize => "store/reoptimize",
        Self::StoreCheckpoint => "store/checkpoint",
        Self::StoreVacuum => "store/vacuum",
        Self::StoreAnyEvent => "store/any-event",
        Self::StoreSessionById => "store/session-by-id",
        Self::StoreSessions => "store/sessions",
        Self::StoreSegmentById => "store/segment-by-id",
        Self::StoreSegmentAncestors => "store/segment-ancestors",
        Self::StoreForkAttachment => "store/fork-attachment",
        Self::StoreInsertSegment => "store/insert-segment",
        Self::StoreInsertSession => "store/insert-session",
        Self::StoreInsertEvent => "store/insert-event",
        Self::StoreEventsInRange => "store/events-in-range",
        Self::ColdCandidates => "cold/candidates",
        Self::ColdArchiveBySession => "cold/archive-by-session",
        Self::ColdTouch => "cold/touch",
        Self::ColdRecord => "cold/record",
        Self::ColdEvict => "cold/evict",
        Self::ColdRestore => "cold/restore",
        Self::ColdForget => "cold/forget",
        Self::DerivedCreateRegistry => "derived/create-registry",
        Self::DerivedMarkUnmaintainedBehind => "derived/mark-unmaintained-behind",
        Self::DerivedRegisteredVersions => "derived/registered-versions",
        Self::DerivedRecordDerivation => "derived/record-derivation",
        Self::DerivedTablesBehind => "derived/tables-behind",
        Self::DerivedEventsAfter => "derived/events-after",
        Self::DerivedAdvanceCursor => "derived/advance-cursor",
        Self::DerivedSessionTools => "derived/session-tools",
    }}
    pub fn text(self) -> Result<&'static str,String> {
        let name=self.name();
        let path=format!("packages/session/session-persistence-sqlite/resources/sql/{name}.sql");
        crate::package_resources::bytes(&path).ok().and_then(|b|std::str::from_utf8(b).ok()).ok_or_else(||format!("SQL file \"resources/sql/{name}.sql\" of the SQLite Session persistence package cannot be read"))
    }
}
pub const APPLICATION_ID: i64 = 1146310723;
pub const SCHEMA_VERSION: i64 = 3;
pub const SQLITE_SESSION_FORMAT_VERSION: u64 = 4;
pub const EVENT_CODEC_JSON: i64 = 0;
pub const EVENT_CODEC_ZSTD: i64 = 1;
pub const EVENT_CODEC_UNREADABLE: i64 = 255;
pub const COMPRESS_MIN_LENGTH: usize = 1024;
pub const FRAME_CODEC_ZSTD: i64 = 1;
pub const EVENT_CODEC_COLD: i64 = 254;
pub const MAX_ARCHIVE_BYTES: usize = 268435456;
pub const MAX_COMPRESSED_BYTES: usize = 269484032;
pub const BUSY_TIMEOUT_MS: u64 = 5000;
pub const ARCHIVE_INTERVAL_MS: u64 = 3600000;
pub const REBUILD_BUSY_RETRY_MS: u64 = 1000;
pub const REBUILD_CHUNK_EVENTS: i64 = 500;
pub const FRAME_TABLES: &[&str] = &["frames", "traces", "segments", "segment_ancestors"];
pub const V2_TABLES: &[&str] = &["events", "segment_paths", "segments", "sessions"];
pub const ROW_COMPRESSION_LEVEL: i32 = 3;
pub const ROW_CHECKSUM: bool = true;
pub const UNREADABLE_TYPE: &str = "storage/unreadable";
#[derive(Clone,Copy)]
pub enum Migration { Frames, Cold }
pub const MIGRATIONS: &[(i64,i64,Migration)] = &[
    (1,2,Migration::Frames),
    (2,3,Migration::Cold),
];
pub const TABLES: &[&str] = &["events", "segment_paths", "segments", "sessions", "cold_segments"];
