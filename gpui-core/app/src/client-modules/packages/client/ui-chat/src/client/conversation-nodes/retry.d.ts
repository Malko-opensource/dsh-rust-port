import type {} from "../../../../../../../client-types/packages/llm/llm-retry/src/types.js";
import type { Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { ConversationNodeDefinition, ModelRetryNode } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
import type { RetryChatData } from "../contract/chat-nodes.js";
declare module "../contract/chat-nodes.js" {
    interface ChatNodeDataMap {
        'model-retry': RetryChatData;
    }
}
export interface RetryState {
    readonly turn: number;
    readonly step: number;
    readonly attempts: readonly ModelRetryNode[];
}
export declare const retryDefinition: ConversationNodeDefinition<RetryState>;
export declare function registerRetryConversationNode(ctx: Context): void;
