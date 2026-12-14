import type { AccountView, SignInAttemptId } from '../gateway/declarations/packages/account/deepseek-account/src/types.js';
export type DesktopMessages = {
    readonly [Key in "cliCommandMenu" | "cliCommandTitle" | "cliCommandLocation" | "cliCommandSelected" | "cliCommandTarget" | "cliCommandShadowed" | "cliCommandSelectionUnknown" | "cliCommandInstalled" | "cliCommandNotInstalled" | "cliCommandBroken" | "cliCommandInstall" | "cliCommandRepair" | "cliCommandRemove" | "cliCommandClose" | "cliCommandSwitch" | "cliCommandPreserve" | "cliCommandContinue" | "cliCommandInstallApp" | "cliCommandUpdating" | "cliCommandNewTerminal" | "cliCommandRemoved" | "cliCommandPreviousRestored" | "cliCommandOtherKept" | "cliCommandBackupKept" | "cliCommandChanged" | "cliCommandOwnershipError" | "cliCommandFailed" | "application" | "fileMenu" | "closePage" | "aboutMenu" | "settingsMenu" | "aboutProduct" | "aboutVersion" | "hideApplication" | "hideOtherApplications" | "showAllApplications" | "substitutionsMenu" | "speechMenu" | "quitApplication" | "openApplication" | "quit" | "cancel" | "quitTitle" | "quitActiveTasks" | "quitScheduledTasks" | "quitActiveAndScheduledTasks" | "backgroundNoticeBody" | "backgroundNoticeConfirm" | "edit" | "menuBar" | "delete" | "undo" | "redo" | "cut" | "copy" | "paste" | "selectAll" | "startupFailed" | "fatalSummary" | "startupAddressInUse" | "diagnosticTruncated" | "reportWrittenTo" | "getDiagnosticReport" | "reportPending" | "reportUnavailable" | "reportShareHint" | "reportRevealFailed" | "startupReinstallAdvice" | "exitApplication" | "restartApplication" | "recoveryOperationFailed" | "disableThirdPartyPlugins" | "welcomeTitle" | "welcomeBrand" | "welcomeTaglineBefore" | "welcomeTaglineBrand" | "welcomeTaglineAfter" | "welcomeDescription" | "welcomeAuthStarting" | "welcomeAuthWaiting" | "welcomeAuthWaitingDescription" | "welcomeAuthExchanging" | "welcomeAuthExpired" | "welcomeAuthExpiredDescription" | "welcomeAuthFailed" | "welcomeAuthCopyLink" | "welcomeAuthCopied" | "welcomeAuthCopyFailed" | "welcomeAuthCancel" | "welcomeAuthRetry" | "welcomeSignIn" | "welcomeApiKey" | "welcomeKeyTitle" | "welcomeKeyDescription" | "welcomeKeyPlaceholder" | "welcomeKeySave" | "welcomeKeyLater" | "welcomeKeyBack" | "welcomeSessionExpired" | "welcomeKeyBlank" | "welcomeKeyInvalid" | "welcomeKeyFailed" | "welcomeContinueFailed" | "checkUpdatesMenu" | "reloadPageMenu" | "toggleDevToolsMenu" | "restartAppHostMenu" | "updateConfigurationFailed" | "updateConfigurationRead" | "updateConfigurationFormat" | "updateConfigurationChannel" | "updateConfigurationCleanup" | "updateReloadSettings" | "updateConfigurationDetails" | "updateShowSettingsFile" | "updateCheckFailedTitle" | "updateCheckFailed" | "updateDownloadFailed" | "updateDownloadSpaceFailed" | "updateDownloadPermissionFailed" | "updateDownloadBusyFailed" | "updateInstallFailed" | "updateCheckNetworkFailed" | "updateDownloadNetworkFailed" | "updateInstallNetworkFailed" | "unknownError" | "updateCheckTitle" | "updateCurrentDetail" | "updateCurrent" | "updateChecking" | "updateDownload" | "updateDownloadedTitle" | "updateDownloadedDetail" | "updateDownloadedDetailWindows" | "updateClose" | "updateAcknowledge" | "updateLater" | "updateDownloadInProgress" | "updateDownloadDetail" | "updateDownloading" | "updateVerifying" | "updateInstalling" | "updateRetry" | "updateActiveTasks" | "updateActiveTasksDetail" | "updateStopTasks" | "updateTasksChanged" | "updateTasksUnavailable" | "updateFullscreenTimeout" | "updateStopFailed" | "updateTechnicalDetails" | "updateTitle" | "updateAvailable" | "updateDetail" | "installAndRestart" | "later" | "updateFailedTitle" | "mandatoryTitle" | "mandatoryDetail" | "mandatoryUnavailable" | "policyLoginTitle" | "policyLoginRequired" | "policyLogin" | "policyLoginFailed" | "policyLoginLoading" | "mandatoryNoRelease" | "mandatoryRefresh" | "mandatoryPage" | "mandatoryCopy" | "mandatoryPageFailed" | "mandatoryViewDownload" | "mandatoryViewPageFailed" | "mandatoryActionFailed" | "mandatoryReady" | "mandatoryVersion" | "mandatoryReadyDetail" | "mandatoryDeferred" | "mandatoryContinue" | "mandatoryInspecting" | "mandatoryStopping" | "mandatoryRestarting" | "mandatoryDownloadFailed" | "mandatoryInstallFailed" | "mandatoryOpenHelp" | "mandatoryReopen" | "mandatoryCopied" | "mandatoryCopyFailed" | "mandatoryAddress" | "mandatoryNotification"]: string;
};
export interface DesktopLocale {
    readonly id: 'en' | 'zh-CN' | 'ja' | 'es' | 'fr' | 'de' | 'ru' | 'pt';
    readonly messages: DesktopMessages;
}
interface ProductEventMap {
    auth_page_view: Record<string, never>;
    auth_page_click: {
        button_name: 'sign_in' | 'api-key';
    };
    api_key_save_click: Record<string, never>;
}
export type WelcomeSaveResult = {
    readonly ok: true;
} | {
    readonly ok: false;
};
export type WelcomeNotice = 'session-expired';
type WelcomeEventName = 'auth_page_view' | 'auth_page_click' | 'api_key_save_click';
export interface WelcomeOperations {
    /** @param eventName - allowed welcome event. @param attributes - approved fields without credentials. */
    analytics?<K extends WelcomeEventName>(eventName: K, attributes: ProductEventMap[K]): Promise<void>;
    /** @returns the Host's current effective collection policy. */
    analyticsEnabled(): Promise<boolean>;
    /** @returns the pending notification, clearing it before another renderer can receive it. */
    takeNotice(): Promise<WelcomeNotice | undefined>;
    /** @returns account state after starting a login attempt. */
    startSignIn(): Promise<AccountView>;
    /** @param id - attempt to cancel. @returns the settled state. */
    cancelSignIn(id: SignInAttemptId): Promise<AccountView>;
    /** @param id - current waiting attempt whose authorization URL is copied to the system clipboard. */
    copySignInLink(id: SignInAttemptId): Promise<void>;
    /**
     * Store the official provider's key before entering the workspace.
     * @param value - validated, trimmed API key.
     * @returns whether the write completed, without private error details.
     */
    saveApiKey(value: string): Promise<WelcomeSaveResult>;
    /**
     * Enter the workspace without writing an onboarding-completion setting.
     * @returns completion after the workspace opens.
     */
    skip(): Promise<void>;
}
export type WelcomeApi = DesktopLocale & WelcomeOperations & {
    /** @param listener - safe account snapshot recipient. @returns subscription disposer. */
    onAccountState(listener: (state: AccountView) => void): () => void;
};
export {};
