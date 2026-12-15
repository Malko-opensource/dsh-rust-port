import type { Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { ConversationNodeDefinition, UnknownSurfaceNode } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
declare module "../contract/chat-nodes.js" {
    interface ChatNodeDataMap {
        unknown: UnknownSurfaceNode;
    }
}
export declare const unknownFallbackDefinition: ConversationNodeDefinition<UnknownSurfaceNode>;
export declare function registerUnknownConversationFallback(ctx: Context): void;
