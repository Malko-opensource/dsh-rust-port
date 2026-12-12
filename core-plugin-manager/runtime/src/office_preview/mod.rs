//! Session-authorized Office-to-PDF previews. The mounted filesystem supplies source
//! authority, and the deployment's LibreOffice Kit renders private temporary files.
mod contract;
mod output;
mod queue;

pub use crate::contracts::port_types_62812a51278a::{
    T_OfficeExtension as Extension, T_OfficeKitErrorCode as Reason, T_OfficeKitPriority as Priority,
};
use crate::{remote_failure::RemoteFailure, wire::WireText};
use serde::Serialize;
use std::{
    collections::HashMap,
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};

pub use output::{read_output, read_pdf, read_png, OutputError};
pub use queue::Limits;

#[derive(Default)]
struct CancelState {
    cancelled: AtomicBool,
    tickets: Mutex<HashMap<uuid::Uuid, queue::Ticket>>,
}

#[derive(Clone, Default)]
pub struct Cancellation(Arc<CancelState>);

struct RegisteredTicket<'a>(&'a Cancellation, uuid::Uuid);
impl Drop for RegisteredTicket<'_> {
    fn drop(&mut self) {
        let ticket = self.0 .0.tickets.lock().unwrap().remove(&self.1);
        drop(ticket);
    }
}

impl Cancellation {
    pub fn cancel(&self) {
        let tickets = {
            let mut tickets = self.0.tickets.lock().unwrap();
            self.0.cancelled.store(true, Ordering::Release);
            std::mem::take(&mut *tickets)
        };
        // Remove this reader from each shared job before cancel() returns.
        drop(tickets);
    }
    pub fn is_cancelled(&self) -> bool {
        self.0.cancelled.load(Ordering::Acquire)
    }
    fn attach(&self, ticket: queue::Ticket) -> Result<RegisteredTicket<'_>> {
        let mut tickets = self.0.tickets.lock().unwrap();
        active(&|| self.is_cancelled())?;
        let id = uuid::Uuid::new_v4();
        tickets.insert(id, ticket);
        Ok(RegisteredTicket(self, id))
    }
}

pub type CancelCheck<'a> = dyn Fn() -> bool + Sync + 'a;
pub type Result<T> = std::result::Result<T, Failure>;

#[derive(Clone, Debug)]
pub enum Failure {
    Render(Reason),
    Remote(Arc<RemoteFailure>),
    Cancelled,
}

impl Failure {
    /// Serialize on the same Remote carrier as the filesystem and gateway.
    pub fn into_ipc(self) -> String {
        use crate::remote_details::{D_document_render_failed, D_gateway_cancelled, RemoteDetails};
        match self {
            Self::Remote(failure) => serde_json::to_string(&*failure).unwrap(),
            Self::Cancelled => RemoteFailure {
                message: contract::CANCELLED.into(),
                failure: RemoteDetails::gateway_cancelled(D_gateway_cancelled {}),
            }
            .into_ipc(),
            Self::Render(code) => RemoteFailure {
                message: contract::FAILED.into(),
                failure: RemoteDetails::document_render_failed(D_document_render_failed {
                    f_reason: serde_json::from_value(serde_json::to_value(code).unwrap())
                        .expect("Office error is a declared document-render reason"),
                }),
            }
            .into_ipc(),
        }
    }
}
impl From<Reason> for Failure {
    fn from(value: Reason) -> Self {
        Self::Render(value)
    }
}
impl From<RemoteFailure> for Failure {
    fn from(value: RemoteFailure) -> Self {
        Self::Remote(Arc::new(value))
    }
}
fn active(cancelled: &CancelCheck<'_>) -> Result<()> {
    if cancelled() {
        Err(Failure::Cancelled)
    } else {
        Ok(())
    }
}

#[derive(Clone)]
pub struct Scope {
    pub session_id: WireText,
    pub workspace_root: WireText,
}
#[derive(Clone, Debug)]
pub struct FileStat {
    pub absolute_path: WireText,
    pub version: WireText,
    pub bytes: Option<u64>,
}
impl FileStat {
    fn ensure_current(&self, other: &Self) -> Result<()> {
        if self.absolute_path != other.absolute_path || self.version != other.version {
            return Err(Reason::V_source_changed.into());
        }
        Ok(())
    }
}

