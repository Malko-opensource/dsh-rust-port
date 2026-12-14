//! `@deepseek-ai/dsh-llm-deepseek-api-key` (packages/llm/llm-deepseek-api-key/src): API-key
//! authentication, credential-gated discovery, and the official model listing for the
//! official DeepSeek route `deepseek-official`.
use super::auth::{AuthConnection, AuthError, AuthKind, AuthRequest, Billing, DeepSeekAuth, Destination};
use super::config::{
    base_url_env, catalog_model_info, is_built_in_catalog, model_listing_url, resolve_adapter_options,
    resolve_listing_timing, Connection, ListingSettings, PUBLIC_BASE_URL,
};
use super::listed_catalog::{resolve_listed_catalog, CatalogInput};
use super::listing::{ModelListing, VERSION};
use super::listing_cache::{ListingView, ModelListingCache};
use super::provider::{
    create_model_listing_cache, register_deepseek_provider, HttpTransport, MessagesTransport, ProviderHooks,
    RequestAuth, RouteConnection,
};
use super::LlmError;
use crate::plugin_host::events::LoaderVolatileUpdate;
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::{BoxFuture, Context};
use reqwest::Url;
use serde_json::Value;
use std::sync::{Arc, Mutex};

pub const NAME: &str = "llm-deepseek-api-key";
pub const PROVIDER: &str = "deepseek-official";
const LOG_TAG: &str = "[llm-deepseek-api-key]";

/// `ResolvedDeepSeekOptions` of this route: protocol settings, the credential reference, and
/// the official listing this generation follows.
#[derive(Clone, Debug)]
pub struct ApiKeyOptions {
    pub protocol: Connection,
    pub api_key_env: String,
    pub listing: Option<ListingSettings>,
}

/// `resolveAdapterOptions(config, environment)` of the API-key route.
pub fn resolve_options(config: &Value, base_url_env: Option<&str>) -> Result<ApiKeyOptions, String> {
    let (timeout_ms, max_age_ms) = resolve_listing_timing(config, NAME)?;
    let protocol = resolve_adapter_options(config, base_url_env)?;
    let official = Url::parse(PUBLIC_BASE_URL).map(|url| url.origin().ascii_serialization()).unwrap_or_default();
    let origin = Url::parse(&protocol.base_url).map(|url| url.origin().ascii_serialization()).unwrap_or_default();
    let listed = origin == official && is_built_in_catalog(&protocol.models);
    let api_key_env = match config.get("apiKeyEnv") {
        None | Some(Value::Null) => "DEEPSEEK_API_KEY".to_owned(),
        Some(Value::String(reference)) => reference.clone(),
        Some(_) => return Err("llm-deepseek-api-key: apiKeyEnv must be a string".into()),
    };
    let api_key_env = crate::plugins::credentials::credential_ref(&api_key_env)?;
    let listing = if listed {
        Some(ListingSettings { url: model_listing_url(&protocol.base_url)?, timeout_ms, max_age_ms })
    } else {
        None
    };
    Ok(ApiKeyOptions { protocol, api_key_env, listing })
}

/// Map a `deepseekAuth` failure: an unusable key is this route's `INVALID_CREDENTIAL`;
/// other failures propagate with their own code.
fn auth_failure(error: AuthError) -> LlmError {
    match error.code {
        "INVALID_CREDENTIAL" => LlmError::new(error.message, "INVALID_CREDENTIAL"),
        "STORE" => LlmError::foreign(error.message),
        "ABORTED" => LlmError::aborted(),
        code => LlmError { name: "DeepSeekAuthError", ..LlmError::new(error.message, code) },
    }
}

/// The `@deepseek-ai/dsh-llm-deepseek-api-key` plugin.
pub struct ApiKeyRoute;

