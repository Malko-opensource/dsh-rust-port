import type { SessionId } from "../../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { ISessions } from "../contract/sessions.js";
import type { SessionListState } from "../../../../../../../client-types/packages/api/session-controller/src/client/sessions/service.js";
export declare function selectSessionDirectory(state: SessionListState, sessionId: SessionId): string | undefined;
export declare function sessionDirectory(sessions: ISessions, sessionId: SessionId): string | undefined;
