import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { LlmDiscoveredModel, LlmModelDiscoveryRequest, SettingsNamespaceView, SettingsPathOpView } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
export type SettingsWriteOutcome = {
    readonly kind: 'written';
    readonly view: SettingsNamespaceView;
} | {
    readonly kind: 'conflict';
    readonly message: string;
} | {
    readonly kind: 'refused';
    readonly message: string;
};
export type ModelDiscoveryOutcome = {
    readonly kind: 'found';
    readonly models: readonly LlmDiscoveredModel[];
} | {
    readonly kind: 'refused';
    readonly message: string;
};
export interface ModelsOperations {
    storeCredential(ref: string, value: string): Promise<string | undefined>;
    removeCredential(ref: string): Promise<string | undefined>;
    writeSettings(ns: string, ops: SettingsPathOpView[], expectedRevision: number | undefined): Promise<SettingsWriteOutcome>;
    discoverModels(settingsNs: string, request: LlmModelDiscoveryRequest): Promise<ModelDiscoveryOutcome>;
}
export declare function createModelsOperations(ctx: ClientContext): ModelsOperations;
