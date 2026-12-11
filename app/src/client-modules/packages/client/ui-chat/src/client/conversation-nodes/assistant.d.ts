import type {} from "../../../../../../../client-types/packages/llm/llm-retry/src/types.js";
import type { Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { AssistantBlock, ConversationMatch, ConversationNodeDefinition } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
import type { AssistantChatData } from "../contract/chat-nodes.js";
declare module "../contract/chat-nodes.js" {
    interface ChatNodeDataMap {
        'assistant-step': AssistantChatData;
    }
}
declare module "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js" {
    interface ConversationStepDataMap {
        'assistant-step': AssistantChatData;
    }
}
interface AssistantState {
    readonly turn: number;
    readonly step: number;
    readonly blocks: readonly (AssistantBlock | undefined)[];
    readonly visibleByIndex: readonly boolean[];
    readonly visibleBlocks: number;
    readonly firstVisibleSeq: number | undefined;
    readonly firstVisibleTime: number | undefined;
    readonly firstTokenTime: number | undefined;
    readonly final: ConversationMatch | undefined;
    readonly usage: unknown;
}
export declare const assistantDefinition: ConversationNodeDefinition<AssistantState>;
export declare function registerAssistantConversationNode(ctx: Context): void;
export {};
