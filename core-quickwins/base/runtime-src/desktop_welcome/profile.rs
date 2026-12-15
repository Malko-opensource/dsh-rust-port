use super::{contract, credentials::valid_ref};
use crate::{package_resources::CATALOG, profile_tree::truthy};
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use url::Url;

const FAILED: &str = "desktop welcome: Web RPC failed";
const UNSUPPORTED: &str = "desktop welcome: active configuration requires the Host plugin loader";
const PREFIX: &str = "@deepseek-ai/dsh-";
const ROLES: &[(&str, &str)] = &[
    ("api-gateway", "typertGateway"),
    ("typert-registry", "typert"),
    ("api-remote-access", "remoteAccess"),
    ("config-editor", "configEditor"),
    ("settings", "settings"),
    ("api-settings-controller", "settingsController"),
    ("credentials-local", "credentials"),
    ("authorization", "authorization"),
    ("deepseek-account", "deepseekAccount"),
    ("deepseek-auth", "deepseekAuth"),
    ("llm", "llm"),
    ("llm-pi-ai", "piAiProviders"),
    ("llm-pi-ai/provider", ""),
    ("llm-deepseek-api-key", ""),
    ("llm-deepseek-account", ""),
    ("client-locale", ""),
    ("client-ui-theme", ""),
    ("client-product-analytics", "productAnalytics"),
    ("host-product-telemetry-otel", "productTelemetry"),
];

#[derive(Clone)]
pub(super) struct Selection {
    pub(super) storage: Option<Value>,
    pub(super) settings: bool,
    pub(super) llm: bool,
    pub(super) origin: Result<Option<String>, String>,
    pub(super) analytics: Option<bool>,
    pub(super) namespaces: Value,
    pub(super) providers: Result<Value, String>,
}
struct Entry<'a> {
    role: &'static str,
    id: &'a str,
    config: Value,
    requires: Vec<String>,
}