/// These operations must address the session's composed filesystem. A successful
/// probe performs the actual read, including on a cache hit and for an empty file.
pub trait WorkspaceFiles: Send + Sync {
    fn read_range(
        &self,
        scope: &Scope,
        path: &WireText,
        offset: u64,
        length: usize,
        cancelled: &CancelCheck<'_>,
    ) -> Result<FileStat>;
    fn stat(&self, scope: &Scope, path: &WireText, cancelled: &CancelCheck<'_>)
        -> Result<FileStat>;
    /// Resolve and stat the requested file again under this session's authority.
    /// A missing or nonregular target returns None. Preserve authorization errors.
    fn resolve_file(
        &self,
        scope: &Scope,
        path: &WireText,
        cancelled: &CancelCheck<'_>,
    ) -> Result<Option<Box<dyn ResolvedFile>>>;
}

pub enum ReadFailure {
    TooLarge,
    Other(Failure),
}
pub trait ResolvedFile {
    /// Process path and version from the same resolved target used by read.
    fn stat(&self) -> &FileStat;
    fn read(
        &self,
        limit: u64,
        cancelled: &CancelCheck<'_>,
    ) -> std::result::Result<Vec<u8>, ReadFailure>;
}

/// Failure shape at the external Kit boundary. Already classified provider errors
/// and raw engine codes follow distinct branches in the Host.
#[derive(Debug)]
pub enum KitFailure {
    Provider(Reason),
    Code(String),
    InvalidArgument,
    Other,
}
impl From<KitFailure> for Failure {
    fn from(error: KitFailure) -> Self {
        Self::Render(match error {
            KitFailure::Provider(reason) => reason,
            KitFailure::Code(code) => contract::engine_reason(&code),
            KitFailure::InvalidArgument => Reason::V_invalid_request,
            KitFailure::Other => Reason::V_failed,
        })
    }
}

/// Each call uses a converter capable of running concurrently up to the configured
/// limit. Return only after the engine has stopped using both paths, even on abort.
pub trait KitRenderer: Send + Sync {
    fn render(
        &self,
        input: &Path,
        output: &Path,
        cancelled: &CancelCheck<'_>,
    ) -> std::result::Result<Vec<WireText>, KitFailure>;
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderedDocument {
    pub absolute_path: WireText,
    pub version: WireText,
    pub offset: u64,
    pub eof: bool,
    pub bytes: usize,
    pub data: Vec<u8>,
    pub missing_fonts: Vec<WireText>,
    pub generation: String,
}

#[derive(Clone)]
struct Source {
    files: Arc<dyn WorkspaceFiles>,
    scope: Scope,
    path: WireText,
    stat: FileStat,
    extension: Extension,
    alias: String,
}
impl Source {
    fn read(&self, limit: u64, cancelled: &CancelCheck<'_>) -> Result<Vec<u8>> {
        let target = self
            .files
            .resolve_file(&self.scope, &self.path, cancelled)?
            .ok_or(Reason::V_source_changed)?;
        self.stat.ensure_current(target.stat())?;
        let bytes = match target.read(limit, cancelled) {
            Ok(bytes) => bytes,
            Err(ReadFailure::TooLarge) => {
                self.stat.ensure_current(&self.files.stat(
                    &self.scope,
                    &self.path,
                    cancelled,
                )?)?;
                return Err(Reason::V_input_too_large.into());
            }
            Err(ReadFailure::Other(error)) => return Err(error),
        };
        active(cancelled)?;
        self.stat
            .ensure_current(&self.files.stat(&self.scope, &self.path, cancelled)?)?;
        if bytes.len() as u64 > limit {
            return Err(Reason::V_input_too_large.into());
        }
        Ok(bytes)
    }
}

fn extension(path: &WireText) -> Result<Extension> {
    let mut units = &path.0[..];
    // Node's win32.extname skips the drive prefix and ignores trailing separators.
    if cfg!(windows)
        && units.len() >= 2
        && units[1] == b':' as u16
        && units[0] <= 127
        && (units[0] as u8).is_ascii_alphabetic()
    {
        units = &units[2..];
    }
    let sep = |c: &u16| *c == 47 || cfg!(windows) && *c == 92;
    let name = units
        .rsplit(sep)
        .find(|part| !part.is_empty())
        .unwrap_or(&[]);
    let suffix = name
        .iter()
        .rposition(|c| *c == 46)
        .filter(|i| *i > 0)
        .and_then(|i| String::from_utf16(&name[i + 1..]).ok());
    Extension::ALL
        .iter()
        .copied()
        .find(|e| {
            suffix
                .as_ref()
                .is_some_and(|s| e.as_str().eq_ignore_ascii_case(s))
        })
        .ok_or(Reason::V_unsupported_format.into())
}

#[derive(Clone)]
pub struct OfficePreview {
    files: Option<Arc<dyn WorkspaceFiles>>,
    queue: Arc<queue::Queue>,
    lifetime: Cancellation,
}
impl OfficePreview {
    pub fn new(
        files: Option<Arc<dyn WorkspaceFiles>>,
        renderer: Arc<dyn KitRenderer>,
        limits: Limits,
    ) -> std::result::Result<Self, String> {
        Ok(Self {
            files,
            queue: queue::Queue::new(renderer, limits)?,
            lifetime: Cancellation::default(),
        })
    }

