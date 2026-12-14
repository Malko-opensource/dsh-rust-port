//! Storage hub naming (`packages/storage/storage/src/index.ts`): the lifecycle service key a
//! named storage backend plugin provides. The hub's Cordis service itself (backend registry,
//! mounted data forms) is the runtime's `sqlite_storage` store in this port.

/// `storageBackendServiceKey`: `storage.backend.<name>`.
pub fn storage_backend_service_key(name: &str) -> String {
    format!("storage.backend.{name}")
}
