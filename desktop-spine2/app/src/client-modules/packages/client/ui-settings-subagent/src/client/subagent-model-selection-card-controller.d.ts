/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { ModelProviderGroup } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { SnapshotStore } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { SettingsFormScope, SettingsFormShell } from "../../../../../../ported/packages/client/ui-primitives/src/client/settings-form/form-model.ts";
export declare const SUBAGENT_MODEL_SELECTION_NS = "subagent-model-selection-settings";
export interface AllowedSubagentModel {
    provider: string;
    model: string;
}
export interface SubagentModelSelectionSettings {
    enabled: boolean;
    allowedModels: AllowedSubagentModel[];
    defaultModel?: AllowedSubagentModel;
}
export interface SubagentModelCandidate extends AllowedSubagentModel {
    key: string;
    providerName: string;
    modelName: string;
    available: boolean;
    selected: boolean;
}
export interface SubagentModelSelectionCardState extends SettingsFormShell {
    enabled: boolean;
    candidates: readonly SubagentModelCandidate[];
    defaultCandidates: readonly SubagentModelCandidate[];
    defaultKey: string | undefined;
    catalogStatus: 'idle' | 'loading' | 'ready' | 'error';
    catalogPartial: boolean;
    conflicted: boolean;
}
export interface SubagentModelSelectionCardFace {
    hooks: {
        subagentModelSelectionCard: SnapshotStore<SubagentModelSelectionCardState>;
    };
    toggleEnabled: () => void;
    toggleModel: (key: string) => void;
    selectDefault: (key: string | undefined) => void;
    retryCatalog: () => void;
    save: () => void;
    discard: () => void;
}
export declare function subagentModelKey(route: AllowedSubagentModel): string;
export declare function subagentModelCandidates(groups: readonly ModelProviderGroup[], stored: readonly AllowedSubagentModel[], selected: ReadonlySet<string>): SubagentModelCandidate[];
export declare class SubagentModelSelectionCardController {
    private readonly scope;
    private readonly ctx;
    private catalogGroups;
    private catalogPartial;
    private catalogStatus;
    private draftEnabled;
    private draftRoutes;
    private draftDefault;
    private draftRevision;
    private saving;
    private failed;
    private conflicted;
    private disposed;
    private saveGeneration;
    private catalogGeneration;
    private readonly store;
    private readonly unsubscribe;
    constructor(scope: SettingsFormScope<SubagentModelSelectionSettings>, ctx: ClientContext);
    dispose(): void;
    inject(): SubagentModelSelectionCardFace;
    private currentRoutes;
    private currentDefault;
    private desiredDefault;
    private matchesHost;
    private catalogWanted;
    private currentEnabled;
    private selected;
    private enabled;
    private beginDraft;
    private toggleEnabled;
    private selectDefault;
    private toggleModel;
    private clearDraft;
    private discard;
    private candidates;
    private defaultCandidates;
    private desiredRoutes;
    private save;
    refreshCatalog(): void;
    resetConnection(): void;
    private loadCatalog;
    private projection;
    private publish;
}