impl Plugin for ApiKeyRoute {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-llm-deepseek-api-key"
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

type Options = Arc<dyn Fn() -> Result<ApiKeyOptions, String> + Send + Sync>;

/// `apply(ctx, config)`; `transport` and `load` are the network seams tests replace.
pub(crate) fn apply(
    ctx: &Context,
    config: Value,
    transport: Arc<dyn MessagesTransport>,
    load: Option<super::listing_cache::LoadFn>,
) -> Result<(), String> {
    let settings_ns = ctx.fiber().entry_id.clone().unwrap_or_else(|| NAME.to_owned());
    let fiber = ctx.fiber().clone();
    let environment = base_url_env(ctx);
    let options: Options = Arc::new(move || {
        let current = fiber.config().unwrap_or_else(|| config.clone());
        resolve_options(&current, environment.as_deref())
    });
    options()?;
    let auth = ctx.get::<DeepSeekAuth>("deepseekAuth").ok_or("llm-deepseek-api-key: the deepseekAuth service is unavailable")?;
    {
        let options = options.clone();
        let owner = settings_ns.clone();
        let dispose = auth
            .connect(
                AuthKind::ApiKey,
                PROVIDER,
                Arc::new(move || {
                    let connection = options()?;
                    Ok(AuthConnection {
                        base_url: connection.protocol.base_url,
                        reference: Some(connection.api_key_env),
                        owner: Some(owner.clone()),
                    })
                }),
            )
            .map_err(|error| error.message)?;
        ctx.effect(dispose)?;
    }
    let resolve_auth = {
        let auth = auth.clone();
        let consumer = settings_ns.clone();
        Arc::new(move |connection: ApiKeyOptions, endpoint: String| -> BoxFuture<'static, Result<Option<RequestAuth>, LlmError>> {
            let auth = auth.clone();
            let request = AuthRequest {
                consumer: consumer.clone(),
                accepts: vec![AuthKind::ApiKey],
                billing: Some(Billing::Only(AuthKind::ApiKey)),
                route: None,
                destination: Destination::Url(endpoint),
                connections: vec![(
                    AuthKind::ApiKey,
                    AuthConnection {
                        base_url: connection.protocol.base_url.clone(),
                        reference: Some(connection.api_key_env.clone()),
                        owner: None,
                    },
                )],
                api_key_headers: Some(vec!["x-api-key".into()]),
            };
            Box::pin(async move {
                let authorization = auth.authorize(&request, None).await.map_err(auth_failure)?;
                Ok(authorization.map(|authorization| RequestAuth {
                    headers: authorization.headers,
                    revoked: authorization.revoked,
                    on_request_error: None,
                }))
            })
        })
    };
    let listings = {
        let settings_options = options.clone();
        let credential_options = options.clone();
        let resolve_auth = resolve_auth.clone();
        create_model_listing_cache(
            ctx,
            NAME,
            PROVIDER,
            Arc::new(move || Ok(settings_options()?.listing)),
            Arc::new(move |url| {
                let resolve_auth = resolve_auth.clone();
                let connection = credential_options();
                Box::pin(async move {
                    let connection = connection?;
                    Ok(resolve_auth(connection, url).await.map_err(|error| error.message)?.map(|auth| auth.headers))
                })
            }),
            load,
        )?
    };
    let reported: Arc<Mutex<Option<Arc<ModelListing>>>> = Arc::default();
    let connection_of = {
        let reported = reported.clone();
        Arc::new(move |connection: &ApiKeyOptions, view: Option<&ListingView>| -> Result<(RouteConnection, Vec<Value>), String> {
            let Some(view) = view else {
                return Ok((
                    RouteConnection {
                        protocol: connection.protocol.clone(),
                        refusals: Default::default(),
                        api_key_env: Some(connection.api_key_env.clone()),
                    },
                    connection.protocol.models.iter().map(|model| catalog_model_info(PROVIDER, model, None)).collect(),
                ));
            };
            let catalog = resolve_listed_catalog(&CatalogInput {
                listing: view.listing.as_deref().map(|listing| &listing.entries[..]),
                supported: &connection.protocol.models,
                overrides: &[],
                route_max_tokens: connection.protocol.max_tokens,
                client_version: VERSION,
            })?;
            {
                let mut reported = reported.lock().unwrap();
                let same = match (&*reported, &view.listing) {
                    (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                    (None, None) => true,
                    _ => false,
                };
                if !same {
                    *reported = view.listing.clone();
                    for problem in &catalog.problems {
                        eprintln!("{LOG_TAG} {problem}");
                    }
                }
            }
            let offered = catalog
                .offered
                .iter()
                .map(|model| catalog_model_info(PROVIDER, model, catalog.badges.get(&model.id)))
                .collect();
            let mut protocol = connection.protocol.clone();
            protocol.models = catalog.resolution;
            Ok((
                RouteConnection { protocol, refusals: catalog.refusals, api_key_env: Some(connection.api_key_env.clone()) },
                offered,
            ))
        })
    };
    let hooks = ProviderHooks {
        provider_name: "DeepSeek API",
        options: {
            let options = options.clone();
            let listings = listings.clone();
            let connection_of = connection_of.clone();
            Arc::new(move || {
                let connection = options()?;
                let view = connection.listing.as_ref().map(|_| listings.current());
                Ok(connection_of(&connection, view.as_ref())?.0)
            })
        },
        connect: {
            let options = options.clone();
            let listings = listings.clone();
            let connection_of = connection_of.clone();
            Arc::new(move |signal| {
                let options = options.clone();
                let listings = listings.clone();
                let connection_of = connection_of.clone();
                Box::pin(async move {
                    let connection = options().map_err(LlmError::foreign)?;
                    let Some(listing) = connection.listing.clone() else {
                        return Ok(connection_of(&connection, None).map_err(LlmError::foreign)?.0);
                    };
                    let view = match listings.view(&listing, Some(signal.clone())).await {
                        Ok(view) => Some(view),
                        Err(error) if *signal.borrow() => return Err(error),
                        // The cache keeps the previous credential's listing; `resolveAuth`
                        // reports the failure on the model request.
                        Err(_) => None,
                    };
                    Ok(connection_of(&connection, view.as_ref()).map_err(LlmError::foreign)?.0)
                })
            })
        },
        resolve_auth: {
            let resolve_auth = resolve_auth.clone();
            Arc::new(move |connection: RouteConnection, endpoint: String| {
                let resolve_auth = resolve_auth.clone();
                let options = ApiKeyOptions {
                    api_key_env: connection.api_key_env.clone().unwrap_or_else(|| "DEEPSEEK_API_KEY".into()),
                    protocol: connection.protocol,
                    listing: None,
                };
                Box::pin(async move { resolve_auth(options, endpoint).await })
            })
        },
        missing_credential: Arc::new(|connection: &RouteConnection, _provider: &str| {
            let reference = connection.api_key_env.clone().unwrap_or_else(|| "DEEPSEEK_API_KEY".into());
            LlmError::new(
                format!(
                    "llm-deepseek: no API key for provider route \"{PROVIDER}\"; store {reference} through the credentials service (the web Models page writes it), or export {reference} in the launching environment"
                ),
                "MISSING_CREDENTIAL",
            )
        }),
        discover_models: {
            let options = options.clone();
            let listings = listings.clone();
            let resolve_auth = resolve_auth.clone();
            let connection_of = connection_of.clone();
            Arc::new(move |_provider| {
                let options = options.clone();
                let listings = listings.clone();
                let resolve_auth = resolve_auth.clone();
                let connection_of = connection_of.clone();
                Box::pin(async move {
                    let connection = options()?;
                    let Some(listing) = connection.listing.clone() else {
                        let base = connection.protocol.base_url.clone();
                        if resolve_auth(connection.clone(), base).await.map_err(|error| error.message)?.is_none() {
                            return Ok(Vec::new());
                        }
                        return Ok(connection_of(&connection, None)?.1);
                    };
                    let view = listings.view(&listing, None).await.map_err(|error| error.message)?;
                    if !view.authenticated {
                        return Ok(Vec::new());
                    }
                    Ok(connection_of(&connection, Some(&view))?.1)
                })
            })
        },
    };
    register_deepseek_provider(ctx, PROVIDER, hooks, transport)?;
    // Starting or stopping to follow the listing discards it.
    let following = Arc::new(Mutex::new(options()?.listing.is_some()));
    let follow_options = options.clone();
    let follow_cache: Arc<ModelListingCache> = listings;
    ctx.on::<LoaderVolatileUpdate>(Arc::new(move |_paths, _config| {
        let Ok(next) = follow_options().map(|options| options.listing.is_some()) else {
            return;
        };
        let mut following = following.lock().unwrap();
        if next != *following {
            follow_cache.invalidate();
        }
        *following = next;
    }))?;
    Ok(())
}

#[cfg(test)]
#[path = "api_key_tests.rs"]
mod tests;
