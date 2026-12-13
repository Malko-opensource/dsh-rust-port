//! Catalog reads over `sessionQuery` (packages/subagent/subagent/src/list-children.ts).
use super::activation::aborted;
use super::error::{Failure, SubagentError, SubagentErrorCode};
use super::interim_host::{QueryFailure, SubagentHost};
use super::names::{is_agent_name, join_agent_path};
use crate::plugin_host::registries::Signal;
use serde_json::{Map, Value};
use std::collections::HashSet;

/// A failure of `listChildren`: a subagent error, or the query's own.
#[derive(Clone, Debug)]
pub enum ListFailure {
    Subagent(Failure),
    Query(QueryFailure),
}

impl From<ListFailure> for Failure {
    fn from(error: ListFailure) -> Self {
        match error {
            ListFailure::Subagent(failure) => failure,
            ListFailure::Query(query) => Failure::Other(query.message),
        }
    }
}

/// `listChildren(ctx, parentSessionId, signal)`: the parent's catalog rows.
pub async fn list_children(
    host: &dyn SubagentHost,
    parent_id: &str,
    signal: Signal,
) -> Result<Vec<Value>, ListFailure> {
    if !host.has_session_query() {
        return Err(ListFailure::Subagent(
            SubagentError::new(
                "listing subagents requires the sessionQuery service (load @deepseek-ai/dsh-session-query)",
                SubagentErrorCode::SubagentControlQueryUnavailable,
            )
            .into(),
        ));
    }
    let parent = host.observe_session(parent_id, signal).await.map_err(ListFailure::Query)?;
    let entries = parent.projections.as_ref().and_then(|values| values.get("subagentCatalog"));
    match entries {
        None => Err(ListFailure::Subagent(
            SubagentError::new(
                "listing subagents requires the registered subagentCatalog projection",
                SubagentErrorCode::SubagentControlProjectionsUnavailable,
            )
            .into(),
        )),
        Some(Value::Array(entries)) => Ok(entries.clone()),
        // The original iterates the value as given: a non-array view throws.
        Some(other) => Err(ListFailure::Subagent(Failure::Other(format!(
            "the subagentCatalog projection value is not iterable ({})",
            if other.is_null() { "null".to_owned() } else { other.to_string() }
        )))),
    }
}

fn assert_listing_not_cancelled(signal: Option<&Signal>) -> Result<(), Failure> {
    if signal.is_some_and(aborted) {
        return Err(SubagentError::new("subagent listing was cancelled", SubagentErrorCode::Cancelled).into());
    }
    Ok(())
}

async fn read_children(host: &dyn SubagentHost, id: &str, signal: Option<&Signal>) -> Result<Vec<Value>, ListFailure> {
    assert_listing_not_cancelled(signal).map_err(ListFailure::Subagent)?;
    let never = crate::plugin_host::registries::never();
    let children = match list_children(host, id, signal.cloned().unwrap_or(never)).await {
        Ok(children) => children,
        Err(error) => {
            assert_listing_not_cancelled(signal).map_err(ListFailure::Subagent)?;
            return Err(error);
        }
    };
    assert_listing_not_cancelled(signal).map_err(ListFailure::Subagent)?;
    Ok(children)
}

struct Position {
    entry: Value,
    parent_id: String,
    depth: u64,
    parent_path: Option<String>,
}

/// `listDescendants(ctx, rootSessionId, signal)`: the whole tree, depth first.
pub async fn list_descendants(
    host: &dyn SubagentHost,
    root_id: &str,
    signal: Option<Signal>,
) -> Result<Vec<Value>, Failure> {
    if !host.has_sessions() {
        return Err(SubagentError::new(
            "listing subagents requires the session store (load @deepseek-ai/dsh-session)",
            SubagentErrorCode::SubagentControlSessionStoreUnavailable,
        )
        .into());
    }
    let signal = signal.as_ref();
    let mut stack: Vec<Position> = read_children(host, root_id, signal)
        .await?
        .into_iter()
        .map(|entry| Position { entry, parent_id: root_id.to_owned(), depth: 1, parent_path: Some(String::new()) })
        .rev()
        .collect();
    let mut visited: HashSet<String> = HashSet::from([root_id.to_owned()]);
    let mut result = Vec::new();
    while let Some(Position { entry, parent_id, depth, parent_path }) = stack.pop() {
        let id = entry["id"].as_str().unwrap_or_default().to_owned();
        if !visited.insert(id.clone()) {
            continue;
        }
        let path = join_agent_path(parent_path.as_deref(), entry.get("name").and_then(Value::as_str));
        let mut at = Map::new();
        at.insert("parentId".into(), parent_id.clone().into());
        at.insert("depth".into(), depth.into());
        if let Some(path) = &path {
            at.insert("path".into(), path.clone().into());
        }
        let children = if entry["mode"] == "external" {
            Ok(Vec::new())
        } else {
            read_children(host, &id, signal).await
        };
        let children = match children {
            Ok(children) => children,
            Err(ListFailure::Subagent(error)) => return Err(error),
            Err(ListFailure::Query(error)) => {
                let corrupt = matches!(
                    error.code.as_deref(),
                    Some("SESSION_QUERY_CORRUPT_SESSION" | "SESSION_QUERY_SOURCE_CONFLICT")
                );
                let mut row = Map::new();
                row.insert("kind".into(), "diagnostic".into());
                row.insert("id".into(), id.clone().into());
                row.extend(at);
                row.insert("reason".into(), if corrupt { "corrupt" } else { "unavailable" }.into());
                result.push(Value::Object(row));
                continue;
            }
        };
        if entry["mode"] == "unknown" {
            let mut row = Map::new();
            row.insert("kind".into(), "diagnostic".into());
            row.insert("id".into(), id.clone().into());
            row.extend(at);
            row.insert("reason".into(), "unsupported".into());
            result.push(Value::Object(row));
        } else {
            let mut row = Map::new();
            if let Value::Object(fields) = &entry {
                for (key, value) in fields {
                    if key != "createdAt" {
                        row.insert(key.clone(), value.clone());
                    }
                }
            }
            row.insert("kind".into(), "child".into());
            row.extend(at);
            row.insert("activity".into(), if host.session_open(&id)? { "running" } else { "inactive" }.into());
            row.insert("hasChildren".into(), (!children.is_empty()).into());
            result.push(Value::Object(row));
        }
        for child in children.into_iter().rev() {
            stack.push(Position { entry: child, parent_id: id.clone(), depth: depth + 1, parent_path: path.clone() });
        }
    }
    Ok(result)
}

/// `resolveAgentPath(ctx, rootSessionId, name, signal)`.
pub async fn resolve_agent_path(
    host: &dyn SubagentHost,
    root_id: &str,
    name: &str,
    signal: Signal,
) -> Result<Option<String>, Failure> {
    let segments: Vec<&str> = name.split('/').collect();
    if !segments.iter().all(|segment| is_agent_name(segment)) {
        return Ok(None);
    }
    let mut current = root_id.to_owned();
    for (index, segment) in segments.iter().enumerate() {
        let children = list_children(host, &current, signal.clone()).await?;
        let Some(child) = children.iter().find(|entry| entry.get("name").and_then(Value::as_str) == Some(segment))
        else {
            return Ok(None);
        };
        if index < segments.len() - 1 && child["mode"] != "continuable" && child["mode"] != "one-shot" {
            return Ok(None);
        }
        current = child["id"].as_str().unwrap_or_default().to_owned();
    }
    Ok(Some(current))
}
