/// <reference types="react" preserve="true" />
import type { SessionListState, SessionSummary } from "../../../../api/session-controller/src/client/sessions/service.js";
import type { SessionSearchResultItem } from "../../../../api/session-controller/src/client/sessions/manager.js";
import type { WorkspaceId, WorkspaceView } from "../../../../api/workspace-controller/src/client/index.js";
import type { SessionStatusSnapshot } from "../../../../../../client-modules/packages/client/ui-session-status/src/client/status.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import { TextSearchIndex } from "../../../../util/text-search/src/index.js";
export declare const UNGROUPED_KEY = "";
export declare function owningGroupKey(workspaces: readonly WorkspaceView[], sessionId: SessionId): string;
export type SessionPendingInteractionStatus = 'approval' | 'plan-review' | 'question';
type SessionStatuses = SessionStatusSnapshot;
export declare function currentRowSessionId(list: SessionListState): SessionId | undefined;
export interface SessionNode {
    id: SessionId;
    title: string;
    blank: boolean;
    pendingInteraction?: SessionPendingInteractionStatus;
    running: boolean;
    runningSubagentCount: number;
    completed: boolean;
    failed: boolean;
    pinned: boolean;
    archived: boolean;
    updatedAt: number;
    cwd?: string;
}
export type SessionOrderBy = 'manual' | 'updated';
export interface GroupNode {
    key: string;
    workspaceId: WorkspaceId | undefined;
    cwd: string | undefined;
    createdAt: number | undefined;
    label: string;
    sessionCount: number;
    expanded: boolean;
    containsCurrent: boolean;
    sessions: readonly SessionNode[];
}
export interface SearchResultNode {
    id: SessionId;
    title: string;
    workspace: string;
    pendingInteraction?: SessionPendingInteractionStatus;
    running: boolean;
    runningSubagentCount: number;
    completed: boolean;
    failed: boolean;
    archived: boolean;
    snippet?: string;
}
export interface SearchResultSet {
    items: readonly SearchResultNode[];
    hasMore: boolean;
}
export interface TreeView {
    expandedGroups: readonly string[];
    ungroupedOrder?: readonly string[];
}
export declare function workspaceLabel(cwd: string | undefined): string;
export declare function orderByRecency(sessionIds: readonly SessionId[], summaries: SessionListState['byId']): SessionId[];
export declare function reconcileManualOrder(memberIds: readonly SessionId[], savedOrder: readonly string[] | undefined, summaries: SessionListState['byId'], rowState?: Pick<SessionRowState, 'pinnedSessionIds' | 'archivedSessionIds'>): SessionId[];
export declare function pinCurrentBlank(order: readonly SessionId[], currentBlank: SessionId | undefined): SessionId[];
export type ArchivedFilter = 'default' | 'show' | 'only';
export interface SessionRowState {
    pinnedSessionIds: readonly SessionId[];
    archivedSessionIds: readonly SessionId[];
    archivedFilter: ArchivedFilter;
}
export declare function deriveGroups(list: SessionListState, workspaces: readonly WorkspaceView[], rowState: SessionRowState, statuses: SessionStatuses, view: TreeView): GroupNode[];
export declare function sessionMemberIds(list: SessionListState): SessionId[];
export declare function visibleSessionIds(list: SessionListState, archivedSessionIds: readonly SessionId[], archivedFilter: ArchivedFilter): SessionId[];
export declare function deriveFlat(list: SessionListState, sessionIds: readonly SessionId[], rowState: SessionRowState, statuses: SessionStatuses): SessionNode[];
export declare function sessionSearchIndex(list: SessionListState, workspaces: readonly WorkspaceView[], archivedSessionIds: readonly SessionId[], archivedFilter: ArchivedFilter, previous?: TextSearchIndex<SessionSummary>): TextSearchIndex<SessionSummary>;
export declare function deriveSearchResults(list: SessionListState, workspaces: readonly WorkspaceView[], query: string, archivedSessionIds: readonly SessionId[], archivedFilter: ArchivedFilter, statuses: SessionStatuses, content: {
    items: readonly SessionSearchResultItem[];
    hasMore: boolean;
}, limit: number, index: TextSearchIndex<SessionSummary>): SearchResultSet;
export declare function owningParentFolder(path: string, parents: readonly string[]): string | undefined;
export {};
