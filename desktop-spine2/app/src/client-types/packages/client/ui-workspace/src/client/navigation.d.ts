/// <reference types="react" preserve="true" />
import type {} from "../../../../../../client-modules/packages/client/ui-session-status/src/client/status.js";
import type {} from "../../../../../../gateway/declarations/packages/preset/agent-preset-registry/src/types.js";
export {};
import type {} from "../../../ui-layout/src/client/index.js";
import { Service, type Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { AccessEffect } from "../../../../../../client-modules/packages/api/remote-access/src/client/when-allowed.js";
import type { RemoteEndpoint } from "../../../../api/remote-access/src/client/mount.js";
import type { ClientRemote, DirectoryListing, RemoteFailure } from "../../../../../../gateway/declarations/packages/api/remotes/src/client/index.js";
import type { ISessions, SessionTarget } from "../../../../../../client-modules/packages/api/session-controller/src/client/contract/sessions.js";
import type { ObservableSnapshot } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { IWorkspaces, WorkspaceId } from "../../../../api/workspace-controller/src/client/index.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { DraftInitializationOptions } from "../../../ui-conversation/src/client/index.js";
import type { RowToast } from "../../../../../../client-modules/packages/client/ui-workspace/src/client/contract/slots.js";
import type { WorkspaceViewStoreActions } from "./stores.js";
export interface StartSessionOptions extends DraftInitializationOptions {
    readonly agentPreset?: string;
}
export interface UiWorkspace {
    openSession(target: SessionTarget): void;
    openWorkspace(workspaceId: WorkspaceId, beforeOpen?: (sessionId: SessionId) => void, options?: Pick<StartSessionOptions, 'agentPreset'>): Promise<void>;
    forkSession(sessionId: SessionId, onCreated?: (childId: SessionId) => void, options?: Pick<Parameters<ISessions['fork']>[0], 'allowMigration' | 'atSeq'>): Promise<SessionId>;
    connectWorkspace(workspaceId: WorkspaceId, options?: Pick<StartSessionOptions, 'agentPreset'>): Promise<SessionId>;
    startSession(workspaceId?: WorkspaceId, options?: StartSessionOptions): void;
    archiveSession(sessionId: SessionId, options?: {
        readonly stopActivity?: boolean;
    }): Promise<void>;
    unarchiveSession(sessionId: SessionId): Promise<void>;
    pinSession(sessionId: SessionId): Promise<void>;
    unpinSession(sessionId: SessionId): Promise<void>;
    pickDirectory(): Promise<string | null>;
    listDirectory(path?: string, signal?: AbortSignal): Promise<DirectoryListing>;
    createDirectory(path: string, name: string): Promise<string>;
    whenAccess(workspaceId: WorkspaceId, action: RemoteEndpoint, callback: () => AccessEffect): () => void;
}
declare module "../../../../../../gateway/declarations/vendor/cordis/src/index.js" {
    interface Context {
        uiWorkspace: UiWorkspace;
    }
}
export declare class DirectoryBrowseError extends Error {
    readonly rpcError: RemoteFailure;
    readonly name = "DirectoryBrowseError";
    constructor(rpcError: RemoteFailure);
}
declare class UiWorkspaceService extends Service implements UiWorkspace {
    private readonly directoryPicker;
    private readonly workspaces;
    private readonly sessions;
    private readonly view;
    private readonly notify;
    private readonly connecting;
    private readonly lifetime;
    private readonly selection;
    private mainReference;
    private readonly recentViews;
    private restorationNavigation;
    constructor(ctx: Context, directoryPicker: ClientRemote['directoryPicker'], workspaces: IWorkspaces, sessions: ISessions, view: Pick<WorkspaceViewStoreActions, 'pinSessionOrder' | 'placeForkOrder'>, notify: (toast: RowToast) => void, recentViewLimit: ObservableSnapshot<number | undefined>);
    connectWorkspace(workspaceId: WorkspaceId, options?: Pick<StartSessionOptions, 'agentPreset'>): Promise<SessionId>;
    private connectBlank;
    private createInWorkspace;
    private createNamed;
    private restoreBlank;
    openSession(target: SessionTarget): void;
    openWorkspace(workspaceId: WorkspaceId, beforeOpen?: (sessionId: SessionId) => void, options?: Pick<StartSessionOptions, 'agentPreset'>): Promise<void>;
    private openWorkspaceSession;
    forkSession(sessionId: SessionId, onCreated?: (childId: SessionId) => void, options?: Pick<Parameters<ISessions['fork']>[0], 'allowMigration' | 'atSeq'>): Promise<SessionId>;
    private placeFork;
    startSession(workspaceId?: WorkspaceId, options?: StartSessionOptions): void;
    private prepareDraft;
    private draftPreparationFailed;
    archiveSession(sessionId: SessionId, options?: {
        readonly stopActivity?: boolean;
    }): Promise<void>;
    unarchiveSession(sessionId: SessionId): Promise<void>;
    pinSession(sessionId: SessionId): Promise<void>;
    unpinSession(sessionId: SessionId): Promise<void>;
    pickDirectory(): Promise<string | null>;
    listDirectory(path?: string, signal?: AbortSignal): Promise<DirectoryListing>;
    createDirectory(path: string, name: string): Promise<string>;
    whenAccess(workspaceId: WorkspaceId, action: RemoteEndpoint, callback: () => AccessEffect): () => void;
    private watchNavigation;
    private restoreSelection;
    private initializeDefaultWorkspace;
    private clearArchivedCurrent;
    private clearMain;
    private replaceMain;
}
export { UiWorkspaceService };
