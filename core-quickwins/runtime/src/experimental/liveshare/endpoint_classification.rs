//! Port of `src/endpoint-classification.ts`: why each Remote endpoint may be called on a share
//! viewer's behalf. The table is generated from the original source, in its order.

/// Why one Remote endpoint may be called on a share viewer's behalf.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ViewerEndpointClass {
    ReaderGlobalRead,
    ReaderSessionRead,
    ReaderWorkspaceRead,
    ReaderSessionInput,
    ReaderFork,
    ReaderChildRename,
    AlwaysAllowed,
    PluginOffered,
    OwnerOnly,
}

impl ViewerEndpointClass {
    /// Wire name of the class.
    pub const fn name(self) -> &'static str {
        match self {
            Self::ReaderGlobalRead => "reader-global-read",
            Self::ReaderSessionRead => "reader-session-read",
            Self::ReaderWorkspaceRead => "reader-workspace-read",
            Self::ReaderSessionInput => "reader-session-input",
            Self::ReaderFork => "reader-fork",
            Self::ReaderChildRename => "reader-child-rename",
            Self::AlwaysAllowed => "always-allowed",
            Self::PluginOffered => "plugin-offered",
            Self::OwnerOnly => "owner-only",
        }
    }

    /// Whether the share-viewer policy decides this class (`reader-*`).
    pub fn is_reader(self) -> bool {
        self.name().starts_with("reader-")
    }
}

use ViewerEndpointClass::*;

