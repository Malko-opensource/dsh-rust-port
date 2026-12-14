//! Port of `src/fork-lineage.ts`: branch facts the owner host publishes per reader.

use serde_json::{Map, Value};

/// Projection key carrying [`ForkLineage`] for one session list row.
pub const FORK_LINEAGE_KEY: &str = "forkLineage";

/// Branch facts one reader was given for one branch of a shared Session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForkLineage {
    pub source_session_id: String,
    pub authored_by_viewer: bool,
    pub workspace_read_only: bool,
}

impl ForkLineage {
    /// The projection value, in the original's key order (`origin` is always `fork`).
    pub fn to_value(&self) -> Value {
        let mut out = Map::new();
        out.insert("origin".into(), "fork".into());
        out.insert(
            "sourceSessionId".into(),
            self.source_session_id.clone().into(),
        );
        out.insert("authoredByViewer".into(), self.authored_by_viewer.into());
        out.insert("workspaceReadOnly".into(), self.workspace_read_only.into());
        Value::Object(out)
    }
}

/// Branch facts a reader was given for the branch cut from one Session.
pub fn fork_lineage_value(source_session_id: &str) -> ForkLineage {
    ForkLineage {
        source_session_id: source_session_id.to_owned(),
        authored_by_viewer: true,
        workspace_read_only: true,
    }
}
