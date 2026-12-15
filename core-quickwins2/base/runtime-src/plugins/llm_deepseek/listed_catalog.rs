//! packages/llm/llm-deepseek/src/listed-catalog.ts: a listed catalog, version gating, this
//! build's model knowledge, and deployment overrides.
use super::config::{resolve_models, CatalogModel};
use super::listing::{Capabilities, ListedBadge, ListedFacts, ListingEntry, Requirement, VERSION};
use super::LlmError;
use serde_json::Value;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

/// `CatalogRefusal`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    UpgradeRequired(String),
    Unsupported,
}

/// `ListedCatalog`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListedCatalog {
    pub offered: Vec<CatalogModel>,
    pub resolution: Vec<CatalogModel>,
    pub refusals: HashMap<String, Refusal>,
    pub badges: HashMap<String, Value>,
    pub problems: Vec<String>,
    pub override_errors: Vec<String>,
}

/// `layered(model, layer)`: replace the fields the layer declares; a text-only result drops
/// the image limits it inherited.
pub fn layered(model: &CatalogModel, layer: &CatalogModel) -> CatalogModel {
    fn pick<T: Clone>(layer: &Option<T>, model: &Option<T>) -> Option<T> {
        layer.clone().or_else(|| model.clone())
    }
    let mut merged = CatalogModel {
        id: model.id.clone(),
        name: pick(&layer.name, &model.name),
        description: pick(&layer.description, &model.description),
        context_window: pick(&layer.context_window, &model.context_window),
        max_tokens: pick(&layer.max_tokens, &model.max_tokens),
        system_prompt_update: pick(&layer.system_prompt_update, &model.system_prompt_update),
        tool_update: pick(&layer.tool_update, &model.tool_update),
        input_modalities: pick(&layer.input_modalities, &model.input_modalities),
        image_pixel_budget: pick(&layer.image_pixel_budget, &model.image_pixel_budget),
        image_target_bytes: pick(&layer.image_target_bytes, &model.image_target_bytes),
    };
    if !merged.input_modalities.as_ref().is_some_and(|modalities| modalities.iter().any(|m| m == "image")) {
        if layer.image_pixel_budget.is_none() {
            merged.image_pixel_budget = None;
        }
        if layer.image_target_bytes.is_none() {
            merged.image_target_bytes = None;
        }
    }
    merged
}

/// `listed(base, entry, facts, routeMaxTokens)`.
fn listed(base: &CatalogModel, entry: &ListingEntry, facts: &ListedFacts, route_max_tokens: f64) -> CatalogModel {
    let inherited = CatalogModel {
        system_prompt_update: base
            .system_prompt_update
            .clone()
            .filter(|_| facts.system_prompt_update.as_deref() != Some("leading-only")),
        tool_update: base.tool_update.clone().filter(|_| facts.tool_update.as_deref() != Some("leading-only")),
        ..base.clone()
    };
    let layer = CatalogModel {
        id: base.id.clone(),
        name: entry.name.clone(),
        context_window: facts.context_window,
        max_tokens: facts.max_output_tokens.map(|limit| route_max_tokens.min(limit)),
        system_prompt_update: (facts.system_prompt_update.as_deref() == Some("in-history")).then(|| "in-history".into()),
        tool_update: facts.tool_update.clone().filter(|mode| mode != "leading-only"),
        input_modalities: Some(facts.input_modalities.clone()),
        ..CatalogModel::default()
    };
    layered(&inherited, &layer)
}

/// A `semver.valid` version: `(major, minor, patch, prerelease identifiers)`.
fn semver(text: &str) -> Option<([u64; 3], Vec<String>)> {
    crate::npm_semver::Version::parse(text)?;
    let trimmed = text.trim().trim_start_matches(['=', 'v']);
    let core_end = trimmed.find(['-', '+']).unwrap_or(trimmed.len());
    let mut core = trimmed[..core_end].split('.').map(|part| part.parse::<u64>().ok());
    let numbers = [core.next()??, core.next()??, core.next()??];
    let rest = &trimmed[core_end..];
    let pre = rest
        .strip_prefix('-')
        .map(|pre| pre.split('+').next().unwrap_or_default().split('.').map(str::to_owned).collect())
        .unwrap_or_default();
    Some((numbers, pre))
}

/// `semver.compare`: the core, then the prerelease (a release is greater).
fn compare(left: &([u64; 3], Vec<String>), right: &([u64; 3], Vec<String>)) -> Ordering {
    left.0.cmp(&right.0).then_with(|| match (left.1.is_empty(), right.1.is_empty()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => {
            for (a, b) in left.1.iter().zip(&right.1) {
                let ordering = match (a.parse::<u64>(), b.parse::<u64>()) {
                    (Ok(a), Ok(b)) => a.cmp(&b),
                    (Ok(_), Err(_)) => Ordering::Less,
                    (Err(_), Ok(_)) => Ordering::Greater,
                    (Err(_), Err(_)) => a.cmp(b),
                };
                if ordering != Ordering::Equal {
                    return ordering;
                }
            }
            left.1.len().cmp(&right.1.len())
        }
    })
}

