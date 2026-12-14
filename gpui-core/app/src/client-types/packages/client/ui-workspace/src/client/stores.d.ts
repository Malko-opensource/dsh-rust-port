import type { EngineStoreHandle } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { SessionListState } from "../../../../api/session-controller/src/client/sessions/service.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import { type ArchivedFilter, type SessionRowState } from "./tree.js";
export declare const FLAT_SESSION_ORDER_KEY = "__flat_session_order__";
export type SessionGroupBy = 'workspace' | 'workspace-tree' | 'flat';
export type SessionOrderBy = 'manual' | 'updated';
type WorkspaceViewState = {
    groupBy: SessionGroupBy;
    orderBy: SessionOrderBy;
    groupExpansion: Record<string, boolean>;
    sessionOrderByAccount: Record<string, string[]>;
    archivedFilter?: ArchivedFilter;
};
type SessionOrderSource = {
    members: Readonly<Record<string, readonly SessionId[]>>;
    summaries: SessionListState['byId'];
    rowState: Pick<SessionRowState, 'pinnedSessionIds' | 'archivedSessionIds'>;
};
type WorkspaceViewActions = {
    setGroupBy: (draft: WorkspaceViewState, mode: SessionGroupBy) => void;
    setOrderBy: (draft: WorkspaceViewState, mode: SessionOrderBy, initialOrders: Readonly<Record<string, readonly string[]>>) => void;
    setGroupExpanded: (draft: WorkspaceViewState, key: string, expanded: boolean) => void;
    retainAccountKeys: (draft: WorkspaceViewState, workspaceKeys: readonly string[]) => void;
    syncSessionOrders: (draft: WorkspaceViewState, orders: Readonly<Record<string, readonly string[]>>) => void;
    setSessionOrder: (draft: WorkspaceViewState, accountKey: string, order: readonly string[], initialOrders: Readonly<Record<string, readonly string[]>>) => void;
    pinSessionOrder: (draft: WorkspaceViewState, sessionId: string, accountKeys: readonly string[], source: SessionOrderSource) => void;
    placeForkOrder: (draft: WorkspaceViewState, childId: string, sourceId: string, accountKeys: readonly string[], source: SessionOrderSource) => void;
    setArchivedFilter: (draft: WorkspaceViewState, filter: ArchivedFilter) => void;
};
export declare function createWorkspaceViewStore(): EngineStoreHandle<WorkspaceViewState, WorkspaceViewActions>;
export type WorkspaceViewStoreActions = ReturnType<ReturnType<typeof createWorkspaceViewStore>['create']>['actions'];
export {};
