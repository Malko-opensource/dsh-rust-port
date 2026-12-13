//! `@deepseek-ai/dsh-llm-deepseek-account` (packages/llm/llm-deepseek-account/src):
//! account-token authentication, the account model listing, and version gating for the
//! DeepSeek account route `deepseek-account`. The sign-in comes from `deepseekAuth`, which
//! reads the optional `deepseekAccount` service.
use super::auth::{AuthConnection, AuthKind, AuthRequest, Billing, DeepSeekAccountService, DeepSeekAuth, Destination};
use super::config::{
    base_url_env, catalog_model_info, model_listing_url, resolve_adapter_options, resolve_listing_timing,
    resolve_models, CatalogModel, Connection, ListingSettings,
};
use super::listed_catalog::{resolve_listed_catalog, CatalogInput, ListedCatalog};
use super::listing::{ModelListing, VERSION};
use super::listing_cache::ListingView;
use super::provider::{
    create_model_listing_cache, register_deepseek_provider, HttpTransport, MessagesTransport, ProviderHooks,
    RequestAuth, RouteConnection,
};
use super::{AccountSignedOut, LlmError, ModelSignInRequired};
use crate::agent_inbox_driver::CancelCause;
use crate::plugin_host::context::Scope;
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::AgentError;
use crate::plugin_host::registries::{AgentRef, AgentStatusKind};
use crate::plugin_host::{BoxFuture, Context};
use serde_json::Value;
use std::sync::{Arc, Mutex};

pub const NAME: &str = "llm-deepseek-account";
pub const PROVIDER: &str = "deepseek-account";
const LOG_TAG: &str = "[llm-deepseek-account]";
const SIGNED_OUT_MID_REQUEST: &str =
    "The DeepSeek account signed out before this request finished. Sign in to DeepSeek to use the account provider.";
const SIGN_IN_REQUIRED: &str =
    "Sign in to DeepSeek to use the account provider. The request destination must allow account authentication.";

/// `ResolvedAccountOptions`.
#[derive(Clone, Debug)]
pub struct AccountOptions {
    pub protocol: Connection,
    pub catalog: ListingSettings,
    /// Overrides by model id, holding only the fields each one declares.
    pub overrides: Vec<(String, CatalogModel)>,
}

/// `resolveOverride(id, override)`.
fn resolve_override(id: &str, layer: &Value) -> Result<CatalogModel, String> {
    if id.is_empty() {
        return Err("llm-deepseek-account: modelOverrides keys must be non-empty model ids".into());
    }
    let fields = layer.as_object().ok_or_else(|| format!("llm-deepseek-account: modelOverrides.{id} must be an object"))?;
    if fields.contains_key("id") {
        return Err(format!("llm-deepseek-account: modelOverrides.{id} sets \"id\", which is its key"));
    }
    // Unset fields and empty lists are inherited.
    let declared: serde_json::Map<String, Value> = fields
        .iter()
        .filter(|(_, value)| !value.is_null() && !value.as_array().is_some_and(Vec::is_empty))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    let invalid = |error: String| format!("llm-deepseek-account: modelOverrides.{id} is invalid: Error: {error}");
    let mut probe = serde_json::Map::new();
    probe.insert("inputModalities".into(), serde_json::json!(["text", "image"]));
    probe.extend(declared.clone());
    probe.insert("id".into(), id.into());
    let model = CatalogModel::from_json(&Value::Object(probe), "llm-deepseek").map_err(invalid)?;
    resolve_models(Some(std::slice::from_ref(&model))).map_err(invalid)?;
    let mut layer = CatalogModel::from_json(&Value::Object(declared), "llm-deepseek").map_err(invalid)?;
    layer.id = id.to_owned();
    Ok(layer)
}

