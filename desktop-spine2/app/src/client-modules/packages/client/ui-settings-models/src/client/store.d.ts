import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { CredentialInfo, LlmConfigurableProvider, LlmNativeAuth, LlmProviderInfo, SettingsNamespaceView } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { SettingsDescribeFace } from "../../../../../../client-types/packages/client/ui-settings/src/client/index.js";
import type { SettingsSchemaOperations } from "./schema-operations.js";
export declare const PI_AI_ADAPTER_NS = "llm-pi-ai";
export declare const PI_AI_PROFILE_PATH: readonly string[];
export declare function adapterNsOf(namespace: SettingsNamespaceView, piAi: SettingsNamespaceView | undefined, schema: SettingsSchemaOperations): string;
export interface ProviderDirectoryEntry {
    readonly provider: string;
    readonly displayName: string;
    readonly settingsNs: string;
    readonly settingsPath: readonly string[];
    readonly active: boolean;
    readonly declared?: boolean;
    readonly defaultBaseURL?: string;
    readonly baseURLEnv?: readonly string[];
    readonly nativeAuth?: LlmNativeAuth;
    readonly error?: string;
}
export declare function joinProviderDirectory(registered: readonly LlmProviderInfo[], directory: readonly LlmConfigurableProvider[]): ProviderDirectoryEntry[];
export interface ProviderRow {
    accountAvailable?: boolean;
    entry: ProviderDirectoryEntry;
    configured: boolean;
    removable: boolean;
    adapterNs: string;
    apiKeyEnv: string | undefined;
    credential: CredentialInfo | undefined;
    derivedCredential?: CredentialInfo;
    credentialChecks?: Readonly<Record<string, CredentialInfo>>;
}
export interface ModelsSettingsState {
    status: 'idle' | 'loading' | 'ready' | 'error';
    error: string | null;
    credentialError: string | null;
    writable: boolean;
    rows: readonly ProviderRow[];
    namespaces: ReadonlyMap<string, SettingsNamespaceView>;
}
export declare function deriveKeyRef(provider: string): string;
export declare function protocolChoices(namespace: SettingsNamespaceView | undefined, path: readonly string[], schema: SettingsSchemaOperations): string[];
export declare function reasoningLevelChoices(namespace: SettingsNamespaceView | undefined, path: readonly string[], schema: SettingsSchemaOperations): string[];
export declare class ModelsSettingsStore {
    private readonly ctx;
    private readonly schema;
    private readonly describeFace;
    readonly store: SnapshotStore<ModelsSettingsState>;
    private generation;
    private readonly pendingLoads;
    constructor(ctx: ClientContext, schema: SettingsSchemaOperations, describeFace: SettingsDescribeFace);
    load(): Promise<void>;
    private read;
    private settleLoads;
    private failLoad;
}
export declare function providerUsable(row: ProviderRow): boolean;
export type OnboardingReadiness = {
    kind: 'loading';
} | {
    kind: 'adapter-absent';
} | {
    kind: 'provider-ready';
} | {
    kind: 'credential-missing';
} | {
    kind: 'unavailable';
    reason: 'load-failed' | 'provider-inactive' | 'credentials-unavailable' | 'settings-read-only' | 'credential-read-only';
};
export declare function onboardingReadiness(state: ModelsSettingsState): OnboardingReadiness;
