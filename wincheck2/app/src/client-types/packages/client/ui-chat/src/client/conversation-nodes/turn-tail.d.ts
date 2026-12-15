import type {} from "../../../../../llm/llm-retry/src/types.js";
import type { Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { ConversationMatch, ConversationNodeDefinition } from "../../../../ui-conversation/src/client/index.js";
import type { TurnTailChatData } from "../../../../../../../client-modules/packages/client/ui-chat/src/client/contract/chat-nodes.js";
declare module "../../../../../../../client-modules/packages/client/ui-chat/src/client/contract/chat-nodes.js" {
    interface ChatNodeDataMap {
        'turn-tail': TurnTailChatData;
    }
}
declare module "../../../../ui-conversation/src/client/index.js" {
    interface ConversationTurnDataMap {
        'turn-tail': TurnTailChatData;
    }
}
interface TurnTailState {
    readonly turn: number;
    readonly end?: ConversationMatch;
}
export declare const turnTailDefinition: ConversationNodeDefinition<TurnTailState>;
export declare function registerTurnTailConversationNode(ctx: Context): void;
export {};
