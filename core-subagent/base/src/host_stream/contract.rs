// Generated from the pinned Host Gateway, remotes, workspace and ClientConnection sources.
pub(super) const EVENTS: &str = "$events";
pub(super) const READY: &str = "ready";
pub(super) const EMIT: &str = "emit";
pub(super) const FOLLOW: &str = "workspace/follow";
pub(super) const WORKSPACE_SERVICE: &str = "workspaceController";
pub(super) const EVENT_ARGUMENTS: &str = "forwarded Remote event stream requires an empty args object";
pub(super) const SOURCE_UNAVAILABLE: &str = "forwarded Remote event source is unavailable";
pub(super) const METHOD_UNAVAILABLE: &str = "no active Remote method exports this endpoint";
pub(super) const BAD_PAYLOAD: &str = "Remote payload must contain exactly one plain-object args field";
pub(super) const PEER_DISPOSED: &str = "the calling Peer has been disposed";
pub(super) const EMIT_EVENTS: &[&str] = &[
    "agent-preset/selected",
    "api-session/activity",
    "api-session/added",
    "api-session/error",
    "api-session/removed",
    "api-session/status",
    "commands/change",
    "deepseek-account/session-expired",
    "deepseek-account/model-sign-in-required",
    "credentials/record-updated",
    "credentials/reference-updated",
    "goal/activation-changed",
    "cordis/request-run",
    "cordis/request-run-resolved",
    "cordis/dynamic-package",
    "cordis/dynamic-retract",
    "cordis/inspect-query",
    "cordis/inspect-query-resolved",
    "llm/adapters-updated",
    "llm/models-updated",
    "permission-presets/catalog-changed",
    "plugin-manager/changed",
    "plugin-manager/install-log",
    "plugin-manager/install-state",
    "plugin-manager/update-state",
    "plugin-market/changed",
    "settings/document-updated",
    "schedule/changed",
    "web/providers-changed",
];
