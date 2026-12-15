/// <reference types="react" preserve="true" />
import type {} from "../../../ui-settings/src/client/contract/slots.js";
import type {} from "../../../product-analytics/src/client/index.js";
import type { Context as ClientContext } from "../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { BundleInfo, ChangeResult, ManagementError, PluginEntryId, PluginInfo, PluginInspectProblem, PluginInstallFailureKind, PluginInstallLogChunk, PluginInstallProgress, PluginInstallRequestId, PluginRegistries, PluginSpecInspection, PluginUpdateProgress, PluginUpdateResult, PluginUpdateStep, PluginVersion, PluginVersionList, ReadOnlyReason, Registry, RestartReason } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { SnapshotStore } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { HostObservable } from "../../../ui-slots/src/client/renderer.js";
import type { LocalizedText, PluginLocalizedMeta } from "../../../../../../gateway/declarations/packages/util/package-manifest/src/types.js";
import type { SettingsDescribeFace } from "../../../ui-settings/src/client/settings-mirror.js";
import type { ConfigForms } from "../../../../../../client-types/packages/client/ui-settings/src/client/config-form.js";
import type { ConfigLedger } from "../../../../../../client-types/packages/client/ui-plugin-manager/src/client/config-ledger.js";
import type { PluginTabInstall, PluginTabUpdate } from "./slot-contract.js";
import type { PluginTab } from "../../../../../../client-types/packages/client/ui-plugin-manager/src/client/tab-ledger.js";
import { BundleDetailController, type BundleDetailsState } from "./detail-store.js";
import type { LocaleSnapshot } from "../../../../../../client-types/packages/client/locale/src/client/index.js";
export declare function bundleBusy(state: PluginManagerState, packageName: string): boolean;
export type FailedAction = 'enable' | 'disable' | 'uninstall' | 'rowEnable' | 'rowDisable';
export type ManagerNotice = {
    readonly kind: 'restart';
    readonly packageName: string;
    readonly reason: RestartReason | undefined;
    readonly seq: number;
} | {
    readonly kind: 'overridden';
    readonly packageName: string;
    readonly seq: number;
} | {
    readonly kind: 'cancelled';
    readonly seq: number;
} | {
    readonly kind: 'refresh-failed';
    readonly seq: number;
} | {
    readonly kind: 'install';
    readonly outcome: 'done' | 'failed' | 'unconfirmed' | 'applying' | 'unknown';
    readonly seq: number;
} | {
    readonly kind: 'failed';
    readonly action: FailedAction;
    readonly error?: ManagementError;
    readonly reason: string;
    readonly packageName?: string;
    readonly seq: number;
};
export interface PackageRow {
    readonly entryId?: PluginEntryId;
    readonly rowId: string;
    readonly moduleName: string;
    readonly meta?: PluginLocalizedMeta;
    readonly enabled: boolean;
    readonly phase: PluginInfo['fiberPhase'];
    readonly diagnostic?: string;
    readonly readOnlyReason?: ReadOnlyReason;
}
export interface PackageView {
    readonly name: string;
    readonly official: boolean;
    readonly availability: BundleInfo['availability'];
    readonly installTarget?: NonNullable<BundleInfo['installTarget']>;
    readonly version?: string;
    readonly description?: string;
    readonly meta?: PluginLocalizedMeta;
    readonly installed: boolean;
    readonly listedByDefault?: boolean;
    readonly source?: string;
    readonly optional: boolean;
    readonly removable: boolean;
    readonly update?: BundleInfo['update'];
    readonly enabled: boolean;
    readonly readOnlyReason?: ReadOnlyReason;
    readonly error?: ManagementError;
    readonly rows: readonly PackageRow[];
}
export type InstallSubject = Extract<PluginSpecInspection, {
    status: 'accepted';
}> & {
    readonly spec: string;
    readonly bundled?: true;
    readonly selection?: boolean;
    readonly saveExact?: boolean;
};
export type RegistryChoice = {
    readonly kind: 'offered';
    readonly registry: Registry;
} | {
    readonly kind: 'custom';
    readonly url: string;
};
export declare function registryKey(registry: Registry, resolved: string | null): string;
export declare function offeredRegistries(registries: PluginRegistries | null): Registry[];
export interface InstallInputError {
    readonly problem: PluginInspectProblem | 'shipped';
    readonly reason: string;
    readonly registries?: readonly Registry[];
}
export interface InstallRun {
    readonly jobId: string;
    readonly command: string;
    readonly cwd: string;
    readonly output: string;
    readonly exitCode?: number | null;
}
export interface InstallState {
    readonly open: boolean;
    readonly spec: string;
    readonly mirrorRecovery?: boolean;
    readonly confirmed?: {
        readonly title: string;
        readonly version: string;
    };
    readonly registries: PluginRegistries | null;
    readonly registry: RegistryChoice;
    readonly registryOpen: boolean;
    readonly registryError: boolean;
    readonly attempts: {
        readonly registries: readonly Registry[];
        readonly total: number;
    } | null;
    readonly phase: 'idle' | 'checking' | 'starting' | 'running' | 'cancelling' | 'applying' | 'unconfirmed' | 'unknown' | 'done' | 'failed';
    readonly requestId?: PluginInstallRequestId;
    readonly inputError: InstallInputError | null;
    readonly subject: InstallSubject | null;
    readonly runs: readonly InstallRun[];
    readonly detailsOpen: boolean;
    readonly logPath: string | null;
    readonly installed: string | null;
    readonly installedVersion: string | null;
    readonly restartRequired: boolean;
    readonly restartReason?: RestartReason;
    readonly failure: {
        readonly reason: string;
        readonly error?: ManagementError;
        readonly kind?: PluginInstallFailureKind;
        readonly stage?: ChangeResult['stage'];
        readonly enabled?: boolean;
        readonly failedAt?: 'registry' | 'spec-host';
        readonly pendingBuilds?: readonly string[];
        readonly uncertainty?: 'result' | 'cancellation' | 'acceptance';
    } | null;
    readonly approvedBuilds: readonly string[];
    readonly enabling: boolean;
}
export declare function isInstallPending(phase: InstallState['phase']): boolean;
export declare function githubRecoveryRegistry(install: InstallState): Registry | undefined;
export declare function asksMirror(install: InstallState): boolean;
export interface ConfirmState {
    readonly action: 'uninstall';
    readonly packageName: string;
}
export type VersionCheck = {
    readonly phase: 'checking';
} | {
    readonly phase: 'done';
    readonly list: PluginVersionList;
    readonly checkedAt: number;
};
export declare function updateCandidate(list: PluginVersionList): PluginVersion | undefined;
export declare function installable(version: PluginVersion): boolean;
export type UpdateSource = {
    readonly kind: 'registry';
    readonly registry: Registry;
} | {
    readonly kind: 'git';
    readonly spec: string;
};
export interface UpdateState {
    readonly packageName: string;
    readonly from: string;
    readonly to: string;
    readonly source: UpdateSource;
    readonly phase: 'confirm' | 'running' | 'done';
    readonly steps: readonly PluginUpdateStep[];
    readonly requestId?: PluginInstallRequestId;
    readonly result: PluginUpdateResult | null;
    readonly lost?: string;
    readonly outputOpen: boolean;
}
export declare function pendingUpdateBuilds(update: UpdateState): readonly string[];
export declare function failedChange(change: PluginUpdateResult['result']): boolean;
export interface PluginManagerState {
    readonly status: 'idle' | 'loading' | 'ready' | 'error' | 'unavailable';
    readonly refreshStatus: 'idle' | 'refreshing' | 'failed';
    readonly refreshProgress: {
        readonly phase: 'loading';
    } | {
        readonly phase: 'checking';
        readonly current: number;
        readonly total: number;
    } | null;
    readonly packages: readonly PackageView[];
    readonly busy: readonly string[];
    readonly notice: ManagerNotice | null;
    readonly install: InstallState;
    readonly confirm: ConfirmState | null;
    readonly highlight: string | null;
    readonly versions: Readonly<Record<string, VersionCheck>>;
    readonly update: UpdateState | null;
}
export interface PluginManagerFace {
    resolveText: (text: LocalizedText) => string;
    configForm: ConfigForms['get'];
    hooks: {
        configurations: SettingsDescribeFace;
        pluginManager: SnapshotStore<PluginManagerState>;
        configLedger: HostObservable<ConfigLedger>;
        pluginTabs: HostObservable<readonly PluginTab[]>;
        bundleDetails: SnapshotStore<BundleDetailsState>;
        locale: HostObservable<LocaleSnapshot>;
    };
    loadDetail: BundleDetailController['load'];
    retryDetail: BundleDetailController['retry'];
    detailImage: BundleDetailController['image'];
    ensure: () => void;
    refresh: () => void;
    openInstall: () => void;
    installFrom: (target: PluginTabInstall) => void;
    closeInstall: () => void;
    editInstallSpec: (text: string) => void;
    runInstall: () => void;
    toggleRegistryOptions: () => void;
    chooseRegistry: (choice: RegistryChoice) => void;
    changeRegistry: () => void;
    useGithubMirror: () => void;
    approveBuildsAndRetry: () => void;
    cancelInstall: () => void;
    reconcileInstall: () => void;
    toggleInstallDetails: () => void;
    enableInstalled: () => void;
    clearHighlight: () => void;
    setEnabled: (packageName: string, enabled: boolean) => void;
    update: (packageName: string) => void;
    uninstall: (packageName: string) => void;
    confirm: () => void;
    cancelConfirm: () => void;
    setRowEnabled: (entryId: PluginEntryId, enabled: boolean) => void;
    dismissNotice: () => void;
    checkVersions: (packageName: string) => void;
    ensureVersions: (packageName: string) => void;
    openUpdate: (packageName: string, version: string) => void;
    openGitUpdate: (target: PluginTabUpdate) => void;
    runUpdate: () => void;
    approveUpdateBuildsAndRetry: () => void;
    closeUpdate: () => void;
    toggleUpdateOutput: () => void;
}
export declare function rowKey(entryId: string): string;
export declare function packageView(bundle: BundleInfo, plugins: readonly PluginInfo[]): PackageView;
export declare function sortPackages(packages: readonly PackageView[]): PackageView[];
export declare class PluginManagerController {
    private readonly ctx;
    private readonly store;
    private inFlight;
    private readonly versionChecks;
    private rerun;
    private generation;
    private disposed;
    private hasCachedInventory;
    private pendingConfirm;
    private inspectAbort;
    private request;
    private noticeSeq;
    private analyticsAttempt;
    private registryRead;
    private transientRegistry;
    readonly details: BundleDetailController;
    private readonly registryMemory;
    constructor(ctx: ClientContext);
    getSnapshot(): PluginManagerState;
    observeChanges(packageName: string): HostObservable<boolean>;
    dispose(): void;
    inject(configLedger: HostObservable<ConfigLedger>, pluginTabs: HostObservable<readonly PluginTab[]>, resolveText: PluginManagerFace['resolveText']): PluginManagerFace;
    private openDialog;
    private openUpdateDialog;
    updateProgress(progress: PluginUpdateProgress): void;
    private checkVersions;
    private checkAllVersions;
    private runUpdate;
    private dropStaleVersions;
    private patchVersions;
    installProgress(progress: PluginInstallProgress): void;
    private currentRegistryRead;
    private readRegistries;
    appendLog(chunk: PluginInstallLogChunk): void;
    load(): Promise<void>;
    private refresh;
    private settleRefresh;
    private read;
    private shouldRerun;
    private confirm;
    private abortInspect;
    private gone;
    private openCatalogInstall;
    private runInstall;
    private startInstall;
    private reconcileInstall;
    private settleInstall;
    private installUncertain;
    private approveBuildsAndRetry;
    private cancelInstall;
    private sendCancellation;
    private notifyHiddenInstall;
    private offerSpecAgain;
    private enableInstalled;
    private run;
    private applied;
    private trackToggle;
    private finishAnalytics;
    private patch;
    private patchInstall;
}
