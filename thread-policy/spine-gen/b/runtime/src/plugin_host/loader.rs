//! Mount a composed profile tree (vendor/loader config/entry.ts, group.ts,
//! isolate.ts).
//!
//! Each row keeps its id, its scope and its raw configuration. A `disabled`
//! guard evaluates against the entry context when the entry mounts; a guard
//! that fails to evaluate fails the entry instead of enabling it. A group
//! row mounts its children below the same context. Every other row resolves
//! its plugin through the [`Catalog`] and starts as a child fiber, which
//! interpolates its configuration when its injections resolve.
use super::context::{Context, Scope};
use super::expr;
use super::fiber::Plugin;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Resolve a row's module specifier to a plugin runtime.
pub trait Catalog: Send + Sync {
    fn resolve(&self, ctx: &Context, name: &str) -> Result<Arc<dyn Plugin>, String>;
}

/// Problems found while mounting; activation failures are reported by the
/// fibers themselves and by [`super::Root::diagnostics`].
#[derive(Default, Debug)]
pub struct MountReport {
    pub errors: Vec<String>,
    /// Rows whose package has no runtime in this build.
    pub unsupported: Vec<String>,
}

fn row_label(row: &serde_json::Map<String, Value>) -> String {
    let id = row.get("id").and_then(Value::as_str).unwrap_or("?");
    match row.get("name").and_then(Value::as_str) {
        Some(name) => format!("{id} ({name})"),
        None => id.to_owned(),
    }
}

fn isolate_of(
    row: &serde_json::Map<String, Value>,
    id: &str,
) -> Result<BTreeMap<String, String>, String> {
    let mut out = BTreeMap::new();
    let Some(map) = row.get("isolate").filter(|value| !value.is_null()) else {
        return Ok(out);
    };
    let map = map.as_object().ok_or("isolate must be an object")?;
    for (service, label) in map {
        match label {
            Value::Bool(true) => {
                out.insert(service.clone(), format!("{service}#{id}"));
            }
            Value::String(label) => {
                out.insert(service.clone(), format!("{service}@{label}"));
            }
            Value::Null | Value::Bool(false) => {}
            other => {
                return Err(format!(
                    "isolate.{service} must be true or a label, not {other}"
                ))
            }
        }
    }
    Ok(out)
}

fn inject_of(row: &serde_json::Map<String, Value>) -> Vec<String> {
    match row.get("inject") {
        Some(Value::Array(names)) => names
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        Some(Value::Object(map)) => map
            .iter()
            .filter(|(_, spec)| spec.get("required") != Some(&Value::Bool(false)))
            .map(|(name, _)| name.clone())
            .collect(),
        _ => Vec::new(),
    }
}

/// Whether the entry's `disabled` guard holds.
fn disabled(
    ctx: &Context,
    row: &serde_json::Map<String, Value>,
    base_url: Option<&str>,
) -> Result<bool, String> {
    let Some(guard) = row.get("disabled") else {
        return Ok(false);
    };
    if let Some(text) = expr::is_expression(guard) {
        return expr::evaluate_at(text, ctx, base_url)
            .map(|value| value.truthy())
            .map_err(|error| format!("disabled expression {text:?} failed: {error}"));
    }
    Ok(crate::profile_tree::truthy(Some(guard)))
}

/// Mount `rows` below `ctx`; `base_url` is the root configuration's URL.
pub fn mount(
    ctx: &Context,
    rows: &[Value],
    catalog: &dyn Catalog,
    base_url: Option<&str>,
    report: &mut MountReport,
) {
    crate::debug_assert_host_thread!();
    for row in rows {
        let Some(map) = row.as_object() else {
            report
                .errors
                .push(format!("entry must be an object: {row}"));
            continue;
        };
        let label = row_label(map);
        match disabled(ctx, map, base_url) {
            Ok(true) => continue,
            Ok(false) => {}
            Err(error) => {
                report.errors.push(format!("{label}: {error}"));
                continue;
            }
        }
        let id = map
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let isolate = match isolate_of(map, &id) {
            Ok(isolate) => isolate,
            Err(error) => {
                report.errors.push(format!("{label}: {error}"));
                continue;
            }
        };
        if crate::profile_tree::truthy(map.get("group")) {
            let children = children_of(map);
            if isolate.is_empty() {
                mount(ctx, &children, catalog, base_url, report);
            } else {
                let group = Arc::new(Group);
                let scope = Scope {
                    entry_id: Some(id),
                    isolate,
                    base_url: base_url.map(str::to_owned),
                    ..Scope::default()
                };
                // Children of an isolated group mount below its own fiber.
                match ctx.plugin(group, Value::Null, scope) {
                    Ok(fiber) => {
                        let child = ctx.for_fiber(fiber);
                        mount(&child, &children, catalog, base_url, report);
                    }
                    Err(error) => report.errors.push(format!("{label}: {error}")),
                }
            }
            continue;
        }
        let Some(name) = map.get("name").and_then(Value::as_str) else {
            report.errors.push(format!("{label}: entry has no name"));
            continue;
        };
        let plugin = match catalog.resolve(ctx, name) {
            Ok(plugin) => plugin,
            Err(error) => {
                report.unsupported.push(format!("{label}: {error}"));
                continue;
            }
        };
        let scope = Scope {
            entry_id: Some(id),
            isolate,
            inject: inject_of(map),
            base_url: base_url.map(str::to_owned),
            ..Scope::default()
        };
        let config = map
            .get("config")
            .cloned()
            .unwrap_or_else(|| Value::Object(Default::default()));
        if let Err(error) = ctx.plugin(plugin, config, scope) {
            report.errors.push(format!("{label}: {error}"));
        }
    }
}

fn children_of(map: &serde_json::Map<String, Value>) -> Vec<Value> {
    map.get("config")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// An isolated group: a fiber that owns its children's scope.
struct Group;

impl Plugin for Group {
    fn name(&self) -> &str {
        "@deepseek-ai/cordis-plugin-group"
    }
    fn apply(&self, _ctx: &Context, _config: Value) -> Result<(), String> {
        Ok(())
    }
}
