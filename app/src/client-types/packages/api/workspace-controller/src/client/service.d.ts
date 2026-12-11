import { Service, type Context } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { RemoteFailure } from "../../../../../../gateway/declarations/packages/typert/protocol/src/index.js";
import type { WorkspaceId } from "../../../../../../gateway/declarations/packages/workspace/workspace/src/types.js";
import type { WorkspaceView } from "../../../../../../gateway/declarations/packages/api/workspace-controller/src/types.js";
import type { ClientWorkspaceModel, WorkspaceSnapshot } from "./model.js";
export declare class WorkspaceCreateError extends Error {
    readonly rpcError: RemoteFailure;
    readonly name = "WorkspaceCreateError";
    constructor(rpcError: RemoteFailure);
}
export declare class WorkspaceArchiveError extends Error {
    readonly rpcError: RemoteFailure;
    readonly name = "WorkspaceArchiveError";
    constructor(rpcError: RemoteFailure);
}
export interface WorkspaceSource {
    getSnapshot(): WorkspaceSnapshot;
    subscribe(listener: () => void): () => void;
}
export interface IWorkspaces {
    readonly list: WorkspaceSource;
    create(input: {
        path: string;
    }): Promise<WorkspaceView>;
    initializeDefault(signal?: AbortSignal): Promise<WorkspaceView | undefined>;
    rename(workspaceId: WorkspaceId, title: string): Promise<WorkspaceView>;
    delete(workspaceId: WorkspaceId): Promise<void>;
    insertBefore(workspaceId: WorkspaceId, beforeWorkspaceId?: WorkspaceId): Promise<void>;
    archiveSession(sessionId: SessionId, options?: {
        readonly stopActivity?: boolean;
    }): Promise<void>;
    unarchiveSession(sessionId: SessionId): Promise<void>;
    pinSession(sessionId: SessionId): Promise<void>;
    unpinSession(sessionId: SessionId): Promise<void>;
    insertSessionBefore(workspaceId: WorkspaceId, sessionId: SessionId, beforeSessionId?: SessionId): Promise<WorkspaceView>;
}
export declare class WorkspaceController extends Service implements IWorkspaces {
    private readonly model;
    readonly list: WorkspaceSource;
    constructor(ctx: Context, model: ClientWorkspaceModel);
    create(input: {
        path: string;
    }): Promise<WorkspaceView>;
    initializeDefault(signal?: AbortSignal): Promise<WorkspaceView | undefined>;
    rename(workspaceId: WorkspaceId, title: string): Promise<WorkspaceView>;
    delete(workspaceId: WorkspaceId): Promise<void>;
    insertBefore(workspaceId: WorkspaceId, beforeWorkspaceId?: WorkspaceId): Promise<void>;
    archiveSession(sessionId: SessionId, options?: {
        readonly stopActivity?: boolean;
    }): Promise<void>;
    unarchiveSession(sessionId: SessionId): Promise<void>;
    pinSession(sessionId: SessionId): Promise<void>;
    unpinSession(sessionId: SessionId): Promise<void>;
    insertSessionBefore(workspaceId: WorkspaceId, sessionId: SessionId, beforeSessionId?: SessionId): Promise<WorkspaceView>;
}