/// `resolveAccountOptions(options, environment)`.
pub fn resolve_options(config: &Value, base_url_env: Option<&str>) -> Result<AccountOptions, String> {
    if config.get("models").is_some() {
        return Err("llm-deepseek-account: models is no longer configurable; the account /models listing supplies the catalog. Remove models from this entry and adjust single models with modelOverrides.<model id>".into());
    }
    let (timeout_ms, max_age_ms) = resolve_listing_timing(config, NAME)?;
    let protocol = resolve_adapter_options(config, base_url_env)?;
    let catalog = ListingSettings { url: model_listing_url(&protocol.base_url)?, timeout_ms, max_age_ms };
    let overrides = match config.get("modelOverrides") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Object(entries)) => entries
            .iter()
            .map(|(id, layer)| resolve_override(id, layer).map(|layer| (id.clone(), layer)))
            .collect::<Result<_, _>>()?,
        Some(_) => return Err("llm-deepseek-account: modelOverrides must be an object".into()),
    };
    Ok(AccountOptions { protocol, catalog, overrides })
}

/// Whether a running agent's latest request used the account route. The port reads the
/// agent's current model selection (`agent.model.current()`), not the latest bound request
/// context, which the agent handle does not expose (spine ask).
fn is_running_account_task(agent: &AgentRef, provider: &str) -> bool {
    agent.status() == AgentStatusKind::Running
        && agent.model_current().is_some_and(|selection| selection.provider == provider)
}

/// The agents of the optional `agents` registry (`ctx.get('agents')?.list()`).
fn listed_agents(ctx: &Context) -> Vec<AgentRef> {
    if let Some(agents) = ctx.get::<crate::plugins::agent_loop::Agents>("agents") {
        return agents.list();
    }
    #[cfg(test)]
    if let Some(agents) = ctx.get::<tests::ListedAgents>("agents") {
        return agents.0.clone();
    }
    Vec::new()
}

/// `cancelAccountTasks(ctx, provider)`: end the running agents on the account route,
/// keeping their inboxes.
pub fn cancel_account_tasks(ctx: &Context, provider: &str) {
    for agent in listed_agents(ctx) {
        if is_running_account_task(&agent, provider) {
            let _ = agent.cancel(CancelCause::Hook { reason: "deepseek-account/signed-out".into() }, true);
        }
    }
}

/// A child scope that starts once its injections are mounted (`ctx.inject([...], apply)`).
struct Scoped {
    name: &'static str,
    inject: &'static [&'static str],
    apply: Arc<dyn Fn(&Context) -> Result<(), String> + Send + Sync>,
}

impl Plugin for Scoped {
    fn name(&self) -> &str {
        self.name
    }
    fn inject(&self) -> Inject {
        Inject::required(self.inject)
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        (self.apply)(ctx)
    }
}

fn inject(ctx: &Context, name: &'static str, names: &'static [&'static str], apply: impl Fn(&Context) -> Result<(), String> + Send + Sync + 'static) -> Result<(), String> {
    ctx.plugin(Arc::new(Scoped { name, inject: names, apply: Arc::new(apply) }), Value::Null, Scope::default())?;
    Ok(())
}

/// `installAccountTaskCancellation(ctx, provider)`.
pub fn install_account_task_cancellation(ctx: &Context, provider: &'static str) -> Result<(), String> {
    inject(ctx, "llm-deepseek-account: account tasks", &["agents"], move |scope| {
        let emitter = scope.clone();
        scope.on::<AgentError>(Arc::new(move |_agent: &AgentRef, _turn, _step, message: &str| {
            // The agent loop reports the failure text only (spine ask: the failure code).
            if message == SIGN_IN_REQUIRED || message == SIGNED_OUT_MID_REQUEST {
                for listener in emitter.listeners::<ModelSignInRequired>() {
                    listener();
                }
            }
        }))?;
        let cancelling = scope.clone();
        scope.on::<AccountSignedOut>(Arc::new(move || cancel_account_tasks(&cancelling, provider)))?;
        inject(scope, "llm-deepseek-account: running task report", &["deepseekAccount"], move |reporting| {
            let account = reporting.get::<DeepSeekAccountService>("deepseekAccount").ok_or("deepseekAccount is unavailable")?;
            let agents = reporting.clone();
            let dispose = account.0.register_running_task_report(Arc::new(move || {
                listed_agents(&agents).iter().any(|agent| is_running_account_task(agent, provider))
            }));
            reporting.effect(dispose)?;
            Ok(())
        })
    })
}

/// The `@deepseek-ai/dsh-llm-deepseek-account` plugin.
pub struct AccountRoute;

impl Plugin for AccountRoute {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-llm-deepseek-account"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["llm", "deepseekAuth"])
    }
    /// Every Config field is `.volatile()`.
    fn volatile_paths(&self) -> Vec<Vec<String>> {
        vec![Vec::new()]
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        apply(ctx, config, Arc::new(HttpTransport::default()), None)
    }
}

