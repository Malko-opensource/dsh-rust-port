//! Port of `src/host/viewer-principal.ts` and `src/host/source-sessions.ts`.

use serde_json::{Map, Value};

use crate::experimental::liveshare_protocol::identity::{identity_key_of, IdentityTriple};

/// Relay-asserted reader identity (the persisted part of a `ShareRpcActor`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShareViewerActor {
    pub provider_id: String,
    pub tenant_id: String,
    pub subject_id: String,
    pub display_name: Option<String>,
}

/// One reader of one share (`kind: 'share-viewer'`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShareViewerPrincipal {
    pub share_id: String,
    pub actor: ShareViewerActor,
}

impl ShareViewerPrincipal {
    /// The persisted principal value, in the original's key order.
    pub fn to_value(&self) -> Value {
        let mut actor = Map::new();
        actor.insert("providerId".into(), self.actor.provider_id.clone().into());
        actor.insert("tenantId".into(), self.actor.tenant_id.clone().into());
        actor.insert("subjectId".into(), self.actor.subject_id.clone().into());
        if let Some(name) = &self.actor.display_name {
            actor.insert("displayName".into(), name.clone().into());
        }
        let mut out = Map::new();
        out.insert("kind".into(), "share-viewer".into());
        out.insert("shareId".into(), self.share_id.clone().into());
        out.insert("actor".into(), Value::Object(actor));
        Value::Object(out)
    }
}

/// Build the principal one reader's calls speak for, from a parsed `ShareRpcActor` value; the
/// credential and any other actor field are left out.
pub fn share_viewer_principal(share_id: &str, actor: &Value) -> ShareViewerPrincipal {
    let field = |key: &str| {
        actor
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    ShareViewerPrincipal {
        share_id: share_id.to_owned(),
        actor: ShareViewerActor {
            provider_id: field("providerId"),
            tenant_id: field("tenantId"),
            subject_id: field("subjectId"),
            display_name: actor
                .get("displayName")
                .and_then(Value::as_str)
                .map(str::to_owned),
        },
    }
}

/// The share reader one principal value names, when its `kind` is `share-viewer`.
pub fn share_viewer_of(principal: &Value) -> Option<ShareViewerPrincipal> {
    if principal.get("kind").and_then(Value::as_str) != Some("share-viewer") {
        return None;
    }
    let share_id = principal.get("shareId")?.as_str()?;
    Some(share_viewer_principal(share_id, principal.get("actor")?))
}

/// Whether one principal is the given reader of the given share (by whole identity key).
pub fn is_share_viewer(principal: &ShareViewerPrincipal, share_id: &str, actor: &Value) -> bool {
    let other = share_viewer_principal(share_id, actor).actor;
    principal.share_id == share_id
        && identity_key_of(&triple(&principal.actor)) == identity_key_of(&triple(&other))
}

fn triple(actor: &ShareViewerActor) -> IdentityTriple {
    IdentityTriple {
        provider_id: actor.provider_id.clone(),
        tenant_id: actor.tenant_id.clone(),
        subject_id: actor.subject_id.clone(),
    }
}

/// Read the primary source Session of a share (`sessionIds[0]`).
pub fn primary_session_id_of(session_ids: &[String]) -> Result<&str, String> {
    session_ids
        .first()
        .map(String::as_str)
        .ok_or_else(|| "a share must carry at least one source Session".into())
}
