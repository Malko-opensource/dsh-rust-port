#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_SnapshotProfile, V0 => "headless", V1 => "sdk", V2 => "sdk-minimal", V3 => "acp", V4 => "web");
crate::wire_choices!(T_SnapshotRecording, V0 => "live", V1 => "authored");
crate::named_wire_record!(T_SnapshotHeaderManifest {
    #[serde(rename = "class", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_class: WireText,
    #[serde(rename = "pin", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_pin: MaybeMissing<True>,
    #[serde(rename = "systemPromptSource", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_systemPromptSource: MaybeMissing<WireText>,
    #[serde(rename = "toolSchemasSource", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_toolSchemasSource: MaybeMissing<WireText>,
    #[serde(rename = "childSystemPrompts", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_childSystemPrompts: MaybeMissing<Vec<WireNumber>>,
    #[serde(rename = "childToolSchemas", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_childToolSchemas: MaybeMissing<Vec<WireNumber>>,
    #[serde(rename = "changes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_changes: MaybeMissing<WireNumber>,
    #[serde(rename = "promptChanges", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_promptChanges: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_SnapshotReplayManifest {
    #[serde(rename = "override", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_override: True,
});
crate::wire_choices!(T_SnapshotPlatform, V0 => "posix", V1 => "pwsh");
crate::wire_choices!(T_SnapshotPermission, V0 => "read-only", V1 => "workspace-write", V2 => "danger-full-access");
crate::wire_choices!(N_27_T_SnapshotWorkspaceManifest_f_parent, V0 => "outside-temp");
crate::named_wire_record!(T_SnapshotWorkspaceManifest {
    #[serde(rename = "setup", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_setup: MaybeMissing<WireText>,
    #[serde(rename = "final", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_final: MaybeMissing<True>,
    #[serde(rename = "parent", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_parent: MaybeMissing<N_27_T_SnapshotWorkspaceManifest_f_parent>,
});
crate::named_wire_record!(T_SnapshotInputAttachment {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "mediaType", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mediaType: WireText,
    #[serde(rename = "data", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_data: WireText,
});
crate::named_wire_record!(T_SnapshotInputManifest {
    #[serde(rename = "task", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_task: MaybeMissing<WireText>,
    #[serde(rename = "attachments", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_attachments: MaybeMissing<Vec<T_SnapshotInputAttachment>>,
});
crate::named_wire_record!(T_SnapshotSessionReference {
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: WireText,
});
crate::wire_choices!(T_SnapshotSessionFormatCoverage, V0 => "multi-hop", V1 => "packed-row", V2 => "retry-failure", V3 => "shipped-profile", V4 => "adjacent-migration", V5 => "retired-tools");
crate::named_wire_record!(T_SnapshotSessionFormatManifest {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireNumber,
    #[serde(rename = "coverage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_coverage: Vec<T_SnapshotSessionFormatCoverage>,
});
crate::named_wire_record!(T_SnapshotManifest {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: crate::wire::LiteralInteger<1>,
    #[serde(rename = "scenario", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_scenario: MaybeMissing<WireText>,
    #[serde(rename = "profile", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_profile: T_SnapshotProfile,
    #[serde(rename = "composition", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_composition: MaybeMissing<WireText>,
    #[serde(rename = "recording", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_recording: MaybeMissing<T_SnapshotRecording>,
    #[serde(rename = "header", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_header: MaybeMissing<T_SnapshotHeaderManifest>,
    #[serde(rename = "replay", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_replay: MaybeMissing<T_SnapshotReplayManifest>,
    #[serde(rename = "platform", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_platform: MaybeMissing<T_SnapshotPlatform>,
    #[serde(rename = "permission", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_permission: MaybeMissing<T_SnapshotPermission>,
    #[serde(rename = "environment", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_environment: MaybeMissing<crate::wire::WireMap<WireText>>,
    #[serde(rename = "workspace", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_workspace: MaybeMissing<T_SnapshotWorkspaceManifest>,
    #[serde(rename = "input", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_input: MaybeMissing<T_SnapshotInputManifest>,
    #[serde(rename = "session", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_session: MaybeMissing<T_SnapshotSessionReference>,
    #[serde(rename = "sessionFormat", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sessionFormat: MaybeMissing<T_SnapshotSessionFormatManifest>,
});
crate::wire_choices!(T_SnapshotSessionWriteMode, V0 => "replay", V1 => "record", V2 => "refresh");
