//! The `connection` service's exact Fetch-route registry
//! (packages/client/connection/src/rpc-host.ts `HostConnectionService.fetch`,
//! `registerFetchRoute`, `createSharedFetchHandler`): a plugin registers an
//! exact path below `/api` with its methods and request-body mode; the
//! carrier dispatches a request to the route's owner.
//!
//! The Host's carrier (web server, RPC channels, interceptors, Peers) is the
//! desktop shell's; the desktop root provides this registry as `connection`
//! and the shell calls [`Connection::fetch`] for an `/api` request no other
//! route claimed. Only the exact-route half is ported: a path without a
//! route answers 404 here (the original then asks the channel's
//! interceptor, the Gateway, which the shell serves itself).
//!
//! Thread policy (layer C): routes and their handlers live on the runtime
//! thread (`Rc`, not `Send`); register, dispatch, read and unregister there
//! (every entry point asserts the host thread).
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use crate::plugin_host::{Context, Effect, ServiceBridge};

/// The service name.
pub const SERVICE: &str = "connection";
/// The shared channel exact routes live under (`API_PATH`).
pub const API_PATH: &str = "/api";

/// `ConnectionFetchRoute.requestBody`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestBody {
    Buffered,
    Streaming,
}

/// The request a route's `fetch` receives.
#[derive(Clone, Debug, Default)]
pub struct FetchRequest {
    pub method: String,
    /// The request target: the path, then `?query` when present.
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl FetchRequest {
    /// The path without the query.
    pub fn pathname(&self) -> &str {
        self.url.split(['?', '#']).next().unwrap_or_default()
    }

    /// The query without `?` (empty when absent).
    pub fn query(&self) -> &str {
        let target = self.url.split('#').next().unwrap_or_default();
        target.split_once('?').map(|(_, query)| query).unwrap_or_default()
    }
}

/// The `Response` a route answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FetchResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl FetchResponse {
    /// `new Response(text, { status })`.
    pub fn text(status: u16, text: &str) -> Self {
        Self {
            status,
            headers: vec![("content-type".into(), "text/plain;charset=UTF-8".into())],
            body: text.as_bytes().to_vec(),
        }
    }
}

/// A route's answer, run on the runtime thread (not `Send`).
pub type FetchFuture = std::pin::Pin<Box<dyn std::future::Future<Output = Result<FetchResponse, String>>>>;

/// A route's `fetch(request)`; `Err` is a rejection the carrier reports.
pub type FetchHandler = dyn Fn(FetchRequest) -> FetchFuture;

/// `ConnectionFetchRoute`.
pub struct FetchRoute {
    pub path: String,
    pub methods: Vec<String>,
    pub request_body: RequestBody,
    pub fetch: Rc<FetchHandler>,
}

struct Registered {
    id: u64,
    methods: Vec<String>,
    request_body: RequestBody,
    fetch: Rc<FetchHandler>,
}

thread_local! {
    /// Exact routes of each registry on the runtime thread, by service
    /// address, then by path.
    static ROUTES: RefCell<HashMap<usize, HashMap<String, Registered>>> = RefCell::default();
}

/// `endpointFromPath(channel, pathname)`.
fn endpoint_from_path<'a>(channel: &str, pathname: &'a str) -> Option<&'a str> {
    let endpoint = pathname.strip_prefix(channel)?.strip_prefix('/')?;
    let valid = endpoint.split('/').all(|segment| {
        !segment.is_empty()
            && segment != "."
            && segment != ".."
            && segment.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '.' | '-'))
    });
    valid.then_some(endpoint)
}

/// `assertFetchRoute(route)`.
fn assert_route(route: &FetchRoute) -> Result<(), String> {
    let path = serde_json::to_string(&route.path).unwrap_or_default();
    if endpoint_from_path(API_PATH, &route.path).is_none() {
        return Err(format!("connection: invalid exact Fetch route {path}"));
    }
    if route.methods.is_empty() {
        return Err(format!("connection: exact Fetch route {path} declares no methods"));
    }
    let mut seen = std::collections::HashSet::new();
    if !route.methods.iter().all(|method| seen.insert(method)) {
        return Err(format!("connection: exact Fetch route {path} repeats a method"));
    }
    Ok(())
}

/// The registry (`ctx.connection.fetch`).
#[derive(Default)]
pub struct Connection {
    next: AtomicU64,
}

