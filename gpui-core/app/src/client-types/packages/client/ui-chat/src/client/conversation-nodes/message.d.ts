import type { Context } from "../../../../../../../gateway/declarations/vendor/cordis/src/context.js";
import type { ContextMessageNode, ConversationNodeDefinition, SteeringMessageNode, UserMessageNode } from "../../../../ui-conversation/src/client/index.js";
interface ReferencedUserMessageNode extends UserMessageNode {
    readonly referenceLabels?: readonly string[];
    readonly skillNames?: readonly string[];
}
interface ReferencedSteeringMessageNode extends SteeringMessageNode {
    readonly referenceLabels?: readonly string[];
    readonly skillNames?: readonly string[];
    readonly batchStart?: true;
}
type MessageNode = ReferencedUserMessageNode | ReferencedSteeringMessageNode | (ContextMessageNode & {
    readonly waking?: boolean;
});
declare module "../../../../../../../client-modules/packages/client/ui-chat/src/client/contract/chat-nodes.js" {
    interface ChatNodeDataMap {
        user: ReferencedUserMessageNode;
        steering: ReferencedSteeringMessageNode;
        context: ContextMessageNode;
        'turn-trigger': ContextMessageNode;
    }
}
export declare const messageDefinition: ConversationNodeDefinition<MessageNode>;
export declare const developerMessageDefinition: ConversationNodeDefinition<MessageNode>;
export declare function registerMessageConversationNode(ctx: Context): void;
export {};