/// Every Remote endpoint this Client build can name, with the access condition that reaches it.
pub const VIEWER_ENDPOINT_CLASSES: [(&str, ViewerEndpointClass); 211] = [
    ("llm/listConfigurableProviders", ReaderGlobalRead),
    ("llm/listProviders", ReaderGlobalRead),
    ("session/canOpenWorkspacePath", ReaderGlobalRead),
    ("session/modelCatalog", ReaderGlobalRead),
    ("pluginEvents/follow", ReaderGlobalRead),
    ("productAnalytics/enabled", ReaderGlobalRead),
    ("productAnalytics/report", ReaderGlobalRead),
    ("productAnalytics/watchPolicy", ReaderGlobalRead),
    ("speech/cancelPreparation", ReaderGlobalRead),
    ("speech/catalog", ReaderGlobalRead),
    ("speech/follow", ReaderGlobalRead),
    ("speech/prepare", ReaderGlobalRead),
    ("speech/transcribe", ReaderGlobalRead),
    ("commands/list", ReaderSessionRead),
    ("fileReferences/list", ReaderSessionRead),
    ("fileUploads/upload", ReaderSessionRead),
    ("session/control", ReaderSessionRead),
    ("session/list", ReaderSessionRead),
    ("goals/get", ReaderSessionRead),
    ("goals/edit", ReaderSessionRead),
    ("goals/clear", ReaderSessionRead),
    ("goals/complete", ReaderSessionRead),
    ("goals/create", ReaderSessionRead),
    ("goals/pause", ReaderSessionRead),
    ("goals/resume", ReaderSessionRead),
    ("job/list", ReaderSessionRead),
    ("job/follow", ReaderSessionRead),
    ("sessionReferenceResolver/candidates", ReaderSessionRead),
    ("userQuestions/answer", ReaderSessionRead),
    ("userQuestions/attachWait", ReaderSessionRead),
    ("session/attachment", ReaderSessionRead),
    ("session/follow", ReaderSessionRead),
    ("session/page", ReaderSessionRead),
    ("session/projections", ReaderSessionRead),
    ("skills/list", ReaderSessionRead),
    ("session/events", ReaderSessionRead),
    ("session/observeEvent", ReaderSessionRead),
    ("session/observeProjections", ReaderSessionRead),
    ("session/observeState", ReaderSessionRead),
    ("session/state", ReaderSessionRead),
    ("session/wait", ReaderSessionRead),
    ("toolResults/watch", ReaderSessionRead),
    ("workspace/follow", ReaderWorkspaceRead),
    ("session/prompt", ReaderSessionInput),
    ("session/cancel", ReaderSessionInput),
    ("session/fork", ReaderFork),
    ("session/rename", ReaderChildRename),
    ("remoteAccess/follow", AlwaysAllowed),
    ("account/cancelSignIn", OwnerOnly),
    ("account/getBalance", OwnerOnly),
    ("account/getProfile", OwnerOnly),
    ("account/getState", OwnerOnly),
    ("account/getNotificationContent", OwnerOnly),
    ("account/getNotifications", OwnerOnly),
    ("account/reportNotificationEvent", OwnerOnly),
    ("account/hasRunningAccountTasks", OwnerOnly),
    ("account/signOut", OwnerOnly),
    ("account/startSignIn", OwnerOnly),
    ("account/watch", OwnerOnly),
    ("account/watchExpiry", OwnerOnly),
    ("commands/execute", OwnerOnly),
    ("job/kill", OwnerOnly),
    ("session/create", OwnerOnly),
    ("session/initializeDefaultModel", OwnerOnly),
    ("session/openWorkspacePath", OwnerOnly),
    ("session/search", OwnerOnly),
    ("session/selectModel", OwnerOnly),
    ("session/updateQueue", OwnerOnly),
    ("session/workspacePathApplications", OwnerOnly),
    ("sessionStatus/follow", OwnerOnly),
    ("sessionStatus/mark", OwnerOnly),
    ("credentials/describe", OwnerOnly),
    ("credentials/set", OwnerOnly),
    ("credentials/unset", OwnerOnly),
    ("settings/describe", OwnerOnly),
    ("settings/mutate", OwnerOnly),
    ("settings/openSettingsDocument", OwnerOnly),
    ("settings/replace", OwnerOnly),
    ("settings/update", OwnerOnly),
    ("terminal/attach", OwnerOnly),
    ("terminal/close", OwnerOnly),
    ("terminal/create", OwnerOnly),
    ("terminal/environment", OwnerOnly),
    ("terminal/list", OwnerOnly),
    ("terminal/rename", OwnerOnly),
    ("terminal/retain", OwnerOnly),
    ("terminal/shells", OwnerOnly),
    ("terminal/watch", OwnerOnly),
    ("directoryPicker/createDirectory", OwnerOnly),
    ("directoryPicker/list", OwnerOnly),
    ("directoryPicker/pick", OwnerOnly),
    ("workspace/archiveSession", OwnerOnly),
    ("workspace/create", OwnerOnly),
    ("workspace/delete", OwnerOnly),
    ("workspace/initializeDefault", OwnerOnly),
    ("workspace/insertBefore", OwnerOnly),
    ("workspace/insertSessionBefore", OwnerOnly),
    ("workspace/pinSession", OwnerOnly),
    ("workspace/rename", OwnerOnly),
    ("workspace/unarchiveSession", OwnerOnly),
    ("workspace/unpinSession", OwnerOnly),
    ("workspaceFiles/changes", OwnerOnly),
    ("workspaceFiles/list", OwnerOnly),
    ("workspaceFiles/read", OwnerOnly),
    ("workspaceFiles/readBytes", OwnerOnly),
    ("workspaceFiles/search", OwnerOnly),
    ("workspaceFiles/stat", OwnerOnly),
    ("pluginManager/cancelInstall", OwnerOnly),
    ("pluginManager/inspect", OwnerOnly),
    ("pluginManager/installBundle", OwnerOnly),
    ("pluginManager/listBundles", OwnerOnly),
    ("pluginManager/listPlugins", OwnerOnly),
    ("pluginManager/listVersionExemptions", OwnerOnly),
    ("pluginManager/listVersions", OwnerOnly),
    ("pluginManager/readBundleDetail", OwnerOnly),
    ("pluginManager/registries", OwnerOnly),
    ("pluginManager/removeBundle", OwnerOnly),
    ("pluginManager/setBundleEnabled", OwnerOnly),
    ("pluginManager/setPluginEnabled", OwnerOnly),
    ("pluginManager/setVersionExemption", OwnerOnly),
    ("pluginManager/updateBundle", OwnerOnly),
    ("pluginManager/waitForInstall", OwnerOnly),
    ("pluginMarket/listIndexes", OwnerOnly),
    ("pluginMarket/readEntryDetail", OwnerOnly),
    ("pluginMarket/search", OwnerOnly),
    ("pluginMarket/setIndexes", OwnerOnly),
    ("pluginRegistryProbe/fastest", OwnerOnly),
    ("actionCards/act", OwnerOnly),
    ("pluginRecommendations/describe", OwnerOnly),
    ("connectorAccounts/cancel", OwnerOnly),
    ("connectorAccounts/start", OwnerOnly),
    ("connectorAccounts/watch", OwnerOnly),
    ("connectors/removeServer", OwnerOnly),
    ("connectors/saveServer", OwnerOnly),
    ("connectors/setServerEnabled", OwnerOnly),
    ("connectors/watchServers", OwnerOnly),
    ("officeKit/generation", OwnerOnly),
    ("officeKit/render", OwnerOnly),
    ("speech/configure", OwnerOnly),
    ("readAloud/configure", OwnerOnly),
    ("readAloud/follow", OwnerOnly),
    ("readAloud/plan", OwnerOnly),
    ("readAloud/sample", OwnerOnly),
    ("readAloud/synthesize", OwnerOnly),
    ("claudeCodeMods/pressBand", OwnerOnly),
    ("claudeCodeMods/watchBand", OwnerOnly),
    ("cotTranslation/limits", OwnerOnly),
    ("cotTranslation/translate", OwnerOnly),
    ("cuaAccess/applicationIcons", OwnerOnly),
    ("cuaAccess/applications", OwnerOnly),
    ("cuaAccess/enablePersistentPtc", OwnerOnly),
    ("cuaAccess/openSettings", OwnerOnly),
    ("cuaAccess/ptcConfiguration", OwnerOnly),
    ("cuaAccess/requestPermission", OwnerOnly),
    ("cuaAccess/retryApproval", OwnerOnly),
    ("cuaAccess/revoke", OwnerOnly),
    ("cuaAccess/systemStatus", OwnerOnly),
    ("dynamicCordisRunner/getClientCode", OwnerOnly),
    ("dynamicCordisRunner/inventory", OwnerOnly),
    ("dynamicCordisRunner/invoke", OwnerOnly),
    ("dynamicCordisRunner/reportClientGuardFailure", OwnerOnly),
    ("dynamicCordisRunner/reportRenderFailure", OwnerOnly),
    ("dynamicCordisRunner/resolveInspectQuery", OwnerOnly),
    ("dynamicCordisRunner/resolveRequestRun", OwnerOnly),
    ("dynamicCordisRunner/runHostHalf", OwnerOnly),
    ("dynamicCordisRunner/settleUserRun", OwnerOnly),
    ("dynamicCordisRunner/stopFromPanel", OwnerOnly),
    ("dynamicCordisRunner/syncInspectManifest", OwnerOnly),
    ("dynamicCordisRunner/undefineFromPanel", OwnerOnly),
    ("sessionFeedback/record", OwnerOnly),
    ("messageFeedback/delete", OwnerOnly),
    ("messageFeedback/list", OwnerOnly),
    ("messageFeedback/put", OwnerOnly),
    ("pluginInventory/list", OwnerOnly),
    ("mcpManager/probe", OwnerOnly),
    ("mcpManager/restart", OwnerOnly),
    ("mcpManager/watch", OwnerOnly),
    ("permissionPresets/catalog", OwnerOnly),
    ("permissionPresets/set", OwnerOnly),
    ("llm/discoverModels", OwnerOnly),
    ("web/listProviders", OwnerOnly),
    ("agentPresets/list", OwnerOnly),
    ("agentPresets/read", OwnerOnly),
    ("agentPresets/select", OwnerOnly),
    ("agentTeams/setEnabled", OwnerOnly),
    ("schedule/catalog", OwnerOnly),
    ("schedule/create", OwnerOnly),
    ("schedule/deliveryLimits", OwnerOnly),
    ("schedule/deleteInactive", OwnerOnly),
    ("schedule/edit", OwnerOnly),
    ("schedule/history", OwnerOnly),
    ("schedule/list", OwnerOnly),
    ("schedule/run", OwnerOnly),
    ("schedule/view", OwnerOnly),
    ("subagents/interruptByUser", OwnerOnly),
    ("subagents/prompt", OwnerOnly),
    ("subagents/selectModelByUser", OwnerOnly),
    ("liveshareShares/audit", OwnerOnly),
    ("liveshareShares/capabilities", OwnerOnly),
    ("liveshareShares/create", OwnerOnly),
    ("liveshareShares/addSessions", OwnerOnly),
    ("liveshareShares/identity", OwnerOnly),
    ("liveshareShares/list", OwnerOnly),
    ("liveshareShares/reconnect", OwnerOnly),
    ("liveshareShares/relay", OwnerOnly),
    ("liveshareShares/setCapabilities", OwnerOnly),
    ("liveshareShares/setRelay", OwnerOnly),
    ("liveshareShares/stop", OwnerOnly),
    ("liveshareShares/testPublish", OwnerOnly),
    ("liveshareShares/testRelay", OwnerOnly),
    ("liveshareShares/updatePermissions", OwnerOnly),
];