impl ServiceBridge for Connection {}

impl Connection {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    fn address(self: &Arc<Self>) -> usize {
        Arc::as_ptr(self) as usize
    }

    /// `connection.fetch.register(route)`, owned by `ctx`'s fiber: a
    /// malformed route or a path already registered fails; the route is
    /// removed with its fiber.
    pub fn register(self: &Arc<Self>, ctx: &Context, route: FetchRoute) -> Result<Effect, String> {
        crate::debug_assert_host_thread!();
        assert_route(&route)?;
        let address = self.address();
        let id = self.next.fetch_add(1, Ordering::Relaxed) + 1;
        let path = route.path.clone();
        ROUTES.with(|routes| {
            let mut routes = routes.borrow_mut();
            let own = routes.entry(address).or_default();
            if own.contains_key(&path) {
                return Err(format!(
                    "connection: exact Fetch route {} is already registered",
                    serde_json::to_string(&path).unwrap_or_default()
                ));
            }
            own.insert(
                path.clone(),
                Registered { id, methods: route.methods, request_body: route.request_body, fetch: route.fetch },
            );
            Ok(())
        })?;
        let removed = ctx.effect(move || {
            let _ = ROUTES.try_with(|routes| {
                if let Some(own) = routes.borrow_mut().get_mut(&address) {
                    if own.get(&path).is_some_and(|known| known.id == id) {
                        own.remove(&path);
                    }
                }
            });
        });
        if removed.is_err() {
            ROUTES.with(|routes| {
                if let Some(own) = routes.borrow_mut().get_mut(&address) {
                    own.retain(|_, known| known.id != id);
                }
            });
        }
        removed
    }

    /// The registered exact paths, sorted.
    pub fn paths(self: &Arc<Self>) -> Vec<String> {
        crate::debug_assert_host_thread!();
        let address = self.address();
        let mut paths: Vec<String> =
            ROUTES.with(|routes| routes.borrow().get(&address).map(|own| own.keys().cloned().collect()).unwrap_or_default());
        paths.sort();
        paths
    }

    /// `requestBodyMode({ method, url })`: the route's mode when it serves
    /// the method, else `buffered`.
    pub fn request_body_mode(self: &Arc<Self>, method: &str, pathname: &str) -> RequestBody {
        crate::debug_assert_host_thread!();
        let address = self.address();
        ROUTES.with(|routes| {
            routes
                .borrow()
                .get(&address)
                .and_then(|own| own.get(pathname))
                .filter(|route| route.methods.iter().any(|known| known == method))
                .map_or(RequestBody::Buffered, |route| route.request_body)
        })
    }

    /// The shared `/api` channel's `fetch(request, peer)` for exact routes:
    /// a route that serves the method answers an owner Peer and refuses
    /// anyone else with 403 `forbidden` (exact routes bypass Gateway access
    /// checks); anything else is 404 `not found`.
    pub fn fetch(self: &Arc<Self>, request: FetchRequest, owner: bool) -> FetchFuture {
        crate::debug_assert_host_thread!();
        let address = self.address();
        let route = ROUTES.with(|routes| {
            routes
                .borrow()
                .get(&address)
                .and_then(|own| own.get(request.pathname()))
                .filter(|route| route.methods.iter().any(|known| *known == request.method))
                .map(|route| route.fetch.clone())
        });
        match route {
            Some(_) if !owner => Box::pin(async { Ok(FetchResponse::text(403, "forbidden")) }),
            Some(fetch) => fetch(request),
            None => Box::pin(async { Ok(FetchResponse::text(404, "not found")) }),
        }
    }
}

/// The last handle is dropped on the runtime thread (the root and the
/// shell's dispatcher live there); a drop elsewhere leaves the routes of a
/// dead registry in the runtime thread's table until the thread ends.
impl Drop for Connection {
    fn drop(&mut self) {
        let address = self as *const Self as usize;
        let _ = ROUTES.try_with(|routes| routes.borrow_mut().remove(&address));
    }
}

#[cfg(test)]
mod tests {
    //! client/connection tests/fetch-routes.host.spec.ts (exact routes).
    use super::*;
    use crate::plugin_host::{Root, RootFacts};
    use std::cell::Cell;

    fn root() -> Context {
        Root::new(RootFacts {
            home: std::env::temp_dir(),
            cwd: "/".into(),
            env: Default::default(),
            platform: "darwin",
            resolve_package: Box::new(|_| None),
        })
    }

