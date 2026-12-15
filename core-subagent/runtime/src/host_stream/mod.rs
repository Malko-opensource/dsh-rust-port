//! Decoded Connection streams for the signed primary window's owner Peer.
mod contract;
mod tool_results_contract;
use crate::{
    desktop_welcome::{account::AccountWatch, WelcomeHost},
    remote_failure::RemoteFailure,
    sqlite_sessions::{LiveSqliteSessions, ToolResultWatch},
    wire::{WireMap, WireText},
    wire_json::WireJson,
    workspaces::WorkspaceFeed,
};
use serde::Serialize;
use serde_json::value::RawValue;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard},
};
use tokio::sync::{mpsc, watch};
use uuid::Uuid;

/// A Remote stream served by a Host owner outside this module (for example
/// `session/follow`). `None` ends the stream; `Err` carries an IPC failure.
pub trait FrameSource: Send {
    fn next(&mut self) -> crate::plugin_host::BoxFuture<'_, Option<Result<String, String>>>;
}

/// Opens one routed stream from its decoded `args` object.
pub type StreamRoute =
    Arc<dyn Fn(&WireMap<Box<RawValue>>) -> Result<Box<dyn FrameSource>, String> + Send + Sync>;

#[derive(Default)]
struct Registry {
    generation: u64,
    retired: bool,
    clients: HashMap<Uuid, Arc<Client>>,
}

struct Reader {
    first: Option<String>,
    queue: mpsc::UnboundedReceiver<String>,
    result: Option<ToolResultWatch>,
    account: Option<AccountWatch>,
    source: Option<Box<dyn FrameSource>>,
}

struct Client {
    reader: tokio::sync::Mutex<Reader>,
    closed: watch::Sender<bool>,
    events: Option<mpsc::UnboundedSender<String>>,
    workspace: Option<Arc<WorkspaceFeed>>,
}

impl Client {
    fn close(&self, id: Uuid) -> Result<(), String> {
        self.closed.send_replace(true);
        if let Some(feed) = &self.workspace {
            feed.cancel(id)?;
        }
        Ok(())
    }

    async fn next(&self) -> Result<Option<String>, String> {
        let mut closed = self.closed.subscribe();
        let mut reader = self.reader.lock().await;
        if *closed.borrow() {
            return Ok(None);
        }
        if let Some(first) = reader.first.take() {
            return Ok(Some(first));
        }
        if let Some(source) = reader.source.as_mut() {
            return tokio::select! {
                biased;
                _ = closed.changed() => Ok(None),
                frame = source.next() => frame.transpose(),
            };
        }
        Ok(self.legacy(&mut closed, &mut reader).await)
    }

    async fn legacy(&self, closed: &mut watch::Receiver<bool>, reader: &mut Reader) -> Option<String> {
        if let Some(result) = reader.result.as_mut() {
            return tokio::select! {
                biased;
                _ = closed.changed() => None,
                frame = result.next() => frame,
            };
        }
        if let Some(account) = reader.account.as_mut() {
            return tokio::select! {
                biased;
                _ = closed.changed() => None,
                frame = account.next() => frame,
            };
        }
        tokio::select! {
            biased;
            _ = closed.changed() => None,
            frame = reader.queue.recv() => frame,
        }
    }
}

pub struct HostStreams {
    home: WireText,
    gateway: bool,
    event_source: bool,
    tool_results: Option<Arc<LiveSqliteSessions>>,
    routes: HashMap<&'static str, StreamRoute>,
    registry: Mutex<Registry>,
}

#[derive(Serialize)]
struct Ready<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    #[serde(rename = "clientId")]
    client_id: String,
    host: HostFacts<'a>,
}

#[derive(Serialize)]
struct HostFacts<'a> {
    home: &'a WireText,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ResultSpec {
    session_id: WireText,
    seq: f64,
}

fn fault(endpoint: &str, code: &str, message: &str) -> String {
    serde_json::json!({
        "code": code, "message": format!("typert gateway: {endpoint}: {message}"),
        "details": {"endpoint": endpoint}
    })
    .to_string()
}

fn internal(message: impl std::fmt::Display) -> String {
    RemoteFailure::internal(&message.to_string()).into_ipc()
}

// JSON keys may contain unpaired UTF-16. Keep them on the same wire as document
// service requests and quote unexpected fields in JavaScript property order.
fn arguments(payload: &str) -> Option<WireMap<Box<RawValue>>> {
    let object: WireMap<Box<RawValue>> = serde_json::from_str(payload).ok()?;
    if object.len() != 1 {
        return None;
    }
    let args = object.get(&[97, 114, 103, 115])?;
    serde_json::from_str(args.get()).ok()
}

impl HostStreams {
    pub const ACCOUNT_WATCH: &'static str = "account/watch";

