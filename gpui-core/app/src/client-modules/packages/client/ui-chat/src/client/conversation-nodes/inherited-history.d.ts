import type { Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { ConversationNodeDefinition } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
declare module "../contract/chat-nodes.js" {
    interface ChatNodeDataMap {
        'inherited-history': Record<never, never>;
    }
}
export declare const inheritedHistoryDefinition: ConversationNodeDefinition<null>;
export declare function registerInheritedHistoryConversationNode(ctx: Context): void;