fn known(name: &str) -> bool {
    if matches!(name, "cordis:group" | "cordis:import") {
        return true;
    }
    let mut pieces = name.split('/');
    let first = pieces.next().unwrap_or_default();
    let bare = if first.starts_with('@') {
        format!("{first}/{}", pieces.next().unwrap_or_default())
    } else {
        first.to_owned()
    };
    CATALOG.packages.get(&bare).is_some_and(|p| p.installed)
}
fn entries<'a>(
    out: &mut Vec<Entry<'a>>,
    rows: &'a [Value],
    conditional: bool,
    requires: &[String],
    locale_only: bool,
) -> Result<(), String> {
    for row in rows {
        let name = row["name"].as_str().unwrap_or("");
        let flag = row.get("disabled");
        let conditional = match flag.and_then(|v| v.get("__jsExpr")).and_then(Value::as_str) {
            Some(
                "!ctx.get('profileContext')" | "ctx.get('profileContext')?.name !== 'desktop'",
            ) => conditional,
            Some("ctx.get('profileContext')?.name === 'desktop'") => continue,
            Some(_) => true,
            None if truthy(flag) => continue,
            None => conditional,
        };
        let scoped = ["isolate", "intercept"].iter().any(|field| {
            row.get(field).is_some_and(|v| {
                truthy(Some(v))
                    && v.as_object().is_none_or(|m| {
                        m.keys().any(|k| {
                            k == "__jsExpr"
                                || k == "profileContext"
                                || k == "credentialsController"
                                || ROLES.iter().any(|(_, s)| s == k)
                        })
                    })
            })
        });
        let conditional = conditional || scoped;
        let mut needs = requires.to_vec();
        match row.get("inject") {
            None | Some(Value::Null) => (),
            Some(Value::Array(names)) => {
                for name in names {
                    needs.push(name.as_str().ok_or(UNSUPPORTED)?.to_owned());
                }
            }
            Some(Value::Object(map)) => needs.extend(map.keys().cloned()),
            _ => return Err(UNSUPPORTED.into()),
        }
        if truthy(row.get("group")) {
            if let Some(children) = row["config"].as_array() {
                entries(out, children, conditional, &needs, locale_only)?;
            }
        }
        if name.is_empty() || name == "cordis:group" || name == "cordis:import" {
            continue;
        }
        if name == "cordis:include" || name == "@deepseek-ai/cordis-plugin-include" || !known(name)
        {
            return Err(UNSUPPORTED.into());
        }
        let role = name
            .strip_prefix(PREFIX)
            .and_then(|short| ROLES.iter().find(|(r, _)| *r == short));
        let id = row["id"].as_str().unwrap_or("");
        if let Some((role, _)) = role {
            if locale_only
                && !matches!(
                    *role,
                    "client-locale"
                        | "config-editor"
                        | "settings"
                        | "api-settings-controller"
                        | "api-gateway"
                        | "typert-registry"
                        | "api-remote-access"
                )
            {
                continue;
            }
            if conditional
                || needs
                    .iter()
                    .any(|k| k != "profileContext" && !ROLES.iter().any(|(_, s)| s == k))
            {
                return Err(UNSUPPORTED.into());
            }
            let config = match row.get("config") {
                None | Some(Value::Null) => json!({}),
                Some(v) if v.is_object() && v.get("__jsExpr").is_none() => v.clone(),
                _ => return Err(UNSUPPORTED.into()),
            };
            out.push(Entry {
                role,
                id,
                config,
                requires: needs,
            });
        } else if matches!(id, "locale" | "ui-theme" | "llm-deepseek") {
            return Err(UNSUPPORTED.into());
        }
    }
    Ok(())
}
fn inject(role: &str) -> &'static [&'static str] {
    match role {
        "settings" => &["configEditor", "profileContext"],
        "api-gateway" => &["typert", "remoteAccess"],
        "authorization" => &["credentials"],
        "deepseek-account" => &["credentials", "authorization"],
        "llm-deepseek-api-key" | "llm-deepseek-account" => &["llm", "deepseekAuth"],
        "llm-pi-ai" => &["llm"],
        "llm-pi-ai/provider" => &["piAiProviders"],
        "client-product-analytics" => &["deepseekAccount", "productTelemetry"],
        _ => &[],
    }
}
fn account_origin(config: &Value) -> Result<String, String> {
    // Native cold-state does not open a login attempt. Refuse unported
    // deployment options whose activation/validation could alter account availability.
    let fields = config.as_object().ok_or(UNSUPPORTED)?;
    if fields.keys().any(|k| {
        !matches!(
            k.as_str(),
            "platformOrigin"
                | "harnessOrigin"
                | "inferenceOrigin"
                | "allowLoopbackHttp"
                | "desktopPlatform"
                | "rewriteBrowserOrigin"
        )
    }) {
        return Err(UNSUPPORTED.into());
    }
    if let Some(v) = fields.get("desktopPlatform") {
        if !(v.is_null()||matches!(v.as_str(),Some("win32"|"darwin"))||v["__jsExpr"].as_str()==Some("ctx.get('profileContext')?.name === 'desktop' && ['darwin', 'win32'].includes(process.platform) ? process.platform : null")){return Err(UNSUPPORTED.into());}
    }
    for key in ["allowLoopbackHttp", "rewriteBrowserOrigin"] {
        if fields.get(key).is_some_and(|v| !v.is_boolean()) {
            return Err(FAILED.into());
        }
    }
    let allow = config["allowLoopbackHttp"] == true;
    let mut platform = String::new();
    for (key, default) in [
        ("platformOrigin", contract::PLATFORM_ORIGIN),
        ("harnessOrigin", "https://harness.deepseek.com"),
        ("inferenceOrigin", "https://api.deepseek.com"),
    ] {
        let input = fields
            .get(key)
            .map(|v| v.as_str().ok_or(FAILED))
            .transpose()?
            .unwrap_or(default);
        let url = Url::parse(input).map_err(|_| FAILED)?;
        let loopback = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
        if !url.username().is_empty()
            || url.password().is_some()
            || url.path() != "/"
            || url.query().is_some()
            || url.fragment().is_some()
            || !(url.scheme() == "https"
                || url.scheme() == "http" && (key == "inferenceOrigin" || allow && loopback))
        {
            return Err(FAILED.into());
        }
        if key == "platformOrigin" {
            platform = url.origin().ascii_serialization();
        }
    }
    Ok(platform)
}
fn projected_reference(profile: &Value) -> Result<Value, String> {
    let fields = profile.as_object().ok_or(UNSUPPORTED)?;
    // All other PI effective-profile options require its model/retry/catalog
    // validators. An unverified route is never a negative authentication fact.
    if fields.keys().any(|k| {
        !matches!(
            k.as_str(),
            "apiKeyEnv" | "displayName" | "baseURL" | "provider"
        )
    }) {
        return Err(UNSUPPORTED.into());
    }
    for name in ["baseURL", "displayName"] {
        if fields
            .get(name)
            .is_some_and(|v| !v.as_str().is_some_and(|s| !s.is_empty()))
        {
            return Err(FAILED.into());
        }
    }
    match fields.get("apiKeyEnv") {
        None => Ok(json!({})),
        Some(value) if value.as_str().is_some_and(valid_ref) => Ok(json!({"apiKeyEnv":value})),
        _ => Err(FAILED.into()),
    }
}
fn addresses(active: &[&Entry], namespaces: &mut Vec<Value>) -> Result<Value, String> {
    let mut directory = Vec::new();
    let mut pi = indexmap::IndexMap::new();
    let mut native = HashSet::new();
    for entry in active {
        let ns = entry.id;
        match entry.role {
            "llm-deepseek-api-key" | "llm-deepseek-account" => {
                let route = if entry.role == "llm-deepseek-api-key" {
                    "deepseek-official"
                } else {
                    "deepseek-account"
                };
                if !native.insert(route) {
                    return Err(FAILED.into());
                }
                directory.push(json!({"settingsNs":ns,"settingsPath":[]}));
            }
            "llm-pi-ai" => {
                let mut values = Map::new();
                if let Some(routes) = entry.config.get("providers") {
                    for (name, profile) in routes.as_object().ok_or(UNSUPPORTED)? {
                        if name.is_empty() || profile.get("provider").is_some() {
                            return Err(FAILED.into());
                        }
                        values.insert(name.clone(), projected_reference(profile)?);
                        pi.insert(
                            name.clone(),
                            json!({"settingsNs":ns,"settingsPath":["providers",name]}),
                        );
                    }
                }
                namespaces.push(json!({"ns":ns,"value":{"providers":values}}));
            }
            "llm-pi-ai/provider" => {
                let name = entry.config["provider"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .ok_or(FAILED)?;
                let value = projected_reference(&entry.config)?;
                namespaces.push(json!({"ns":ns,"value":value}));
                pi.insert(name.to_owned(), json!({"settingsNs":ns,"settingsPath":[]}));
            }
            _ => (),
        }
    }
    if pi.keys().any(|name| native.contains(name.as_str())) {
        return Err(FAILED.into());
    }
    directory.extend(pi.into_values());
    Ok(Value::Array(directory))
}

pub(super) fn select(rows: &[Value]) -> Result<Selection, String> {
    select_for(rows, false)
}
pub(super) fn select_for(rows: &[Value], locale_only: bool) -> Result<Selection, String> {
    let mut all = Vec::new();
    entries(&mut all, rows, false, &[], locale_only)?;
    let mut services = HashSet::from(["profileContext"]);
    loop {
        let before = services.len();
        for entry in &all {
            if inject(entry.role).iter().all(|k| services.contains(k))
                && entry.requires.iter().all(|k| services.contains(k.as_str()))
            {
                let (_, service) = ROLES.iter().find(|(role, _)| *role == entry.role).unwrap();
                if !service.is_empty() {
                    services.insert(*service);
                }
            }
        }
        if before == services.len() {
            break;
        }
    }
    let active: Vec<_> = all
        .iter()
        .filter(|e| {
            inject(e.role).iter().all(|k| services.contains(k))
                && e.requires.iter().all(|k| services.contains(k.as_str()))
        })
        .collect();
    let mut by_role = HashMap::new();
    let mut ids = HashSet::new();
    for e in &active {
        if !ids.insert(e.id) {
            return Err(UNSUPPORTED.into());
        }
        if by_role.insert(e.role, *e).is_some() && e.role != "llm-pi-ai/provider" {
            return Err(UNSUPPORTED.into());
        }
    }
    let gateway = services.contains("typertGateway");
    let settings =
        gateway && services.contains("settings") && services.contains("settingsController");
    let mut namespaces = Vec::new();
    for e in &active {
        let ns = e.id;
        let value = match e.role {
            "client-locale" => {
                let Some(effective) = crate::plugin_config::active_settings(
                    "packages/client/locale/src/index.ts", Some(&e.config),
                ).map_err(|_| UNSUPPORTED)? else { continue };
                match effective.get("preference") {
                    Some(value) => json!({"preference":value}),
                    None => json!({}),
                }
            }
            "client-ui-theme" => {
                let preference = e.config.get("preference");
                if preference.is_some_and(|v| v.get("__jsExpr").is_some()) {
                    return Err(UNSUPPORTED.into());
                }
                if let Some(v) = preference {
                    json!({"preference":v})
                } else {
                    json!({"preference":"system"})
                }
            }
            "llm-deepseek-api-key" => {
                if e.config
                    .as_object()
                    .is_none_or(|m| m.keys().any(|k| k != "apiKeyEnv"))
                {
                    return Err(UNSUPPORTED.into());
                }
                let reference = e
                    .config
                    .get("apiKeyEnv")
                    .map(|v| v.as_str().ok_or(UNSUPPORTED))
                    .transpose()?
                    .unwrap_or(contract::OFFICIAL_REF);
                if !valid_ref(reference) {
                    return Err(FAILED.into());
                }
                json!({"apiKeyEnv":reference})
            }
            "llm-deepseek-account" => json!({}),
            _ => continue,
        };
        namespaces.push(json!({"ns":ns,"value":value}));
    }
    let providers = addresses(&active, &mut namespaces);
    let origin = by_role
        .get("deepseek-account")
        .filter(|_| gateway)
        .map(|e| account_origin(&e.config))
        .transpose();
    let analytics = by_role
        .get("client-product-analytics")
        .filter(|_| gateway)
        .and_then(|e| match e.config.get("enabled") {
            None => Some(true),
            Some(v) => v.as_bool(),
        });
    Ok(Selection {
        storage: by_role.get("credentials-local").map(|e| e.config.clone()),
        settings,
        llm: gateway && services.contains("llm"),
        origin,
        analytics,
        namespaces: json!({"namespaces":namespaces}),
        providers,
    })
}