type Settings = Arc<dyn Fn() -> Result<AccountOptions, String> + Send + Sync>;

/// `apply(ctx, config)`; `transport` and `load` are the network seams tests replace.
pub(crate) fn apply(
    ctx: &Context,
    config: Value,
    transport: Arc<dyn MessagesTransport>,
    load: Option<super::listing_cache::LoadFn>,
) -> Result<(), String> {
    let environment = base_url_env(ctx);
    let fiber = ctx.fiber().clone();
    let settings: Settings = Arc::new(move || {
        let current = fiber.config().unwrap_or_else(|| config.clone());
        resolve_options(&current, environment.as_deref())
    });
    settings()?;
    let auth = ctx.get::<DeepSeekAuth>("deepseekAuth").ok_or("llm-deepseek-account: the deepseekAuth service is unavailable")?;
    {
        let settings = settings.clone();
        let dispose = auth
            .connect(AuthKind::Account, PROVIDER, Arc::new(move || Ok(AuthConnection::at(settings()?.protocol.base_url))))
            .map_err(|error| error.message)?;
        ctx.effect(dispose)?;
    }
    let supported = resolve_models(None)?;
    let request_credential = {
        let auth = auth.clone();
        Arc::new(move |base_url: String, endpoint: String| {
            let auth = auth.clone();
            let request = AuthRequest {
                consumer: NAME.into(),
                accepts: vec![AuthKind::Account],
                billing: Some(Billing::Only(AuthKind::Account)),
                route: None,
                destination: Destination::Url(endpoint),
                connections: vec![(AuthKind::Account, AuthConnection::at(base_url))],
                api_key_headers: None,
            };
            Box::pin(async move { auth.authorize(&request, None).await })
                as BoxFuture<'static, Result<Option<super::auth::Authorization>, super::auth::AuthError>>
        })
    };
    let resolve_auth = {
        let request_credential = request_credential.clone();
        let ctx = ctx.clone();
        Arc::new(move |connection: RouteConnection, endpoint: String| -> BoxFuture<'static, Result<Option<RequestAuth>, LlmError>> {
            let credential = request_credential(connection.protocol.base_url.clone(), endpoint);
            let ctx = ctx.clone();
            Box::pin(async move {
                let Some(credential) = credential.await.map_err(|error| LlmError::foreign(error.message))? else {
                    return Ok(None);
                };
                let revoked = credential.revoked.clone();
                let reject = credential.reject.clone();
                let on_request_error = Arc::new(move |error: LlmError| -> BoxFuture<'static, LlmError> {
                    let revoked = revoked.clone();
                    let reject = reject.clone();
                    let ctx = ctx.clone();
                    Box::pin(async move {
                        let signed_out = || revoked.as_ref().is_some_and(|signal| *signal.borrow());
                        let mapped = if signed_out() {
                            LlmError::new(SIGNED_OUT_MID_REQUEST, "ACCOUNT_SIGN_IN_REQUIRED")
                        } else if error.name != "LlmError" {
                            error
                        } else if error.code == "QUOTA" {
                            LlmError { code: "ACCOUNT_QUOTA".into(), ..error }
                        } else if error.status != Some(401) {
                            error
                        } else {
                            let rejected = LlmError { code: "ACCOUNT_TOKEN_INVALID".into(), ..error };
                            if let Some(reject) = &reject {
                                reject().await;
                            }
                            rejected
                        };
                        // A request can outlive this plugin: once its credential is signed out,
                        // the request ends this route's tasks itself.
                        if signed_out() {
                            cancel_account_tasks(&ctx, PROVIDER);
                        }
                        mapped
                    })
                });
                Ok(Some(RequestAuth {
                    headers: credential.headers,
                    revoked: credential.revoked,
                    on_request_error: Some(on_request_error),
                }))
            })
        })
    };
    let catalog_cache = {
        let settings_listing = settings.clone();
        let settings_credential = settings.clone();
        let request_credential = request_credential.clone();
        create_model_listing_cache(
            ctx,
            NAME,
            PROVIDER,
            Arc::new(move || Ok(Some(settings_listing()?.catalog))),
            Arc::new(move |url| {
                let base = settings_credential().map(|settings| settings.protocol.base_url);
                let request_credential = request_credential.clone();
                Box::pin(async move {
                    let credential = request_credential(base?, url).await.map_err(|error| error.message)?;
                    Ok(credential.map(|credential| credential.headers))
                })
            }),
            load,
        )?
    };
    let logged: Arc<Mutex<Option<Arc<ModelListing>>>> = Arc::default();
    let connection_of = {
        let settings = settings.clone();
        Arc::new(move |view: &ListingView| -> Result<(RouteConnection, ListedCatalog), String> {
            let resolved = settings()?;
            let catalog = resolve_listed_catalog(&CatalogInput {
                listing: view.listing.as_deref().map(|listing| &listing.entries[..]),
                supported: &supported,
                overrides: &resolved.overrides,
                route_max_tokens: resolved.protocol.max_tokens,
                client_version: VERSION,
            })?;
            {
                let mut logged = logged.lock().unwrap();
                let same = match (&*logged, &view.listing) {
                    (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                    (None, None) => true,
                    _ => false,
                };
                if !same {
                    *logged = view.listing.clone();
                    for problem in &catalog.problems {
                        eprintln!("{LOG_TAG} {problem}");
                    }
                }
            }
            let mut protocol = resolved.protocol;
            protocol.models = catalog.resolution.clone();
            Ok((RouteConnection { protocol, refusals: catalog.refusals.clone(), api_key_env: None }, catalog))
        })
    };
    let hooks = ProviderHooks {
        provider_name: "DeepSeek Account",
        options: {
            let catalog_cache = catalog_cache.clone();
            let connection_of = connection_of.clone();
            Arc::new(move || Ok(connection_of(&catalog_cache.current())?.0))
        },
        connect: {
            let catalog_cache = catalog_cache.clone();
            let connection_of = connection_of.clone();
            let settings = settings.clone();
            Arc::new(move |signal| {
                let catalog_cache = catalog_cache.clone();
                let connection_of = connection_of.clone();
                let settings = settings.clone();
                Box::pin(async move {
                    let listing = settings().map_err(LlmError::foreign)?.catalog;
                    let view = catalog_cache.view(&listing, Some(signal)).await?;
                    Ok(connection_of(&view).map_err(LlmError::foreign)?.0)
                })
            })
        },
        resolve_auth,
        missing_credential: Arc::new(|_connection, _provider| LlmError::new(SIGN_IN_REQUIRED, "ACCOUNT_SIGN_IN_REQUIRED")),
        discover_models: {
            let catalog_cache = catalog_cache.clone();
            let connection_of = connection_of.clone();
            let settings = settings.clone();
            Arc::new(move |provider| {
                let catalog_cache = catalog_cache.clone();
                let connection_of = connection_of.clone();
                let settings = settings.clone();
                Box::pin(async move {
                    let view = catalog_cache.view(&settings()?.catalog, None).await.map_err(|error| error.message)?;
                    if !view.authenticated {
                        return Ok(Vec::new());
                    }
                    let (_, catalog) = connection_of(&view)?;
                    Ok(catalog
                        .offered
                        .iter()
                        .map(|model| catalog_model_info(&provider, model, catalog.badges.get(&model.id)))
                        .collect())
                })
            })
        },
    };
    register_deepseek_provider(ctx, PROVIDER, hooks, transport)?;
    install_account_task_cancellation(ctx, PROVIDER)
}

#[cfg(test)]
#[path = "account_tests.rs"]
mod tests;
