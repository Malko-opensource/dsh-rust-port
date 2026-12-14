//! Local document Remote carrier. Each request is single-use and lives in the
//! primary document generation that issued it. File lookups also require its
//! admitted, still-open history resource.
use crate::{shell_navigation, shell_window, backend};
use ported_runtime::{
    office_preview::{Cancellation, Failure, Priority, RenderedDocument, Scope},
    remote_details::{D_RemoteAccessDeniedDetails, D_TypertGatewayFaultDetails, RemoteDetails},
    remote_failure::RemoteFailure,
    wire::{MaybeMissing, WireMap, WireRecord, WireText},
    workspace_files::{
        ByteReadOptions, ChangeStream, SearchRequest, TextRange, WorkspaceBytes, WorkspaceStat,
    },
};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::value::RawValue;
use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
};
use tauri::{ipc::Response, Manager, Webview};
use uuid::Uuid;

type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Endpoint {
    Generation,
    Render,
    Stat,
    List,
    Search,
    Text,
    Watch,
    Read,
}
impl Endpoint {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "officeKit/generation" => Ok(Self::Generation),
            "officeKit/render" => Ok(Self::Render),
            "workspaceFiles/list" => Ok(Self::List),
            "workspaceFiles/search" => Ok(Self::Search),
            "workspaceFiles/stat" => Ok(Self::Stat),
            "workspaceFiles/read" => Ok(Self::Text),
            "workspaceFiles/changes" => Ok(Self::Watch),
            "workspaceFiles/readBytes" => Ok(Self::Read),
            _ => Err(RemoteFailure::bad_request("Unknown document endpoint").into_ipc()),
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Generation => "officeKit/generation",
            Self::Render => "officeKit/render",
            Self::List => "workspaceFiles/list",
            Self::Search => "workspaceFiles/search",
            Self::Stat => "workspaceFiles/stat",
            Self::Text => "workspaceFiles/read",
            Self::Watch => "workspaceFiles/changes",
            Self::Read => "workspaceFiles/readBytes",
        }
    }
    fn fault(
        self,
        reason: fn(D_TypertGatewayFaultDetails) -> RemoteDetails,
        message: &str,
        field: Option<&str>,
    ) -> String {
        let endpoint = self.name();
        RemoteFailure {
            message: format!("typert gateway: {endpoint}: {message}")
                .as_str()
                .into(),
            failure: reason(D_TypertGatewayFaultDetails {
                f_endpoint: endpoint.into(),
                f_field: field
                    .map(|s| MaybeMissing::Present(s.into()))
                    .unwrap_or_default(),
            }),
        }
        .into_ipc()
    }
    fn unavailable(self, service: &str) -> String {
        self.fault(
            RemoteDetails::gateway_service_unavailable,
            &format!("active Service \"{service}\" is unavailable"),
            None,
        )
    }
    fn denied(self) -> String {
        let endpoint = self.name();
        RemoteFailure {
            message: format!("remote access: {endpoint}: access denied (resource-invalid)")
                .as_str()
                .into(),
            failure: RemoteDetails::remote_access_denied(D_RemoteAccessDeniedDetails {
                f_action: endpoint.into(),
                f_reason: "resource-invalid".into(),
            }),
        }
        .into_ipc()
    }
}

#[derive(Clone)]
struct Call {
    endpoint: Endpoint,
    lease: Option<u32>,
    session: Option<WireText>,
    signal: Cancellation,
    stream: Option<Arc<ChangeStream>>,
}
struct Entry {
    call: Call,
    started: bool,
}
#[derive(Default)]
struct Registry {
    epoch: u64,
    histories: HashSet<u32>,
    pending: HashMap<String, Entry>,
}
#[derive(Default)]
pub(crate) struct Requests(Mutex<Registry>);

