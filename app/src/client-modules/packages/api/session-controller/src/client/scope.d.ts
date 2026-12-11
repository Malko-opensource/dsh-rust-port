import type { Context, Fiber } from "../../../../../../gateway/declarations/vendor/cordis/src/index.js";
import type { ClientRemote } from "../../../../../../gateway/declarations/packages/api/gateway/src/client/index.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { TypertRemoteScopeApi } from "../../../../../../gateway/declarations/packages/typert/protocol/src/index.js";
export type AgentContext = Omit<Context, 'remote'> & {
    readonly remote: ClientRemote & TypertRemoteScopeApi<'agent'>;
};
interface ScopeIdentity {
    readonly sessionId: SessionId;
}
export interface AgentScopeHandle {
    ctx: AgentContext;
    fiber: Fiber;
}
export declare function createScope(ctx: Context, key: SessionId): AgentScopeHandle;
export declare function scopeOf(ctx: Context): SessionId | undefined;
export declare function scopeIdentityOf(ctx: Context): ScopeIdentity | undefined;
export {};
