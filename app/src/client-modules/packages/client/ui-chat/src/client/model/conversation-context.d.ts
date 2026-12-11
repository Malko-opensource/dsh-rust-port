import type { ConversationNode, ConversationPromptSnapshot } from "../../../../../../../client-types/packages/client/ui-conversation/src/client/index.js";
export type ConversationContextOriginKind = 'compaction' | 'rewind' | 'rewrite';
export interface ConversationContext {
    id: number;
    parentId?: number;
    origin?: ConversationContextOriginKind;
    originSeq?: number;
    createdAt?: number;
    prompt?: ConversationPromptSnapshot;
    nodes: readonly ConversationNode[];
}
