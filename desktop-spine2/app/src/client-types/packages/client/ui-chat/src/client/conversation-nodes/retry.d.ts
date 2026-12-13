import type {} from "../../../../../llm/llm-retry/src/types.js";
import type { Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { ConversationNodeDefinition, ModelRetryNode } from "../../../../ui-conversation/src/client/index.js";
import type { RetryChatData } from "../../../../../../../client-modules/packages/client/ui-chat/src/client/contract/chat-nodes.js";
declare module "../../../../../../../client-modules/packages/client/ui-chat/src/client/contract/chat-nodes.js" {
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
