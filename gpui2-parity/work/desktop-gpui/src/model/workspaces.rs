//! The Workspace registry as the shell sees it: the `workspace/follow` frames
//! (runtime `workspaces::WorkspaceFeed`, the original's
//! `T_WorkspaceFollowFrame`) folded into one snapshot. Toolkit-free.
use serde::Deserialize;
use serde_json::Value;

/// One Workspace (`T_WorkspaceView` on the wire).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceView {
    pub workspace_id: String,
    pub path: String,
    pub title: String,
    /// Members in the registry's order (newest attached first).
    pub session_ids: Vec<String>,
    pub created_at: String,
    #[serde(default)]
    pub updated_at: String,
}

/// `pending` until the first baseline lands (the picker shows its loading
/// status meanwhile; an empty list is only final once `ready`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phase {
    #[default]
    Pending,
    Ready,
}

/// The folded registry: Workspaces in Host order plus the registry-global
/// pin and archive sets.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorkspaceSnapshot {
    pub phase: Phase,
    pub items: Vec<WorkspaceView>,
    pub pinned_session_ids: Vec<String>,
    pub archived_session_ids: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Baseline {
    items: Vec<WorkspaceView>,
    #[serde(default)]
    archived_session_ids: Vec<String>,
    #[serde(default)]
    pinned_session_ids: Vec<String>,
}

fn field<T: serde::de::DeserializeOwned>(frame: &Value, key: &str) -> Result<T, String> {
    serde_json::from_value(frame.get(key).cloned().ok_or_else(|| format!("workspace frame has no {key}"))?)
        .map_err(|error| format!("workspace frame {key}: {error}"))
}

impl WorkspaceSnapshot {
    /// Fold one `workspace/follow` frame (JSON text).
    pub fn apply(&mut self, frame: &str) -> Result<(), String> {
        let frame: Value = serde_json::from_str(frame).map_err(|error| error.to_string())?;
        match frame["type"].as_str() {
            Some("baseline" | "replace") => {
                let value: Baseline = field(&frame, "value")?;
                self.items = value.items;
                self.archived_session_ids = value.archived_session_ids;
                self.pinned_session_ids = value.pinned_session_ids;
                self.phase = Phase::Ready;
            }
            Some("upsert") => {
                let workspace: WorkspaceView = field(&frame, "workspace")?;
                match self.items.iter_mut().find(|item| item.workspace_id == workspace.workspace_id) {
                    Some(item) => *item = workspace,
                    // A new record precedes its `order` frame: append until then.
                    None => self.items.push(workspace),
                }
            }
            Some("remove") => {
                let id: String = field(&frame, "workspaceId")?;
                self.items.retain(|item| item.workspace_id != id);
            }
            Some("order") => {
                let ids: Vec<String> = field(&frame, "workspaceIds")?;
                let mut rest = std::mem::take(&mut self.items);
                for id in &ids {
                    if let Some(at) = rest.iter().position(|item| &item.workspace_id == id) {
                        self.items.push(rest.remove(at));
                    }
                }
                // Records the order does not name yet keep their place at the end.
                self.items.extend(rest);
            }
            Some("archived") => self.archived_session_ids = field(&frame, "archivedSessionIds")?,
            Some("pinned") => self.pinned_session_ids = field(&frame, "pinnedSessionIds")?,
            other => return Err(format!("unknown workspace frame {other:?}")),
        }
        Ok(())
    }

    pub fn get(&self, id: &str) -> Option<&WorkspaceView> {
        self.items.iter().find(|item| item.workspace_id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(id: &str, sessions: &[&str]) -> String {
        serde_json::json!({
            "workspaceId": id, "path": format!("/projects/{id}"), "title": id,
            "sessionIds": sessions, "createdAt": "2026-01-01T00:00:00.000Z", "updatedAt": "2026-01-01T00:00:00.000Z",
        })
        .to_string()
    }

    #[test]
    fn frames_fold_in_host_order() {
        let mut snapshot = WorkspaceSnapshot::default();
        assert_eq!(snapshot.phase, Phase::Pending);
        snapshot
            .apply(&format!(
                r#"{{"type":"baseline","value":{{"items":[{}],"archivedSessionIds":["s9"],"pinnedSessionIds":[]}}}}"#,
                view("a", &["s1"])
            ))
            .unwrap();
        assert_eq!(snapshot.phase, Phase::Ready);
        assert_eq!(snapshot.archived_session_ids, ["s9"]);
        // A created Workspace: its record, then the order naming it first.
        snapshot.apply(&format!(r#"{{"type":"upsert","workspace":{}}}"#, view("b", &[]))).unwrap();
        snapshot.apply(r#"{"type":"order","workspaceIds":["b","a"]}"#).unwrap();
        let ids: Vec<_> = snapshot.items.iter().map(|item| item.workspace_id.as_str()).collect();
        assert_eq!(ids, ["b", "a"]);
        // A Session attached to `a` (an upsert of a known record replaces it in place).
        snapshot.apply(&format!(r#"{{"type":"upsert","workspace":{}}}"#, view("a", &["s2", "s1"]))).unwrap();
        assert_eq!(snapshot.get("a").unwrap().session_ids, ["s2", "s1"]);
        snapshot.apply(r#"{"type":"pinned","pinnedSessionIds":["s1"]}"#).unwrap();
        assert_eq!(snapshot.pinned_session_ids, ["s1"]);
        snapshot.apply(r#"{"type":"remove","workspaceId":"b"}"#).unwrap();
        assert_eq!(snapshot.items.len(), 1);
        assert!(snapshot.apply(r#"{"type":"mystery"}"#).is_err());
    }
}
