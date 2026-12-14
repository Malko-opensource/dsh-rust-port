import type { ChatConversationViewNode } from "../../../../../../../client-modules/packages/client/ui-chat/src/client/contract/chat-nodes.js";
export type ChatGroupTree = 'exchange' | 'input' | 'turn' | 'process';
export declare function isAtOrOutside(node: Pick<ChatConversationViewNode, 'groupTree'>, position: ChatGroupTree): boolean;