/// Session notifications the share policy forwards to a served reader.
pub const VIEWER_FORWARDED_EVENTS: [&str; 5] = [
    "event:api-session/activity",
    "event:api-session/added",
    "event:api-session/error",
    "event:api-session/removed",
    "event:api-session/status",
];

/// Class of one endpoint, when the table names it.
pub fn viewer_endpoint_class(endpoint: &str) -> Option<ViewerEndpointClass> {
    VIEWER_ENDPOINT_CLASSES
        .iter()
        .find(|(key, _)| *key == endpoint)
        .map(|(_, class)| *class)
}

/// Endpoints the share-viewer policy decides, in table order.
pub fn reader_policy_endpoints<'a>(classes: &[(&'a str, ViewerEndpointClass)]) -> Vec<&'a str> {
    classes
        .iter()
        .filter(|(_, class)| class.is_reader())
        .map(|(key, _)| *key)
        .collect()
}

/// Assert two action sets name exactly the same keys; the error is the original's `TypeError` text.
pub fn assert_same_viewer_actions<'a>(
    actual: impl IntoIterator<Item = &'a str>,
    expected: impl IntoIterator<Item = &'a str>,
    label: &str,
) -> Result<(), String> {
    let actual: std::collections::BTreeSet<&str> = actual.into_iter().collect();
    let expected: std::collections::BTreeSet<&str> = expected.into_iter().collect();
    // JS `sort()` compares UTF-16 code units; BTreeSet orders UTF-8 bytes, which agrees except
    // between astral characters and U+E000..U+FFFF, which endpoint names do not carry.
    let missing: Vec<&str> = expected.difference(&actual).copied().collect();
    let unexpected: Vec<&str> = actual.difference(&expected).copied().collect();
    if missing.is_empty() && unexpected.is_empty() {
        return Ok(());
    }
    Err(format!(
        "liveshare: {label} must name exactly the same actions; missing {}; unexpected {}",
        serde_json::to_string(&missing).unwrap_or_default(),
        serde_json::to_string(&unexpected).unwrap_or_default(),
    ))
}
