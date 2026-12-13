//! packages/boot/plugin-manager/src/registry.ts: which registries one package
//! operation asks, in order, and what a failed attempt could not reach.
//! `None` is the registry pnpm's own configuration names (`null`).
use super::install_spec::ParsedInstallSpec;
use regex::Regex;
use std::sync::LazyLock;

/// A registry: an http(s) URL, or `None` for pnpm's own (`Registry`).
pub type Registry = Option<String>;

pub const OFFICIAL_NPM_REGISTRY: &str = "https://registry.npmjs.org/";
pub const NPMMIRROR_REGISTRY: &str = "https://registry.npmmirror.com/";

/// `REGISTRY_URL`.
pub static REGISTRY_URL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^https?://\S+$").unwrap());

/// The configured first registry, its fallbacks, and what pnpm's own
/// configuration names (`PluginRegistries`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginRegistries {
    pub registry: Registry,
    pub fallback_registries: Vec<String>,
    pub resolved: Option<String>,
}

impl PluginRegistries {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "registry": self.registry,
            "fallbackRegistries": self.fallback_registries,
            "resolved": self.resolved,
        })
    }
}

/// `normalizeRegistry(url)`.
pub fn normalize_registry(url: &str) -> Result<String, String> {
    let error = || format!("a registry must be an http(s) URL: {url}");
    let mut parsed = url::Url::parse(url).map_err(|_| error())?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err(error());
    }
    if !parsed.path().ends_with('/') {
        let path = format!("{}/", parsed.path());
        parsed.set_path(&path);
    }
    Ok(parsed.as_str().to_owned())
}

fn normalize(registry: &Registry) -> Result<Registry, String> {
    registry.as_deref().map(normalize_registry).transpose()
}

/// `registryPlan(requested, configured)`: never empty. `requested` is
/// `None` to defer to the configured first one, `Some(None)` for pnpm's own.
pub fn registry_plan(requested: Option<&Registry>, configured: &PluginRegistries) -> Result<Vec<Registry>, String> {
    let own = configured.resolved.as_deref().map(normalize_registry).transpose()?;
    let fallbacks = configured.fallback_registries.iter().map(|r| normalize_registry(r)).collect::<Result<Vec<_>, _>>()?;
    let own_is_public = own.as_ref().is_some_and(|own| own == OFFICIAL_NPM_REGISTRY || fallbacks.contains(own));
    let key_of = |registry: &Registry| -> Result<Option<String>, String> {
        match registry {
            None => Ok(own.clone()),
            Some(url) => normalize_registry(url).map(Some),
        }
    };
    let mut known: Vec<Registry> = Vec::new();
    let mut keys: Vec<Option<String>> = Vec::new();
    let candidates =
        std::iter::once(configured.registry.clone()).chain(configured.fallback_registries.iter().cloned().map(Some));
    for registry in candidates {
        if registry.is_none() && !own_is_public {
            continue;
        }
        let key = key_of(&registry)?;
        if keys.contains(&key) {
            continue;
        }
        known.push(normalize(&registry)?);
        keys.push(key);
    }
    let first = requested.cloned().unwrap_or_else(|| configured.registry.clone());
    let first_key = key_of(&first)?;
    let normalized_first = normalize(&first)?;
    if (first.is_none() || first_key == own) && !own_is_public {
        return Ok(vec![normalized_first]);
    }
    if !keys.contains(&first_key) {
        return Ok(vec![normalized_first]);
    }
    let mut plan = vec![normalized_first];
    plan.extend(known.into_iter().zip(keys).filter(|(_, key)| *key != first_key).map(|(registry, _)| registry));
    Ok(plan)
}

/// What a failed attempt could not reach (`attributeFailure`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attribution {
    Registry,
    SpecHost,
    Other,
}

/// `attributeFailure(kind, log, spec)`.
pub fn attribute_failure(kind: &str, log: &str, spec: &ParsedInstallSpec) -> Attribution {
    static ERROR_LINE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"ERR_|ERROR|(?-u:\b)error(?-u:\b)|fatal:|Could not resolve|unable to access|ssh:|(?-u:\b)E[A-Z]{4,}(?-u:\b)").unwrap()
    });
    if !matches!(kind, "network" | "timeout" | "not-found" | "no-matching-version") {
        return Attribution::Other;
    }
    let host = match spec {
        ParsedInstallSpec::Git { .. } | ParsedInstallSpec::Tarball { .. } => spec.host().map(str::to_lowercase),
        _ => None,
    };
    let Some(host) = host else { return Attribution::Registry };
    let named = log.split('\n').any(|line| ERROR_LINE.is_match(line) && line.to_lowercase().contains(&host));
    if named {
        Attribution::SpecHost
    } else {
        Attribution::Registry
    }
}

#[cfg(test)]
mod tests;
