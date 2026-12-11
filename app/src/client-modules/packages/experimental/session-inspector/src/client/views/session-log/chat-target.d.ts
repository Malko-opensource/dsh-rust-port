import type { SessionEventLike } from "../../../../../../../../client-types/packages/api/session-controller/src/client/index.js";
import type { StreamChunk } from "../../../../../../../../gateway/declarations/packages/llm/llm/src/index.js";
import type { InspectorChatTarget } from "../objects.js";
export interface SessionLogAnchor {
    readonly event: SessionEventLike;
    readonly chunk?: StreamChunk;
}
export declare function sessionLogChatTarget(anchor: SessionLogAnchor): InspectorChatTarget;