    pub fn new(home: WireText, gateway: bool, event_source: bool) -> Self {
        Self {
            home,
            gateway,
            event_source,
            tool_results: None,
            routes: HashMap::new(),
            registry: Mutex::default(),
        }
    }

    pub fn with_tool_results(mut self, service: Option<Arc<LiveSqliteSessions>>) -> Self {
        self.tool_results = service;
        self
    }

    /// Serve `endpoint` from an owner's stream route.
    pub fn with_route(mut self, endpoint: &'static str, route: StreamRoute) -> Self {
        self.routes.insert(endpoint, route);
        self
    }

    fn registry(&self) -> MutexGuard<'_, Registry> {
        self.registry.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn generation(&self) -> u64 {
        self.registry().generation
    }

    fn is_live(registry: &Registry, generation: u64) -> bool {
        !registry.retired && registry.generation == generation
    }

    /// Only the shell's trusted, current Host supplies a feed. Disk-backed
    /// subscription can race navigation, so commit it against the original Peer.
    pub fn open(
        &self,
        generation: u64,
        endpoint: &str,
        payload: &str,
        workspace: Option<Arc<WorkspaceFeed>>,
    ) -> Result<Uuid, String> {
        if !Self::is_live(&self.registry(), generation) {
            return Err(fault(
                endpoint,
                "gateway/peer-disposed",
                contract::PEER_DISPOSED,
            ));
        }
        if !self.gateway {
            return Err("Host stream Gateway is unavailable".into());
        }

        let (tx, queue) = mpsc::unbounded_channel();
        let (id, first, events, workspace, result) = if endpoint == contract::EVENTS {
            if !arguments(payload).is_some_and(|args| args.is_empty()) {
                return Err(fault(
                    endpoint,
                    "gateway/arguments-invalid",
                    contract::EVENT_ARGUMENTS,
                ));
            }
            if !self.event_source {
                return Err(fault(
                    endpoint,
                    "gateway/service-unavailable",
                    contract::SOURCE_UNAVAILABLE,
                ));
            }
            let id = Uuid::new_v4();
            let first = serde_json::to_string(&Ready {
                kind: contract::READY,
                client_id: id.to_string(),
                host: HostFacts { home: &self.home },
            })
            .map_err(internal)?;
            (id, Some(first), Some(tx), None, None)
        } else {
            let mut segments = endpoint.split('/');
            if !matches!((segments.next(), segments.next(), segments.next()), (Some(a), Some(b), None) if !a.is_empty() && !b.is_empty())
            {
                return Err(internal(format!(
                    "invalid Remote endpoint {}",
                    serde_json::to_string(endpoint).map_err(internal)?
                )));
            }
            let args = arguments(payload).ok_or_else(|| internal(contract::BAD_PAYLOAD))?;
            if let Some(route) = self.routes.get(endpoint) {
                let source = route(&args)?;
                let client = Arc::new(Client {
                    reader: tokio::sync::Mutex::new(Reader {
                        first: None,
                        queue,
                        result: None,
                        account: None,
                        source: Some(source),
                    }),
                    closed: watch::channel(false).0,
                    events: None,
                    workspace: None,
                });
                return self.register(generation, endpoint, Uuid::new_v4(), client);
            }
            if endpoint == tool_results_contract::ENDPOINT {
                let request: ResultSpec = args
                    .get(&[114, 101, 113, 117, 101, 115, 116])
                    .filter(|_| args.len() == 1)
                    .and_then(|raw| serde_json::from_str(raw.get()).ok())
                    .filter(|request: &ResultSpec| request.seq.is_finite())
                    .ok_or_else(|| {
                        fault(
                            endpoint,
                            "gateway/arguments-invalid",
                            "Invalid tool result request",
                        )
                    })?;
                let service = self.tool_results.as_ref().ok_or_else(|| {
                    fault(
                        endpoint,
                        "gateway/service-unavailable",
                        &format!(
                            "active Service \"{}\" is unavailable",
                            tool_results_contract::SERVICE
                        ),
                    )
                })?;
                let valid = (0.0..=9_007_199_254_740_991.0).contains(&request.seq)
                    && request.seq.fract() == 0.0;
                let result = service
                    .watch_tool_result(&request.session_id, valid.then_some(request.seq as u64));
                (Uuid::new_v4(), None, None, None, Some(result))
            } else {
                if endpoint != contract::FOLLOW {
                    return Err(fault(
                        endpoint,
                        "gateway/invocation-unavailable",
                        contract::METHOD_UNAVAILABLE,
                    ));
                }
                if !args.is_empty() {
                    let fields = args
                        .entries()
                        .into_iter()
                        .map(|(k, _)| serde_json::to_string(k))
                        .collect::<Result<Vec<_>, _>>()
                        .map_err(internal)?
                        .join(", ");
                    return Err(fault(
                        endpoint,
                        "gateway/arguments-invalid",
                        &format!("args fields do not match the descriptor: unexpected {fields}"),
                    ));
                }
                let feed = workspace.ok_or_else(|| {
                    fault(
                        endpoint,
                        "gateway/service-unavailable",
                        &format!(
                            "active Service \"{}\" is unavailable",
                            contract::WORKSPACE_SERVICE
                        ),
                    )
                })?;
                let id = Uuid::new_v4();
                let first = feed
                    .follow(id, feed.generation(), move |frame| {
                        tx.send(frame.to_owned()).is_ok()
                    })
                    .map_err(internal)?;
                (id, Some(first), None, Some(feed), None)
            }
        };
        let client = Arc::new(Client {
            reader: tokio::sync::Mutex::new(Reader {
                first,
                queue,
                result,
                account: None,
                source: None,
            }),
            closed: watch::channel(false).0,
            events,
            workspace,
        });
        self.register(generation, endpoint, id, client)
    }

