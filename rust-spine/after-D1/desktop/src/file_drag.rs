use crate::{
    file_drag_contract::{REQUEST_UNITS, RETENTION_MS},
    file_drag_files::{file_name, DragFiles, Quota},
    shell_navigation, shell_window,
};
use ported_runtime::drag_resource::{DragHost, VerifiedFile, CONTROL_TIMEOUT_MS};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};
use tauri::{
    ipc::{InvokeBody, Request},
    AppHandle, Manager, Webview,
};

const INVALID: &str = "Invalid file drag request";
const CLOSED: &str = "File transfer closed";
const INVALID_ID: &str = "Invalid file preparation identity";

#[cfg(windows)]
use crate::file_drag_windows::DragIcon;
#[cfg(not(windows))]
struct DragIcon;

#[derive(Default)]
struct Cancellation {
    flag: AtomicBool,
    wake: tokio::sync::Notify,
}
impl Cancellation {
    fn check(&self) -> Result<(), String> {
        if self.flag.load(Ordering::Acquire) {
            return Err("File preparation cancelled".into());
        }
        Ok(())
    }
    fn abort(&self) {
        self.flag.store(true, Ordering::Release);
        self.wake.notify_one();
    }
}

struct Prepared {
    icon: DragIcon,
    original: Option<VerifiedFile>,
}

#[derive(Default)]
struct Session {
    closed: AtomicBool,
    requests: Mutex<HashMap<Vec<u16>, Arc<Cancellation>>>,
    quota: Quota,
    writes: tokio::sync::Mutex<()>,
    icons: Mutex<HashMap<String, Prepared>>,
    files: Mutex<DragFiles>,
}

#[derive(Default)]
pub(crate) struct Transfers(Mutex<Arc<Session>>);

pub(crate) fn reset(app: &AppHandle) {
    let Some(store) = app.try_state::<Transfers>() else {
        return;
    };
    let old = std::mem::take(&mut *store.0.lock().unwrap());
    old.closed.store(true, Ordering::Release);
    for cancel in old.requests.lock().unwrap().values() {
        cancel.abort();
    }
    old.icons.lock().unwrap().clear();
    let result = old.files.lock().unwrap().close();
    if let Err(e) = result {
        eprintln!("Native file transfer cleanup: {e}");
    }
}

fn authorize(view: &Webview) -> Result<Arc<Session>, String> {
    if !cfg!(windows)
        || view.label() != "main"
        || view.get_webview("main").is_none()
        || shell_navigation::route(
            &view.url().map_err(|e| e.to_string())?,
            shell_window::local_scheme(view.app_handle()),
        ) != shell_navigation::Route::App
    {
        return Err("Unknown file drag owner".into());
    }
    Ok(view.state::<Transfers>().0.lock().unwrap().clone())
}