impl Requests {
    pub(crate) fn epoch(&self) -> u64 {
        self.0.lock().unwrap().epoch
    }
    pub(crate) fn open_history(&self, epoch: u64, lease: u32) -> bool {
        let mut state = self.0.lock().unwrap();
        if state.epoch != epoch {
            return false;
        }
        state.histories.insert(lease)
    }
    pub(crate) fn reset(&self) -> HashSet<u32> {
        let mut state = self.0.lock().unwrap();
        state.epoch = state.epoch.wrapping_add(1);
        let histories = std::mem::take(&mut state.histories);
        let pending = std::mem::take(&mut state.pending);
        drop(state);
        Self::close_entries(pending.into_values());
        histories
    }
    pub(crate) fn close_history(&self, lease: u32) {
        let mut state = self.0.lock().unwrap();
        state.histories.remove(&lease);
        let ids: Vec<_> = state
            .pending
            .iter()
            .filter(|(_, entry)| entry.call.lease == Some(lease))
            .map(|(id, _)| id.clone())
            .collect();
        let removed: Vec<_> = ids
            .into_iter()
            .filter_map(|id| state.pending.remove(&id))
            .collect();
        drop(state);
        Self::close_entries(removed.into_iter());
    }
    fn close_entries(entries: impl Iterator<Item = Entry>) {
        let mut streams = Vec::new();
        for entry in entries {
            entry.call.signal.cancel();
            if let Some(stream) = entry.call.stream {
                stream.cancel();
                streams.push(stream);
            }
        }
        for stream in streams {
            if let Err(error) = stream.close() {
                eprintln!("Workspace watch cleanup: {}", error.into_ipc());
            }
        }
    }
    fn begin(
        &self,
        epoch: u64,
        endpoint: Endpoint,
        lease: Option<u32>,
        session: Option<WireText>,
    ) -> Result<String> {
        let mut state = self.0.lock().unwrap();
        if state.epoch != epoch {
            return Err(cancelled());
        }
        if lease.is_some_and(|id| !state.histories.contains(&id))
            || lease.is_some() != session.is_some()
            || endpoint != Endpoint::Generation && session.is_none()
        {
            return Err(endpoint.denied());
        }
        let id = Uuid::new_v4().to_string();
        state.pending.insert(
            id.clone(),
            Entry {
                call: Call {
                    endpoint,
                    lease,
                    session,
                    signal: Cancellation::default(),
                    stream: (endpoint == Endpoint::Watch)
                        .then(|| Arc::new(ChangeStream::default())),
                },
                started: false,
            },
        );
        Ok(id)
    }
    fn start(&self, id: &str) -> Result<Call> {
        self.claim(id, false)
    }
    fn claim(&self, id: &str, streaming: bool) -> Result<Call> {
        let mut state = self.0.lock().unwrap();
        let entry = state.pending.get_mut(id).ok_or_else(cancelled)?;
        if entry.call.signal.is_cancelled() {
            return Err(cancelled());
        }
        if entry.call.stream.is_some() != streaming {
            return Err(RemoteFailure::bad_request("Wrong document method mode").into_ipc());
        }
        if entry.started {
            return Err(RemoteFailure::bad_request("Document request already started").into_ipc());
        }
        entry.started = true;
        Ok(entry.call.clone())
    }
    fn finish(&self, id: &str) -> bool {
        self.0.lock().unwrap().pending.remove(id).is_some()
    }
    fn release_pull(&self, id: &str) -> bool {
        if let Some(entry) = self.0.lock().unwrap().pending.get_mut(id) {
            entry.started = false;
            !entry.call.signal.is_cancelled()
        } else {
            false
        }
    }
    fn end(&self, id: &str) -> Option<Arc<ChangeStream>> {
        let mut state = self.0.lock().unwrap();
        let entry = state.pending.get(id)?;
        entry.call.signal.cancel();
        if let Some(stream) = &entry.call.stream {
            stream.cancel();
            return Some(stream.clone());
        }
        state.pending.remove(id);
        None
    }
}

fn cancelled() -> String {
    Failure::Cancelled.into_ipc()
}
fn internal(error: impl std::fmt::Display) -> String {
    RemoteFailure::internal(&error.to_string()).into_ipc()
}

pub(crate) fn trusted(view: &Webview) -> Result<()> {
    if cfg!(windows) && view.label() == "main" && view.window().label() == "main" {
        let url = view.url().map_err(internal)?;
        if matches!(url.path(), "/" | "/index.html")
            && shell_navigation::route(&url, shell_window::local_scheme(view.app_handle()))
                == shell_navigation::Route::App
        {
            return Ok(());
        }
    }
    Err(RemoteFailure::bad_request("Unknown document window").into_ipc())
}

fn history(view: &Webview, id: u32, endpoint: Endpoint) -> Result<WireText> {
    let host = backend::access(view).map_err(internal)?;
    let handle = crate::session_lease(view, id, &host).map_err(|_| endpoint.denied())?;
    if handle.header.id.0.is_empty() {
        return Err(endpoint.denied());
    }
    Ok(handle.header.id.clone())
}