    pub fn open_account(
        &self,
        generation: u64,
        payload: &str,
        owner: Option<&WelcomeHost>,
    ) -> Result<Uuid, String> {
        let endpoint = Self::ACCOUNT_WATCH;
        if !Self::is_live(&self.registry(), generation) {
            return Err(fault(
                endpoint,
                "gateway/peer-disposed",
                contract::PEER_DISPOSED,
            ));
        }
        if !self.gateway {
            return Err("Host stream Gateway is unavailable".into());
        }
        if !arguments(payload).is_some_and(|args| args.is_empty()) {
            return Err(fault(
                endpoint,
                "gateway/arguments-invalid",
                "account/watch requires empty args",
            ));
        }
        let (first, watch) = owner
            .and_then(|owner| owner.watch_account().ok())
            .ok_or_else(|| {
                fault(
                    endpoint,
                    "gateway/service-unavailable",
                    "active account state is unavailable",
                )
            })?;
        let (_, queue) = mpsc::unbounded_channel();
        let client = Arc::new(Client {
            reader: tokio::sync::Mutex::new(Reader {
                first: Some(first),
                queue,
                result: None,
                account: Some(watch),
                source: None,
            }),
            closed: watch::channel(false).0,
            events: None,
            workspace: None,
        });
        self.register(generation, endpoint, Uuid::new_v4(), client)
    }

    fn register(
        &self,
        generation: u64,
        endpoint: &str,
        id: Uuid,
        client: Arc<Client>,
    ) -> Result<Uuid, String> {
        let mut registry = self.registry();
        if !Self::is_live(&registry, generation) || registry.clients.contains_key(&id) {
            drop(registry);
            client.close(id)?;
            return Err(fault(
                endpoint,
                "gateway/peer-disposed",
                contract::PEER_DISPOSED,
            ));
        }
        registry.clients.insert(id, client);
        Ok(id)
    }

    /// Only Host-side producers can dispatch an emit. No command accepts a
    /// publisher, event subscription scope, or remote principal from the page.
    pub fn emit(&self, event: &str, args: &[WireJson]) -> Result<(), String> {
        if !contract::EMIT_EVENTS.contains(&event) {
            return Err("Unknown Host emit event".into());
        }
        if !args.iter().all(WireJson::is_lossless) {
            return Err(format!(
                "typert gateway: Remote event \"{event}\" arguments are not lossless JSON data"
            ));
        }
        #[derive(Serialize)]
        struct Emit<'a> {
            #[serde(rename = "type")]
            kind: &'static str,
            event: &'a str,
            args: &'a [WireJson],
        }
        let frame = serde_json::to_string(&Emit {
            kind: contract::EMIT,
            event,
            args,
        })
        .map_err(internal)?;
        let registry = self.registry();
        if registry.retired || !self.gateway || !self.event_source {
            return Err("Host event source is unavailable".into());
        }
        for client in registry.clients.values() {
            if let Some(queue) = &client.events {
                let _ = queue.send(frame.clone());
            }
        }
        Ok(())
    }

    pub async fn next(&self, id: Uuid) -> Result<Option<String>, String> {
        let Some(client) = self.registry().clients.get(&id).cloned() else {
            return Err("Host stream was closed".into());
        };
        client.next().await
    }

    pub fn close(&self, id: Uuid) -> Result<(), String> {
        let client = self.registry().clients.remove(&id);
        if let Some(client) = client {
            client.close(id)?;
        }
        Ok(())
    }

    fn invalidate(&self, retire: bool) {
        let clients = {
            let mut registry = self.registry();
            registry.generation = registry.generation.wrapping_add(1);
            registry.retired |= retire;
            std::mem::take(&mut registry.clients)
        };
        for (id, client) in clients {
            let _ = client.close(id);
        }
    }

    pub fn reset(&self) {
        self.invalidate(false);
    }
    pub fn retire(&self) {
        self.invalidate(true);
    }
}

impl Drop for HostStreams {
    fn drop(&mut self) {
        self.retire();
    }
}