struct Preparation {
    id: Vec<u16>,
    cancelled: Arc<Cancellation>,
    session: Arc<Session>,
}
impl Preparation {
    fn begin(session: Arc<Session>, id: Vec<u16>) -> Result<Self, String> {
        let mut jobs = session.requests.lock().unwrap();
        if session.closed.load(Ordering::Acquire) {
            return Err(CLOSED.into());
        }
        if id.is_empty() || id.len() > REQUEST_UNITS || jobs.contains_key(&id) {
            return Err(INVALID_ID.into());
        }
        let cancelled = Arc::new(Cancellation::default());
        jobs.insert(id.clone(), cancelled.clone());
        drop(jobs);
        Ok(Self {
            id,
            cancelled,
            session,
        })
    }
    fn cancellation_reason(&self) -> String {
        if self.session.closed.load(Ordering::Acquire) {
            CLOSED.into()
        } else {
            "File preparation cancelled".into()
        }
    }
    fn check(&self) -> Result<(), String> {
        if self.session.closed.load(Ordering::Acquire) {
            return Err(CLOSED.into());
        }
        if self.cancelled.flag.load(Ordering::Acquire) {
            return Err("File preparation cancelled".into());
        }
        Ok(())
    }
}
impl Drop for Preparation {
    fn drop(&mut self) {
        let mut jobs = self.session.requests.lock().unwrap();
        if jobs
            .get(&self.id)
            .is_some_and(|flag| Arc::ptr_eq(flag, &self.cancelled))
        {
            jobs.remove(&self.id);
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Envelope {
    request_id: Vec<u16>,
    source: Value,
}

fn decode(raw: &[u8]) -> Result<(Envelope, &[u8]), String> {
    let length = u32::from_le_bytes(raw.get(..4).ok_or(INVALID)?.try_into().unwrap()) as usize;
    let (meta, bytes) = raw[4..].split_at_checked(length).ok_or(INVALID)?;
    let header = serde_json::from_slice(meta).map_err(|_| INVALID)?;
    Ok((header, bytes))
}

fn optional_text<'a>(value: &'a Value, key: &str) -> Result<Option<&'a str>, String> {
    value
        .get(key)
        .map(|v| v.as_str().ok_or_else(|| INVALID.to_owned()))
        .transpose()
}

async fn prepare_icon(
    session: &Session,
    handle: &str,
    job: &Preparation,
) -> Result<DragIcon, String> {
    job.check()?;
    let path = session
        .files
        .lock()
        .unwrap()
        .ready_path(handle)
        .ok_or(CLOSED)?;
    #[cfg(windows)]
    let lookup = tauri::async_runtime::spawn_blocking(move || {
        crate::file_drag_windows::load_icon(&path).map_err(|e| e.to_string())
    });
    #[cfg(not(windows))]
    let lookup = tauri::async_runtime::spawn_blocking(move || {
        let _ = path;
        Err::<DragIcon, String>(CLOSED.into())
    });
    tokio::select! {
        result = lookup => result.map_err(|e| e.to_string())?,
        _ = job.cancelled.wake.notified() => Err("File preparation cancelled".into()),
    }
}

struct ResourceRequest {
    reference: (
        ported_runtime::wire::WireText,
        ported_runtime::wire::WireText,
    ),
    size: Option<u64>,
    hash: Option<String>,
}
fn resource_request(source: &Value) -> Result<ResourceRequest, String> {
    let hash = optional_text(source, "sha256")?;
    if hash.is_some_and(|s| {
        s.len() != 64
            || !s
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    }) {
        return Err(INVALID.into());
    }
    let size = source
        .get("size")
        .map(|v| {
            v.as_f64()
                .filter(|n| (0.0..=9_007_199_254_740_991.0).contains(n) && n.fract() == 0.0)
                .map(|n| n as u64)
                .ok_or(INVALID)
        })
        .transpose()?;
    let address = match &source["address"] {
        Value::String(s) => s.encode_utf16().collect::<Vec<_>>(),
        Value::Array(_) => {
            serde_json::from_value::<Vec<u16>>(source["address"].clone()).map_err(|_| INVALID)?
        }
        _ => return Err(INVALID.into()),
    };
    Ok(ResourceRequest {
        reference: DragHost::session_request(&address)?,
        size,
        hash: hash.map(str::to_owned),
    })
}

async fn verify_resource(
    owner: crate::backend::HostUse,
    request: ResourceRequest,
    name: String,
    job: &Preparation,
) -> Result<Option<VerifiedFile>, String> {
    let stop = job.cancelled.clone();
    let host = owner.file_drag_host.clone()?;
    let operation = owner.blocking(move || {
        host.authorize_session(request.reference, &|| stop.check())
    });
    let authorized = tokio::select! {
        result = tokio::time::timeout(Duration::from_millis(CONTROL_TIMEOUT_MS), operation) => match result {
            Ok(result) => result.map_err(|e| e.to_string())??,
            Err(_) => { job.cancelled.abort(); return Err("File drag authorization timed out".into()); }
        },
        _ = job.cancelled.wake.notified() => return Err(job.cancellation_reason()),
    };
    let Some(authorized) = authorized else {
        return Ok(None);
    };
    job.check()?;
    let stop = job.cancelled.clone();
    let verify = owner.blocking(move || {
        authorized.verify(&name, request.size, request.hash.as_deref(), &|| {
            stop.check()
        })
    });
    tokio::select! {
        result = verify => result.map_err(|e| e.to_string())?,
        _ = job.cancelled.wake.notified() => Err(job.cancellation_reason()),
    }
}

async fn prepare_bytes(
    session: &Arc<Session>,
    job: &Preparation,
    bytes: &[u8],
    name: String,
) -> Result<String, String> {
    let reservation = session.quota.reserve(bytes.len())?;
    let writer = tokio::select! {
        guard = session.writes.lock() => guard,
        _ = job.cancelled.wake.notified() => return Err("File preparation cancelled".into()),
    };
    job.check()?;
    let bytes = bytes.to_vec();
    let files = session.clone();
    let cancelled = job.cancelled.clone();
    let handle = tauri::async_runtime::spawn_blocking(move || {
        let mut store = files.files.lock().unwrap();
        if cancelled.flag.load(Ordering::Acquire) || files.closed.load(Ordering::Acquire) {
            return Err(CLOSED.into());
        }
        store.prepare(&bytes, &name, reservation)
    })
    .await
    .map_err(|e| e.to_string())??;
    drop(writer);
    Ok(handle)
}

#[tauri::command]
pub(crate) async fn file_drag_prepare(
    webview: Webview,
    request: Request<'_>,
) -> Result<Option<String>, String> {
    let session = authorize(&webview)?;
    let InvokeBody::Raw(raw) = request.body() else {
        return Err(INVALID.into());
    };
    let (header, bytes) = decode(raw)?;
    let job = Preparation::begin(session.clone(), header.request_id)?;
    let source = header.source;
    let media = source["mediaType"].as_str().ok_or(INVALID)?;
    let name = optional_text(&source, "name")?;
    let extension = optional_text(&source, "outputExtension")?;
    let name = file_name(name, media, extension);
    let (handle, original) = match source["kind"].as_str() {
        Some("bytes") => (prepare_bytes(&session, &job, bytes, name).await?, None),
        Some("resource") if bytes.is_empty() => {
            let resource = resource_request(&source)?;
            let host = crate::backend::access(&webview)?;
            let Some(verified) = verify_resource(host, resource, name, &job).await? else {
                return Ok(None);
            };
            job.check()?;
            if !authorize(&webview).is_ok_and(|s| Arc::ptr_eq(&s, &session)) {
                return Err(CLOSED.into());
            }
            let handle = session
                .files
                .lock()
                .unwrap()
                .borrow(verified.path().to_owned())?;
            (handle, Some(verified))
        }
        _ => return Err(INVALID.into()),
    };
    let icon = prepare_icon(&session, &handle, &job).await;
    let authorized = authorize(&webview).is_ok_and(|current| Arc::ptr_eq(&current, &session));
    let mut jobs = session.requests.lock().unwrap();
    let result = icon.and_then(|icon| {
        job.check()?;
        if !authorized {
            return Err(CLOSED.into());
        }
        session
            .icons
            .lock()
            .unwrap()
            .insert(handle.clone(), Prepared { icon, original });
        Ok(())
    });
    // Linearize cancellation with publishing the handle. Drop handles cleanup on all early returns.
    jobs.remove(&job.id);
    drop(jobs);
    if let Err(e) = result {
        session.files.lock().unwrap().release(&handle)?;
        return Err(e);
    }
    Ok(Some(handle))
}

#[tauri::command]
pub(crate) fn file_drag_cancel(webview: Webview, request_id: Vec<u16>) -> Result<(), String> {
    let session = authorize(&webview)?;
    if let Some(flag) = session.requests.lock().unwrap().get(&request_id) {
        flag.abort();
    }
    Ok(())
}

#[tauri::command]
pub(crate) async fn file_drag_release(webview: Webview, handle: String) -> Result<(), String> {
    let session = authorize(&webview)?;
    session.icons.lock().unwrap().remove(&handle);
    tauri::async_runtime::spawn_blocking(move || session.files.lock().unwrap().release(&handle))
        .await
        .map_err(|e| e.to_string())?
}

fn start_native(view: &Webview, path: PathBuf, prepared: Prepared, owner: &Arc<Session>) -> bool {
    if !authorize(view).is_ok_and(|current| Arc::ptr_eq(owner, &current)) {
        return false;
    }
    if prepared
        .original
        .as_ref()
        .is_some_and(|file| !file.still_current())
    {
        return false;
    }
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::HWND;
        view.window().hwnd().ok().is_some_and(|h| {
            crate::file_drag_windows::start(HWND(h.0), &path, prepared.icon).is_ok()
        })
    }
    #[cfg(not(windows))]
    {
        let _ = (path, prepared.icon);
        false
    }
}

#[tauri::command]
pub(crate) async fn file_drag_start(webview: Webview, handle: String) -> Result<bool, String> {
    let session = authorize(&webview)?;
    let Some(prepared) = session.icons.lock().unwrap().remove(&handle) else {
        return Ok(false);
    };
    let path = session.files.lock().unwrap().begin_drag(&handle);
    let Some(path) = path else { return Ok(false) };
    let (send, receive) = tokio::sync::oneshot::channel();
    let view = webview.clone();
    let owner = session.clone();
    let dispatched = webview.run_on_main_thread(move || {
        let _ = send.send(start_native(&view, path, prepared, &owner));
    });
    let accepted = dispatched.is_ok() && receive.await.unwrap_or(false);
    let retain = session.files.lock().unwrap().end_drag(&handle, accepted)?;
    if retain {
        let weak = Arc::downgrade(&session);
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_millis(RETENTION_MS)).await;
            if let Some(session) = weak.upgrade() {
                tauri::async_runtime::spawn_blocking(move || {
                    if let Err(e) = session.files.lock().unwrap().expire(&handle) {
                        eprintln!("Native file expiry: {e}");
                    }
                });
            }
        });
    }
    Ok(retain)
}