#[tauri::command]
pub(crate) fn native_document_begin(
    webview: Webview,
    lease: Option<u32>,
    endpoint: String,
) -> Result<String> {
    trusted(&webview)?;
    let owner = webview.state::<Requests>();
    let epoch = owner.epoch();
    let _host = backend::access(&webview).map_err(internal)?;
    let endpoint = Endpoint::parse(&endpoint)?;
    let session = lease
        .map(|id| history(&webview, id, endpoint))
        .transpose()?;
    owner.begin(epoch, endpoint, lease, session)
}

type Fields = WireMap<Box<RawValue>>;

trait Arguments: Sized {
    const NAMES: &'static [&'static str];
    fn decode(fields: &Fields, endpoint: Endpoint) -> Result<Self>;
}

fn field<T: DeserializeOwned>(fields: &Fields, endpoint: Endpoint, name: &str) -> Result<T> {
    let key = WireText::from(name);
    let raw = fields.get(&key.0).expect("all required arguments checked");
    serde_json::from_str(raw.get()).map_err(|_| {
        endpoint.fault(
            RemoteDetails::gateway_input_invalid,
            &format!("wire field \"{name}\" failed boundary validation"),
            Some(name),
        )
    })
}

macro_rules! arguments {
    ($name:ident { $($rust:ident : $ty:ty => $wire:literal),* $(,)? }) => {
        struct $name { $( $rust: $ty, )* }
        impl Arguments for $name {
            const NAMES: &'static [&'static str] = &[$($wire),*];
            fn decode(_fields: &Fields, _endpoint: Endpoint) -> Result<Self> {
                Ok(Self { $( $rust: field::<$ty>(_fields, _endpoint, $wire)?, )* })
            }
        }
    };
}

arguments!(NoArgs {});
arguments!(StatArgs {
    workspace_file_scope_id: WireText => "workspaceFileScopeId",
    path: WireText => "path",
});
arguments!(ReadArgs {
    workspace_file_scope_id: WireText => "workspaceFileScopeId",
    path: WireText => "path",
    options: WireRecord<ByteReadOptions> => "options",
});
arguments!(RenderArgs {
    workspace_file_scope_id: WireText => "workspaceFileScopeId",
    path: WireText => "path",
    priority: Priority => "priority",
});
arguments!(SearchArgs {
    workspace_file_scope_id: WireText => "workspaceFileScopeId",
    request: SearchRequest => "request",
});
arguments!(TextArgs {
    workspace_file_scope_id: WireText => "workspaceFileScopeId",
    path: WireText => "path",
    range: WireRecord<TextRange> => "range",
});

fn args<T: Arguments>(endpoint: Endpoint, text: &str) -> Result<T> {
    let fields: Fields = serde_json::from_str(text).map_err(|_| {
        endpoint.fault(
            RemoteDetails::gateway_arguments_invalid,
            "args must be a plain object",
            None,
        )
    })?;
    let names: Vec<_> = T::NAMES.iter().map(|name| WireText::from(*name)).collect();
    let missing: Vec<_> = names
        .iter()
        .filter(|key| fields.get(&key.0).is_none())
        .collect();
    let extra: Vec<_> = fields
        .entries()
        .into_iter()
        .map(|(key, _)| key)
        .filter(|key| !names.contains(key))
        .collect();
    if !missing.is_empty() || !extra.is_empty() {
        let mut clauses = Vec::new();
        for (label, keys) in [("missing", missing), ("unexpected", extra)] {
            if !keys.is_empty() {
                let quoted = keys
                    .into_iter()
                    .map(serde_json::to_string)
                    .collect::<std::result::Result<Vec<_>, _>>()
                    .map_err(internal)?;
                clauses.push(format!("{label} {}", quoted.join(", ")));
            }
        }
        return Err(endpoint.fault(
            RemoteDetails::gateway_arguments_invalid,
            &format!(
                "args fields do not match the descriptor: {}",
                clauses.join("; ")
            ),
            None,
        ));
    }
    T::decode(&fields, endpoint)
}

