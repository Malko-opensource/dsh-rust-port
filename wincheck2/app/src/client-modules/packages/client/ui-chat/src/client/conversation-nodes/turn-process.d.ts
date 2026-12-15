import type {} from "../../../../../../../client-types/packages/core/tool-registry-ptc/src/types.js";
import type {} from "../../../../../../../client-types/packages/llm/llm-retry/src/types.js";
export {};
import type { Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { ConversationNodeDefinition } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
import { type TurnProcessSpec } from "../contract/turn-process.js";
declare module "../contract/chat-nodes.js" {
    interface ChatNodeDataMap {
        'turn-process': import("../contract/chat-nodes.js").TurnProcessChatData;
    }
}
declare module "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js" {
    interface ConversationTurnDataMap {
        'turn-process': TurnProcessSpec;
    }
}
interface TurnProcessState {
    readonly turn: number;
    readonly assistantStartByStep: ReadonlyMap<number, number>;
    readonly messageCountByStep: ReadonlyMap<number, number>;
    readonly otherStartSeq?: number;
    readonly controlAnchorSeq?: number;
    readonly messageCount: number;
    readonly toolCallCount: number;
    readonly subagentCount: number;
}
export interface ProcessEvidenceState {
    readonly turn: number;
}
export declare const processEvidenceDefinition: ConversationNodeDefinition<ProcessEvidenceState>;
export declare const turnProcessDefinition: ConversationNodeDefinition<TurnProcessState>;
export declare function registerTurnProcess(ctx: Context): void;
export {};