    fn route(path: &str, methods: &[&str], fetch: Rc<FetchHandler>) -> FetchRoute {
        FetchRoute {
            path: path.into(),
            methods: methods.iter().map(|m| m.to_string()).collect(),
            request_body: RequestBody::Streaming,
            fetch,
        }
    }

    fn get(url: &str) -> FetchRequest {
        FetchRequest { method: "GET".into(), url: url.into(), ..FetchRequest::default() }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn dispatches_owned_methods_and_returns_404_for_unclaimed_requests() {
        let ctx = root();
        let connection = Connection::new();
        let calls = Rc::new(Cell::new(0));
        let seen = calls.clone();
        let fetch: Rc<FetchHandler> = Rc::new(move |request: FetchRequest| {
            seen.set(seen.get() + 1);
            let query = request.query().to_owned();
            Box::pin(async move { Ok(FetchResponse { status: 200, headers: vec![], body: query.into_bytes() }) })
        });
        let effect = connection.register(&ctx, route("/api/session.export", &["GET", "HEAD", "POST"], fetch)).unwrap();
        let response = connection.fetch(get("/api/session.export?sessionId=session-1"), true).await.unwrap();
        assert_eq!((response.status, response.body.as_slice()), (200, b"sessionId=session-1".as_slice()));
        assert_eq!(connection.request_body_mode("POST", "/api/session.export"), RequestBody::Streaming);
        assert_eq!(connection.request_body_mode("DELETE", "/api/session.export"), RequestBody::Buffered);
        let post = FetchRequest { method: "POST".into(), url: "/api/session.export".into(), ..FetchRequest::default() };
        assert_eq!(connection.fetch(post, true).await.unwrap().status, 200);
        assert_eq!(calls.get(), 2);
        let delete = FetchRequest { method: "DELETE".into(), url: "/api/session.export".into(), ..FetchRequest::default() };
        assert_eq!(connection.fetch(delete, true).await.unwrap(), FetchResponse::text(404, "not found"));
        effect.dispose();
        assert_eq!(connection.fetch(get("/api/session.export"), true).await.unwrap().status, 404);
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn rejects_invalid_and_duplicate_registrations() {
        let ctx = root();
        let connection = Connection::new();
        let fetch: Rc<FetchHandler> =
            Rc::new(|_| Box::pin(async { Ok(FetchResponse { status: 200, headers: vec![], body: vec![] }) }));
        let error = |path: &str, methods: &[&str]| connection.register(&ctx, route(path, methods, fetch.clone())).err().unwrap();
        assert_eq!(error("/outside", &["GET"]), "connection: invalid exact Fetch route \"/outside\"");
        assert!(error("/api/../x", &["GET"]).contains("invalid exact Fetch route"));
        assert_eq!(error("/api/session.export", &[]), "connection: exact Fetch route \"/api/session.export\" declares no methods");
        assert_eq!(
            error("/api/session.export", &["GET", "GET"]),
            "connection: exact Fetch route \"/api/session.export\" repeats a method"
        );
        let effect = connection.register(&ctx, route("/api/session.export", &["GET"], fetch.clone())).unwrap();
        assert_eq!(
            error("/api/session.export", &["HEAD"]),
            "connection: exact Fetch route \"/api/session.export\" is already registered"
        );
        effect.dispose();
        assert!(connection.register(&ctx, route("/api/session.export", &["HEAD"], fetch.clone())).is_ok());
        assert_eq!(connection.paths(), ["/api/session.export"]);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn refuses_exact_routes_to_non_owner_peers() {
        let ctx = root();
        let connection = Connection::new();
        let calls = Rc::new(Cell::new(0));
        let seen = calls.clone();
        let fetch: Rc<FetchHandler> = Rc::new(move |_| {
            seen.set(seen.get() + 1);
            Box::pin(async { Ok(FetchResponse::text(200, "route")) })
        });
        connection.register(&ctx, route("/api/session.export", &["GET"], fetch)).unwrap();
        assert_eq!(connection.fetch(get("/api/session.export"), false).await.unwrap(), FetchResponse::text(403, "forbidden"));
        assert_eq!(calls.get(), 0);
        assert_eq!(connection.fetch(get("/api/session.export"), true).await.unwrap().status, 200);
    }
}