#[derive(Serialize)]
struct ByteMetadata {
    #[serde(flatten)]
    stat: WorkspaceStat,
    offset: u64,
    eof: bool,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RenderMetadata {
    absolute_path: WireText,
    version: WireText,
    offset: u64,
    eof: bool,
    bytes: usize,
    missing_fonts: Vec<WireText>,
    generation: String,
}

fn frame(metadata: &(impl Serialize + ?Sized), data: &[u8]) -> Result<Vec<u8>> {
    let mut bytes = vec![0; 4];
    serde_json::to_writer(&mut bytes, metadata).map_err(internal)?;
    let length = u32::try_from(bytes.len() - 4).map_err(internal)?;
    bytes[..4].copy_from_slice(&length.to_le_bytes());
    bytes.try_reserve_exact(data.len()).map_err(internal)?;
    bytes.extend_from_slice(data);
    Ok(bytes)
}

impl Call {
    fn check_history(&self, view: &Webview) -> Result<()> {
        if let Some(id) = self.lease {
            if Some(&history(view, id, self.endpoint)?) != self.session.as_ref() {
                return Err(self.endpoint.denied());
            }
        }
        if self.signal.is_cancelled() {
            Err(cancelled())
        } else {
            Ok(())
        }
    }
    async fn scope(
        &self,
        host: &backend::HostUse,
        files: std::sync::Arc<ported_runtime::workspace_files::OfficeWorkspaceFiles>,
        requested: WireText,
    ) -> Result<Scope> {
        if self.session.as_ref() != Some(&requested) {
            return Err(self.endpoint.denied());
        }
        let endpoint = self.endpoint;
        let signal = self.signal.clone();
        host.blocking(move || {
            if signal.is_cancelled() {
                return Err(cancelled());
            }
            let field = Some("workspaceFileScopeId");
            let scope = files.scope_of(&requested).map_err(|_| {
                endpoint.fault(
                    RemoteDetails::gateway_lookup_failed,
                    "workspace file scope lookup failed",
                    field,
                )
            })?;
            match scope {
                Some(scope) if scope.session_id == requested => Ok(scope),
                _ => Err(endpoint.fault(
                    RemoteDetails::gateway_lookup_not_found,
                    "lookup provider \"workspaceFileScope\" did not resolve the requested identity",
                    field,
                )),
            }
        })
        .await
        .map_err(internal)?
    }

