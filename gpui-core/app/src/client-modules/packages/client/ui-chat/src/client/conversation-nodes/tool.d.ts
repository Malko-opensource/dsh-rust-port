import type {} from "../../../../../../../client-types/packages/core/tool-registry-ptc/src/types.js";
export {};
import type { Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { ConversationNodeDefinition, ToolCallBlock } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
import type { ToolChatData } from "../contract/chat-nodes.js";
declare module "../contract/chat-nodes.js" {
    interface ChatNodeDataMap {
        'tool-call': ToolChatData;
    }
}
interface ToolState {
    root: ToolCallBlock | undefined;
    calls: DispatchTree;
}
interface DispatchTree {
    children: Map<string, Map<string, ToolCallBlock>>;
    parents: Map<string, string>;
}
export declare const toolDefinition: ConversationNodeDefinition<ToolState>;
export declare function registerToolConversationNode(ctx: Context): void;
export {};
