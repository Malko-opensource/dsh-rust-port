#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PromptSectionOrderName {
    #[serde(rename = "HARNESS_IDENTITY")] V_HARNESS_IDENTITY,
    #[serde(rename = "DEPLOYMENT_PERSONA_PREFIX")] V_DEPLOYMENT_PERSONA_PREFIX,
    #[serde(rename = "PLAN_POLICY")] V_PLAN_POLICY,
    #[serde(rename = "TEAM_POLICY")] V_TEAM_POLICY,
    #[serde(rename = "PTC_ONLY")] V_PTC_ONLY,
    #[serde(rename = "FILE_REFERENCE")] V_FILE_REFERENCE,
    #[serde(rename = "TOOL_BASH")] V_TOOL_BASH,
    #[serde(rename = "TOOL_PWSH")] V_TOOL_PWSH,
    #[serde(rename = "TOOL_READ")] V_TOOL_READ,
    #[serde(rename = "TOOL_WRITE")] V_TOOL_WRITE,
    #[serde(rename = "TOOL_EDIT")] V_TOOL_EDIT,
    #[serde(rename = "TOOL_APPLY_PATCH")] V_TOOL_APPLY_PATCH,
    #[serde(rename = "TOOL_GLOB")] V_TOOL_GLOB,
    #[serde(rename = "TOOL_GREP")] V_TOOL_GREP,
    #[serde(rename = "TOOL_JOBS")] V_TOOL_JOBS,
    #[serde(rename = "TOOL_PTY")] V_TOOL_PTY,
    #[serde(rename = "TOOL_PTY_PANEL")] V_TOOL_PTY_PANEL,
    #[serde(rename = "TOOL_WEB_SEARCH")] V_TOOL_WEB_SEARCH,
    #[serde(rename = "TOOL_WEB_FETCH")] V_TOOL_WEB_FETCH,
    #[serde(rename = "TOOL_LSP")] V_TOOL_LSP,
    #[serde(rename = "TOOL_SESSION_QUERY")] V_TOOL_SESSION_QUERY,
    #[serde(rename = "TOOL_GOAL")] V_TOOL_GOAL,
    #[serde(rename = "TOOL_SCHEDULE")] V_TOOL_SCHEDULE,
    #[serde(rename = "TOOL_WORKFLOW")] V_TOOL_WORKFLOW,
    #[serde(rename = "TOOL_RALPH")] V_TOOL_RALPH,
    #[serde(rename = "TOOL_SUBAGENT")] V_TOOL_SUBAGENT,
    #[serde(rename = "TOOL_REPORT")] V_TOOL_REPORT,
    #[serde(rename = "TOOL_COMPUTER_USE")] V_TOOL_COMPUTER_USE,
    #[serde(rename = "MCP_SERVERS")] V_MCP_SERVERS,
    #[serde(rename = "TOOLS_SDK")] V_TOOLS_SDK,
    #[serde(rename = "DELIVERABLE_FILE_REFERENCES")] V_DELIVERABLE_FILE_REFERENCES,
    #[serde(rename = "STRUCTURED_OUTPUT")] V_STRUCTURED_OUTPUT,
    #[serde(rename = "HARNESS_SOURCE")] V_HARNESS_SOURCE,
    #[serde(rename = "WEB_SURFACE")] V_WEB_SURFACE,
    #[serde(rename = "DEPLOYMENT_PERSONA_SUFFIX")] V_DEPLOYMENT_PERSONA_SUFFIX,
}
impl T_PromptSectionOrderName {
    pub const ALL: &'static [Self] = &[Self::V_HARNESS_IDENTITY, Self::V_DEPLOYMENT_PERSONA_PREFIX, Self::V_PLAN_POLICY, Self::V_TEAM_POLICY, Self::V_PTC_ONLY, Self::V_FILE_REFERENCE, Self::V_TOOL_BASH, Self::V_TOOL_PWSH, Self::V_TOOL_READ, Self::V_TOOL_WRITE, Self::V_TOOL_EDIT, Self::V_TOOL_APPLY_PATCH, Self::V_TOOL_GLOB, Self::V_TOOL_GREP, Self::V_TOOL_JOBS, Self::V_TOOL_PTY, Self::V_TOOL_PTY_PANEL, Self::V_TOOL_WEB_SEARCH, Self::V_TOOL_WEB_FETCH, Self::V_TOOL_LSP, Self::V_TOOL_SESSION_QUERY, Self::V_TOOL_GOAL, Self::V_TOOL_SCHEDULE, Self::V_TOOL_WORKFLOW, Self::V_TOOL_RALPH, Self::V_TOOL_SUBAGENT, Self::V_TOOL_REPORT, Self::V_TOOL_COMPUTER_USE, Self::V_MCP_SERVERS, Self::V_TOOLS_SDK, Self::V_DELIVERABLE_FILE_REFERENCES, Self::V_STRUCTURED_OUTPUT, Self::V_HARNESS_SOURCE, Self::V_WEB_SURFACE, Self::V_DEPLOYMENT_PERSONA_SUFFIX];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_HARNESS_IDENTITY => "HARNESS_IDENTITY",
            Self::V_DEPLOYMENT_PERSONA_PREFIX => "DEPLOYMENT_PERSONA_PREFIX",
            Self::V_PLAN_POLICY => "PLAN_POLICY",
            Self::V_TEAM_POLICY => "TEAM_POLICY",
            Self::V_PTC_ONLY => "PTC_ONLY",
            Self::V_FILE_REFERENCE => "FILE_REFERENCE",
            Self::V_TOOL_BASH => "TOOL_BASH",
            Self::V_TOOL_PWSH => "TOOL_PWSH",
            Self::V_TOOL_READ => "TOOL_READ",
            Self::V_TOOL_WRITE => "TOOL_WRITE",
            Self::V_TOOL_EDIT => "TOOL_EDIT",
            Self::V_TOOL_APPLY_PATCH => "TOOL_APPLY_PATCH",
            Self::V_TOOL_GLOB => "TOOL_GLOB",
            Self::V_TOOL_GREP => "TOOL_GREP",
            Self::V_TOOL_JOBS => "TOOL_JOBS",
            Self::V_TOOL_PTY => "TOOL_PTY",
            Self::V_TOOL_PTY_PANEL => "TOOL_PTY_PANEL",
            Self::V_TOOL_WEB_SEARCH => "TOOL_WEB_SEARCH",
            Self::V_TOOL_WEB_FETCH => "TOOL_WEB_FETCH",
            Self::V_TOOL_LSP => "TOOL_LSP",
            Self::V_TOOL_SESSION_QUERY => "TOOL_SESSION_QUERY",
            Self::V_TOOL_GOAL => "TOOL_GOAL",
            Self::V_TOOL_SCHEDULE => "TOOL_SCHEDULE",
            Self::V_TOOL_WORKFLOW => "TOOL_WORKFLOW",
            Self::V_TOOL_RALPH => "TOOL_RALPH",
            Self::V_TOOL_SUBAGENT => "TOOL_SUBAGENT",
            Self::V_TOOL_REPORT => "TOOL_REPORT",
            Self::V_TOOL_COMPUTER_USE => "TOOL_COMPUTER_USE",
            Self::V_MCP_SERVERS => "MCP_SERVERS",
            Self::V_TOOLS_SDK => "TOOLS_SDK",
            Self::V_DELIVERABLE_FILE_REFERENCES => "DELIVERABLE_FILE_REFERENCES",
            Self::V_STRUCTURED_OUTPUT => "STRUCTURED_OUTPUT",
            Self::V_HARNESS_SOURCE => "HARNESS_SOURCE",
            Self::V_WEB_SURFACE => "WEB_SURFACE",
            Self::V_DEPLOYMENT_PERSONA_SUFFIX => "DEPLOYMENT_PERSONA_SUFFIX",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PromptContextOrderName {
    #[serde(rename = "WORKING_DIRECTORY")] V_WORKING_DIRECTORY,
    #[serde(rename = "SANDBOX_POLICY")] V_SANDBOX_POLICY,
    #[serde(rename = "APPROVAL_POLICY")] V_APPROVAL_POLICY,
    #[serde(rename = "SUBAGENT_DELEGATION")] V_SUBAGENT_DELEGATION,
    #[serde(rename = "HARNESS_SOURCE")] V_HARNESS_SOURCE,
    #[serde(rename = "WEB_SURFACE")] V_WEB_SURFACE,
    #[serde(rename = "PLUGIN_CLIS")] V_PLUGIN_CLIS,
}
impl T_PromptContextOrderName {
    pub const ALL: &'static [Self] = &[Self::V_WORKING_DIRECTORY, Self::V_SANDBOX_POLICY, Self::V_APPROVAL_POLICY, Self::V_SUBAGENT_DELEGATION, Self::V_HARNESS_SOURCE, Self::V_WEB_SURFACE, Self::V_PLUGIN_CLIS];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_WORKING_DIRECTORY => "WORKING_DIRECTORY",
            Self::V_SANDBOX_POLICY => "SANDBOX_POLICY",
            Self::V_APPROVAL_POLICY => "APPROVAL_POLICY",
            Self::V_SUBAGENT_DELEGATION => "SUBAGENT_DELEGATION",
            Self::V_HARNESS_SOURCE => "HARNESS_SOURCE",
            Self::V_WEB_SURFACE => "WEB_SURFACE",
            Self::V_PLUGIN_CLIS => "PLUGIN_CLIS",
        }
    }
}