fn gate_of(entry: &ListingEntry, known: bool, client_version: &str, problems: &mut Vec<String>) -> Option<Refusal> {
    match &entry.requirement {
        Requirement::None => return (!known).then_some(Refusal::Unsupported),
        Requirement::MinVersion(version) => {
            if let (Some(required), Some(client)) = (semver(version), semver(client_version)) {
                return (compare(&client, &required) == Ordering::Less).then(|| Refusal::UpgradeRequired(version.clone()));
            }
        }
        Requirement::Invalid => {}
    }
    problems.push(format!("model \"{}\" declares an unreadable client requirement", entry.id));
    Some(Refusal::Unsupported)
}

/// `ListedCatalogInput`.
pub struct CatalogInput<'a> {
    pub listing: Option<&'a [ListingEntry]>,
    pub supported: &'a [CatalogModel],
    /// Overrides by model id, in declaration order.
    pub overrides: &'a [(String, CatalogModel)],
    pub route_max_tokens: f64,
    pub client_version: &'a str,
}

fn with_override(model: CatalogModel, overrides: &[(String, CatalogModel)], errors: &mut Vec<String>) -> CatalogModel {
    let Some((_, layer)) = overrides.iter().find(|(id, _)| *id == model.id) else {
        return model;
    };
    let candidate = layered(&model, layer);
    match resolve_models(Some(std::slice::from_ref(&candidate))) {
        Ok(_) => candidate,
        Err(error) => {
            errors.push(format!("modelOverrides.{} does not apply (Error: {error})", model.id));
            model
        }
    }
}

/// `resolveListedCatalog(input)`.
pub fn resolve_listed_catalog(input: &CatalogInput<'_>) -> Result<ListedCatalog, String> {
    let supported: HashMap<&str, &CatalogModel> = input.supported.iter().map(|model| (model.id.as_str(), model)).collect();
    let mut catalog = ListedCatalog::default();
    let mut errors = Vec::new();
    let Some(listing) = input.listing else {
        let models: Vec<_> =
            input.supported.iter().map(|model| with_override(model.clone(), input.overrides, &mut errors)).collect();
        let resolution = resolve_models(Some(&models))?;
        catalog.offered = resolution.clone();
        catalog.resolution = resolution;
        catalog.override_errors = errors;
        return Ok(catalog);
    };
    let mut offered = Vec::new();
    for entry in listing {
        if let Some(refusal) = gate_of(entry, supported.contains_key(entry.id.as_str()), input.client_version, &mut catalog.problems) {
            catalog.refusals.insert(entry.id.clone(), refusal);
            continue;
        }
        let facts = match &entry.capabilities {
            Capabilities::Unusable(reason) => {
                catalog.problems.push(format!("model \"{}\" {reason}", entry.id));
                catalog.refusals.insert(entry.id.clone(), Refusal::Unsupported);
                continue;
            }
            Capabilities::Usable(facts) => facts,
        };
        let base = supported
            .get(entry.id.as_str())
            .map_or_else(|| CatalogModel { id: entry.id.clone(), ..CatalogModel::default() }, |model| (*model).clone());
        offered.push(with_override(listed(&base, entry, facts, input.route_max_tokens), input.overrides, &mut errors));
        match &entry.badge {
            None => {}
            Some(ListedBadge::Badge(badge)) => {
                catalog.badges.insert(entry.id.clone(), badge.clone());
            }
            Some(ListedBadge::Invalid(reason)) => catalog.problems.push(format!("model \"{}\" shows no badge: {reason}", entry.id)),
        }
    }
    let offered_ids: HashSet<String> = offered.iter().map(|model| model.id.clone()).collect();
    let listed_ids: HashSet<&str> = listing.iter().map(|entry| entry.id.as_str()).collect();
    for (id, _) in input.overrides {
        if !listed_ids.contains(id.as_str()) && !supported.contains_key(id.as_str()) {
            errors.push(format!(
                "modelOverrides names \"{id}\", which neither the model listing nor the built-in catalog describes"
            ));
        }
    }
    let count = offered.len();
    for model in input.supported.iter().filter(|model| !offered_ids.contains(&model.id)) {
        offered.push(with_override(model.clone(), input.overrides, &mut errors));
    }
    let resolution = resolve_models(Some(&offered))?;
    catalog.offered = resolution[..count].to_vec();
    catalog.resolution = resolution;
    catalog.override_errors = errors;
    Ok(catalog)
}

/// `refuseListedModel(model, refusal)`: refuse a listed model before any network I/O.
pub fn refuse_listed_model(model: &str, refusal: Option<&Refusal>) -> Result<(), LlmError> {
    match refusal {
        None => Ok(()),
        Some(Refusal::UpgradeRequired(version)) => Err(LlmError::new(
            format!("DeepSeek model \"{model}\" requires DeepSeek Harness {version} or later; current version is {VERSION}"),
            "CLIENT_UPGRADE_REQUIRED",
        )),
        Some(Refusal::Unsupported) => Err(LlmError::new(
            format!("DeepSeek model \"{model}\" is not supported by DeepSeek Harness; current version is {VERSION}"),
            "MODEL_UNSUPPORTED",
        )),
    }
}
