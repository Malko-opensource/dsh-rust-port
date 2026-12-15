/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type { SnapshotStore } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { SettingsFieldState, SettingsFormActions, SettingsFormScope, SettingsFormShell } from "../../../../../../ported/packages/client/ui-primitives/src/client/settings-form/form-model.ts";
export interface SubagentLimitsSettings {
    maxDepth: number;
    maxActiveSubagents: number;
}
export interface SubagentLimitsCardState extends SettingsFormShell {
    maxDepth: SettingsFieldState;
    maxActiveSubagents: SettingsFieldState;
}
export interface SubagentLimitsCardFace extends SettingsFormActions {
    hooks: {
        subagentLimitsCard: SnapshotStore<SubagentLimitsCardState>;
    };
}
export declare class SubagentLimitsCardController {
    private readonly form;
    private readonly store;
    constructor(scope: SettingsFormScope<SubagentLimitsSettings>);
    inject(): SubagentLimitsCardFace;
    dispose(): void;
}