    async fn invoke(&self, view: &Webview, raw: &str) -> Result<Vec<u8>> {
        let endpoint = self.endpoint;
        let host = backend::access(view).map_err(internal)?;
        let files = || {
            host.document_files
                .clone()
                .map_err(|_| endpoint.unavailable("workspaceFiles"))
        };
        let office = || {
            host.office_preview
                .clone()
                .map_err(|_| endpoint.unavailable("officeKit"))
        };
        match endpoint {
            Endpoint::Generation => {
                args::<NoArgs>(endpoint, raw)?;
                frame(
                    office()?
                        .generation(&self.signal)
                        .map_err(Failure::into_ipc)?,
                    &[],
                )
            }
            Endpoint::Render => {
                let RenderArgs {
                    workspace_file_scope_id,
                    path,
                    priority,
                } = args(endpoint, raw)?;
                let scope = self.scope(&host, files()?, workspace_file_scope_id).await?;
                let RenderedDocument {
                    absolute_path,
                    version,
                    offset,
                    eof,
                    bytes,
                    data,
                    missing_fonts,
                    generation,
                } = office()?
                    .render(scope, path, priority, &self.signal)
                    .await
                    .map_err(Failure::into_ipc)?;
                frame(
                    &RenderMetadata {
                        absolute_path,
                        version,
                        offset,
                        eof,
                        bytes,
                        missing_fonts,
                        generation,
                    },
                    &data,
                )
            }
            Endpoint::Watch => {
                Err(RemoteFailure::bad_request("Change streams require a pull").into_ipc())
            }
            Endpoint::Text => {
                let TextArgs {
                    workspace_file_scope_id,
                    path,
                    range,
                } = args(endpoint, raw)?;
                let files = files()?;
                let scope = self.scope(&host, files.clone(), workspace_file_scope_id).await?;
                let signal = self.signal.clone();
                host.blocking(move || {
                    let page = files
                        .read_text(&scope, &path, &range.0, &|| signal.is_cancelled())
                        .map_err(Failure::into_ipc)?;
                    frame(&page, &[])
                })
                .await
                .map_err(internal)?
            }
            Endpoint::Search => {
                let SearchArgs {
                    workspace_file_scope_id,
                    request,
                } = args(endpoint, raw)?;
                let files = files()?;
                let scope = self.scope(&host, files.clone(), workspace_file_scope_id).await?;
                let signal = self.signal.clone();
                host.blocking(move || {
                    let result = files
                        .search(&scope, &request, &|| signal.is_cancelled())
                        .map_err(Failure::into_ipc)?;
                    frame(&result, &[])
                })
                .await
                .map_err(internal)?
            }
            Endpoint::List => {
                let StatArgs {
                    workspace_file_scope_id,
                    path,
                } = args(endpoint, raw)?;
                let files = files()?;
                let scope = self.scope(&host, files.clone(), workspace_file_scope_id).await?;
                let signal = self.signal.clone();
                host.blocking(move || {
                    let listing = files
                        .list_directory(&scope, &path, &|| signal.is_cancelled())
                        .map_err(Failure::into_ipc)?;
                    frame(&listing, &[])
                })
                .await
                .map_err(internal)?
            }
            Endpoint::Stat => {
                let StatArgs {
                    workspace_file_scope_id,
                    path,
                } = args(endpoint, raw)?;
                let files = files()?;
                let scope = self.scope(&host, files.clone(), workspace_file_scope_id).await?;
                let signal = self.signal.clone();
                host.blocking(move || {
                    let stat = files
                        .stat_file(&scope, &path, &|| signal.is_cancelled())
                        .map_err(Failure::into_ipc)?;
                    frame(&stat, &[])
                })
                .await
                .map_err(internal)?
            }
            Endpoint::Read => {
                let ReadArgs {
                    workspace_file_scope_id,
                    path,
                    options,
                } = args(endpoint, raw)?;
                let files = files()?;
                let scope = self.scope(&host, files.clone(), workspace_file_scope_id).await?;
                let signal = self.signal.clone();
                host.blocking(move || {
                    let WorkspaceBytes {
                        stat,
                        offset,
                        eof,
                        data,
                    } = files
                        .read_bytes(&scope, &path, &options.0, &|| signal.is_cancelled())
                        .map_err(Failure::into_ipc)?;
                    frame(&ByteMetadata { stat, offset, eof }, &data)
                })
                .await
                .map_err(internal)?
            }
        }
    }
}

#[tauri::command]
pub(crate) async fn native_document_call(
    webview: Webview,
    request_id: String,
    args: String,
) -> Result<Response> {
    trusted(&webview)?;
    let owner = webview.state::<Requests>();
    let call = owner.start(&request_id)?;
    let result = async {
        call.check_history(&webview)?;
        let data = call.invoke(&webview, &args).await?;
        trusted(&webview)?;
        call.check_history(&webview)?;
        Ok(Response::new(data))
    }
    .await;
    if owner.finish(&request_id) {
        result
    } else {
        Err(cancelled())
    }
}

#[tauri::command]
pub(crate) async fn native_document_watch_next(
    webview: Webview,
    request_id: String,
    args: String,
) -> Result<String> {
    trusted(&webview)?;
    let owner = webview.state::<Requests>();
    let call = owner.claim(&request_id, true)?;
    let result = async {
        call.check_history(&webview)?;
        let StatArgs {
            workspace_file_scope_id,
            path,
        } = self::args(Endpoint::Watch, &args)?;
        let host = backend::access(&webview).map_err(internal)?;
        let files = host.document_files
            .clone()
            .map_err(|_| Endpoint::Watch.unavailable("workspaceFiles"))?;
        let scope = call.scope(&host, files.clone(), workspace_file_scope_id).await?;
        // Idle watches are closed by renderer teardown, not counted as running mutations.
        drop(host);
        let stream = call.stream.as_ref().expect("claimed stream");
        let frame = stream
            .next(files, scope, path)
            .await
            .map_err(Failure::into_ipc)?;
        trusted(&webview)?;
        call.check_history(&webview)?;
        serde_json::to_string(&frame).map_err(internal)
    }
    .await;
    if result.is_err() {
        if call.signal.is_cancelled() {
            return Err(cancelled());
        }
        let stream = owner.end(&request_id);
        if let Some(stream) = stream {
            let close = tauri::async_runtime::spawn_blocking(move || {
                stream.close().map_err(Failure::into_ipc)
            })
            .await;
            owner.finish(&request_id);
            close.map_err(internal)??;
        }
        return result;
    }
    if owner.release_pull(&request_id) {
        result
    } else {
        Err(cancelled())
    }
}

#[tauri::command]
pub(crate) async fn native_document_end(webview: Webview, request_id: String) -> Result<()> {
    trusted(&webview)?;
    let owner = webview.state::<Requests>();
    if let Some(stream) = owner.end(&request_id) {
        let result =
            tauri::async_runtime::spawn_blocking(move || stream.close().map_err(Failure::into_ipc))
                .await;
        owner.finish(&request_id);
        result.map_err(internal)??;
    }
    Ok(())
}

#[cfg(test)]
#[path = "native_documents_tests.rs"]
mod tests;
