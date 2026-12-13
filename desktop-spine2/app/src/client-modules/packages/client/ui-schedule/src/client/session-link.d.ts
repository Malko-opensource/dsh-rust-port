import type { SessionListState } from "../../../../../../client-types/packages/api/session-controller/src/client/sessions/service.js";
import type { WorkspaceSnapshot } from "../../../../../../client-types/packages/api/workspace-controller/src/client/index.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
export type SessionLinkState = 'available' | 'loading' | 'archived' | 'unavailable';
export declare function sessionLinkState(id: SessionId, sessions: SessionListState, workspaces: WorkspaceSnapshot): SessionLinkState;
