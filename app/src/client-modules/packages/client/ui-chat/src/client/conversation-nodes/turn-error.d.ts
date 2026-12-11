import type { Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { ConversationNodeDefinition, TurnErrorNode } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
declare module "../contract/chat-nodes.js" {
    interface ChatNodeDataMap {
        'turn-error': TurnErrorNode;
    }
}
interface TurnErrorState {
    readonly turn: number;
    readonly failure?: {
        readonly seq: number;
        readonly time: number;
        readonly message: string;
        readonly code?: string;
    };
}
export declare const turnErrorDefinition: ConversationNodeDefinition<TurnErrorState>;
export declare function registerTurnErrorConversationNode(ctx: Context): void;
export {};
