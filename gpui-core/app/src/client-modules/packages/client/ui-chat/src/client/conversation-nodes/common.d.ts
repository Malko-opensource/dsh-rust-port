import type { ConversationLocation, ConversationNodeContext } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
import type { ChatNode, ChatNodeDataMap, ChatNodeKind } from "../contract/chat-nodes.js";
import type { ChatGroupTree } from "../../../../../../../client-types/packages/client/ui-chat/src/client/contract/group-tree.js";
export declare const CHAT_SYNTHETIC_SEQ_OFFSETS: {
    readonly interruptedAssistant: -0.9;
    readonly interruptedFollowup: -0.8;
    readonly processControl: -0.1;
    readonly maxTokensNotice: 0.05;
    readonly finalizedFollowup: 0.1;
};
export declare function contextLocation(context: ConversationNodeContext): ConversationLocation;
export declare function locationCoordinates(location: ConversationLocation): {
    turn?: number;
    step?: number;
};
export declare function chatNode<Kind extends ChatNodeKind>(context: ConversationNodeContext, kind: Kind, anchorSeq: number, data: ChatNodeDataMap[Kind], options?: {
    readonly location?: ConversationLocation;
    readonly visibility?: 'visible' | 'hidden';
    readonly groupTree?: ChatGroupTree | undefined;
}): ChatNode<Kind>;
export declare function coordinate(value: unknown): number | undefined;
