import type {} from "../../../../../../../gateway/declarations/packages/session/session-title/src/types.js";
export {};
import type { SubagentAddress } from "../../../../../../../gateway/declarations/packages/subagent/subagent/src/control-types.js";
import { SessionSeq, type SessionId } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { SessionProjectionMap, SessionProjectionViewValues } from "../../../../../../../gateway/declarations/packages/session/session-projection/src/types.js";
import type { WorkspaceId } from "../../../../../../../gateway/declarations/packages/workspace/workspace/src/types.js";
import type { SessionControlFrame, SessionRenameValue, SessionSummary } from "../../../../../../../gateway/declarations/packages/api/session-controller/src/types.js";
import type { RemoteFailure, RemoteResult } from "../../../../../../../gateway/declarations/packages/typert/protocol/src/types.js";
import type { SessionListEntry } from "../../../../../../../client-modules/packages/api/session-controller/src/client/sessions/lineage.js";
import { Session } from "./session.js";
import type { SessionRemotes } from "../../../../../../../client-modules/packages/api/session-controller/src/client/sessions/remotes.js";
import type { SessionTarget } from "../../../../../../../client-modules/packages/api/session-controller/src/client/contract/sessions.js";
export type SessionListPhase = 'pending' | 'ready';
export interface SessionSearchResultItem {
    sessionId: SessionId;
    snippet: string;
}
export interface SessionListSnapshot {
    items: readonly SessionListEntry[];
    state: 'idle' | 'loading' | 'error';
    phase: SessionListPhase;
    error: RemoteFailure | null;
    projectionsBySession: Readonly<Record<SessionId, SessionProjectionSnapshot>>;
}
export interface SessionProjectionSnapshot {
    readonly values: Readonly<Partial<SessionProjectionViewValues>>;
    readonly state: 'idle' | 'loading' | 'ready' | 'migration-required' | 'error';
    readonly error: RemoteFailure | null;
}
export declare class SessionManager {
    private readonly remote;
    private readonly sessions;
    private readonly sessionDisposals;
    private readonly engagedSessions;
    private disposed;
    private readonly projectionStores;
    private summaries;
    private listState;
    private listPhase;
    private listError;
    private listInflight;
    private listMutations;
    private readonly addresses;
    private readonly projectionLoads;
    private readonly projectionInflight;
    private listSnapshotCache;
    private entryCache;
    private itemsCache;
    private readonly notifier;
    constructor(remote: SessionRemotes);
    resolveTarget(target: SessionTarget): SessionId;
    subagentAddress(sessionId: SessionId): SubagentAddress | undefined;
    drop(sessionId: SessionId, expected: Session): Promise<void>;
    dispose(): Promise<void>;
    private startSessionDisposal;
    private drainSessionDisposals;
    get(sessionId: SessionId): Session;
    private createSession;
    private effectiveBlank;
    private retainedIds;
    private pruneEngagement;
    private projectionStore;
    refreshProjections(sessionId: SessionId): Promise<void>;
    refreshList(): Promise<void>;
    search(query: string, signal: AbortSignal): Promise<RemoteResult<{
        items: SessionSearchResultItem[];
        hasMore: boolean;
    }>>;
    create(opts?: {
        workspaceId?: WorkspaceId;
        cwd?: string;
        sessionId?: SessionId;
        agentPreset?: string;
    }): Promise<RemoteResult<{
        sessionId: SessionId;
    }>>;
    fork(opts: {
        sessionId: SessionId;
        atSeq?: SessionSeq;
        allowMigration?: boolean;
        origin?: 'side';
    }): Promise<RemoteResult<{
        sessionId: SessionId;
    }>>;
    rename(sessionId: SessionId, title: string): Promise<RemoteResult<SessionRenameValue>>;
    private mergeSummary;
    private recordMutation;
    subscribe(listener: () => void): () => void;
    getListSnapshot(): SessionListSnapshot;
    projectionValues(sessionId: SessionId): Readonly<Partial<SessionProjectionMap>> | undefined;
    handleControlFrame(frame: SessionControlFrame): void;
    private replaceControlBaseline;
    handleSessionAdded(summary: SessionSummary): void;
    private applyListBlock;
    handleSessionRemoved(sessionId: SessionId): void;
    handleSessionStatus(sessionId: SessionId, running: boolean): void;
    handleSessionActivity(sessionId: SessionId, updatedAt: number): void;
    handleSessionError(sessionId: SessionId, message: string): void;
    handleConnected(): void;
    private buildListSnapshot;
}