    pub fn generation(&self, signal: &Cancellation) -> Result<&str> {
        active(&|| signal.is_cancelled())?;
        Ok(&self.queue.generation)
    }

    /// Scope comes from the workspaceFileScope lookup. It is never decoded from
    /// caller-controlled root/path metadata.
    pub async fn render(
        &self,
        scope: Scope,
        path: WireText,
        priority: Priority,
        signal: &Cancellation,
    ) -> Result<RenderedDocument> {
        let _request = self.queue.begin_request()?;
        let cancelled = || signal.is_cancelled() || self.lifetime.is_cancelled();
        let result = self.render_file(scope, path, priority, signal).await;
        active(&cancelled)?;
        result
    }

    async fn render_file(
        &self,
        scope: Scope,
        path: WireText,
        priority: Priority,
        signal: &Cancellation,
    ) -> Result<RenderedDocument> {
        active(&|| signal.is_cancelled() || self.lifetime.is_cancelled())?;
        let extension = extension(&path)?;
        let files = self.files.clone().ok_or(Reason::V_unavailable)?;
        let lease = self.queue.begin_request()?;
        let caller = signal.clone();
        let lifetime = self.lifetime.clone();
        let source = tokio::task::spawn_blocking(move || {
            let _lease = lease;
            let cancelled = || caller.is_cancelled() || lifetime.is_cancelled();
            active(&cancelled)?;
            let authorized = files.read_range(
                &scope,
                &path,
                contract::PROBE_OFFSET,
                contract::PROBE_LENGTH,
                &cancelled,
            )?;
            let stat = files.stat(&scope, &path, &cancelled)?;
            stat.ensure_current(&authorized)?;
            active(&cancelled)?;
            let locator = serde_json::to_string(&[
                &scope.session_id,
                &scope.workspace_root,
                &stat.absolute_path,
            ])
            .unwrap();
            let alias = serde_json::to_string(&(
                locator,
                &stat.version,
                extension.as_str(),
                contract::PDF_OPERATION,
            ))
            .unwrap();
            Ok::<_, Failure>(Source {
                files,
                scope,
                path,
                stat,
                extension,
                alias,
            })
        })
        .await
        .map_err(|_| Failure::from(Reason::V_failed))??;
        let stat = source.stat.clone();
        active(&|| signal.is_cancelled() || self.lifetime.is_cancelled())?;
        let result = self.queue.read(source, priority, signal).await?;
        Ok(RenderedDocument {
            absolute_path: stat.absolute_path,
            version: stat.version,
            offset: 0,
            eof: true,
            bytes: result.data.len(),
            data: result.data.clone(),
            missing_fonts: result.fonts.clone(),
            generation: self.queue.generation.clone(),
        })
    }

    pub async fn dispose(&self) {
        self.lifetime.cancel();
        self.queue.close().await;
    }
}
