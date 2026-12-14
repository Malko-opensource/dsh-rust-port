import type { Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { SubagentAddress } from "../../../../../../../gateway/declarations/packages/subagent/subagent/src/control-types.js";
import type { SessionId } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { WorkspaceId } from "../../../../../../../gateway/declarations/packages/workspace/workspace/src/types.js";
import type { RemoteResult } from "../../../../../../../gateway/declarations/packages/typert/protocol/src/types.js";
import type { AgentContext } from "../scope.js";
import type { SessionSearchResultItem } from "../../../../../../../client-types/packages/api/session-controller/src/client/sessions/manager.js";
import type { SessionBinding, SessionListState } from "../../../../../../../client-types/packages/api/session-controller/src/client/sessions/service.js";
import type { SessionFace } from "./session.js";
import type { ObservableSnapshot } from "../../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { SessionReferenceSource, SessionRetainFacet } from "../../../../../../../client-types/packages/api/session-controller/src/client/index.js";
export type { AgentContext } from "../scope.js";
export type SessionTarget = SessionId | SubagentAddress;
export interface SessionReference extends Disposable {
    readonly sessionId: SessionId;
    readonly binding: SessionBinding;
    readonly ready: Promise<SessionBinding>;
    release(): void;
}
export interface SessionRetainOptions {
    readonly source: SessionReferenceSource;
    readonly connection?: boolean | undefined;
    readonly facets?: Readonly<Partial<Record<SessionRetainFacet, true>>> | undefined;
    readonly signal?: AbortSignal | undefined;
}
export interface SessionRetainInfo {
    readonly referenceCount: number;
    readonly retainedBy: Readonly<Partial<Record<SessionReferenceSource, number>>>;
    readonly retainedFacets?: Readonly<Partial<Record<SessionRetainFacet, number>>>;
    readonly connectionCount?: number;
}
export interface ISessions {
    readonly list: ObservableSnapshot<SessionListState>;
    retain(target: SessionTarget, options: SessionRetainOptions): SessionReference;
    using<T>(target: SessionTarget, options: SessionRetainOptions, operation: (reference: SessionReference) => T | Promise<T>): Promise<T>;
    retainInfo(id: SessionId): ObservableSnapshot<SessionRetainInfo>;
    readonly searchResultLimit: number;
    create(opts?: {
        workspaceId?: WorkspaceId;
        cwd?: string;
        sessionId?: SessionId;
        agentPreset?: string;
    }): Promise<SessionId>;
    subagentAddress(id: SessionId): SubagentAddress | undefined;
    refreshProjections(sessionId: SessionId): Promise<void>;
    refresh(): Promise<void>;
    search(query: string, signal: AbortSignal): Promise<RemoteResult<{
        items: SessionSearchResultItem[];
        hasMore: boolean;
    }>>;
    fork(opts: {
        sessionId: SessionId;
        atSeq?: number;
        increaseTitle?: boolean;
        onCreated?: (childId: SessionId) => void;
        allowMigration?: boolean;
        origin?: 'side';
    }): Promise<SessionId>;
    scope(id: SessionId): AgentContext | undefined;
    scopeOf(ctx: Context): SessionId | undefined;
    sessionOf(ctx: Context): SessionFace | undefined;
    binding(id: SessionId): SessionBinding | undefined;
}
