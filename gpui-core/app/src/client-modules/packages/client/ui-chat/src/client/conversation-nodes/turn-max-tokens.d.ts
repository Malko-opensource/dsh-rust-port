import type { Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { ConversationNodeDefinition, TurnMaxTokensNode } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
declare module "../contract/chat-nodes.js" {
    interface ChatNodeDataMap {
        'turn-max-tokens': TurnMaxTokensNode;
    }
}
interface TurnMaxTokensState {
    readonly turn: number;
    readonly seq: number;
    readonly time: number;
}
export declare const turnMaxTokensDefinition: ConversationNodeDefinition<TurnMaxTokensState>;
export declare function registerTurnMaxTokensConversationNode(ctx: Context): void;
export {};
